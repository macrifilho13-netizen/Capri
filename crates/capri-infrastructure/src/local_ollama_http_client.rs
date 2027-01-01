//! Transporte HTTP restrito ao Ollama local.
//!
//! Não usa proxies, não segue redirects e recusa qualquer host/porta/rota
//! fora da allowlist. I/O síncrono é executado fora da thread da UI.

use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpStream},
    time::Duration,
};

use blocking::unblock;
use futures::{future::BoxFuture, io::AsyncReadExt};
use http_client::{AsyncBody, HttpClient, Request, RequestTimeout, Response, StatusCode};

const OLLAMA_ADDRESS: SocketAddr =
    SocketAddr::new(std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST), 11_434);
const OLLAMA_HOST: &str = "127.0.0.1:11434";
const MAX_REQUEST_BODY_BYTES: u64 = 1024 * 1024;
const MAX_RESPONSE_BODY_BYTES: usize = 1024 * 1024;
const MAX_HEADER_BYTES: usize = 64 * 1024;
const MAX_HEADER_LINE_BYTES: usize = 8 * 1024;
const MAX_HEADER_COUNT: usize = 100;

/// Cliente sem proxy e sem capacidade de alcançar qualquer destino fora do
/// serviço Ollama local. Uma nova conexão é usada para cada chamada.
#[derive(Debug, Default, Clone, Copy)]
pub struct LocalOllamaHttpClient;

impl LocalOllamaHttpClient {
    pub const fn new() -> Self {
        Self
    }
}

impl HttpClient for LocalOllamaHttpClient {
    fn user_agent(&self) -> Option<&http::HeaderValue> {
        None
    }

    fn proxy(&self) -> Option<&http_client::Url> {
        None
    }

    fn send(
        &self,
        request: Request<AsyncBody>,
    ) -> BoxFuture<'static, anyhow::Result<Response<AsyncBody>>> {
        Box::pin(async move {
            let (parts, body) = request.into_parts();
            let method = parts.method;
            let uri = parts.uri;
            let timeout = parts
                .extensions
                .get::<RequestTimeout>()
                .map(|timeout| timeout.0)
                .unwrap_or(Duration::from_secs(15));

            if timeout.is_zero() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "local Ollama request timeout must be greater than zero",
                )
                .into());
            }

            let path = validate_destination(&method, &uri)?;
            let headers = validate_request_headers(&parts.headers)?;

            let mut request_body = Vec::new();
            body.take(MAX_REQUEST_BODY_BYTES + 1)
                .read_to_end(&mut request_body)
                .await?;
            if request_body.len() as u64 > MAX_REQUEST_BODY_BYTES {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "local Ollama request body exceeds the configured limit",
                )
                .into());
            }

            let (status, response_body) = unblock(move || {
                perform_request(method.as_str(), path, headers, request_body, timeout)
            })
            .await?;

            let status = StatusCode::from_u16(status).map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "local Ollama returned an invalid HTTP status",
                )
            })?;

            Response::builder()
                .status(status)
                .header("content-type", "application/json")
                .body(AsyncBody::from(response_body))
                .map_err(|_| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        "local Ollama response could not be constructed",
                    )
                    .into()
                })
        })
    }
}

fn validate_destination(method: &http::Method, uri: &http::Uri) -> io::Result<&'static str> {
    if uri.scheme_str() != Some("http")
        || uri.host() != Some("127.0.0.1")
        || uri.port_u16() != Some(11_434)
        || uri.query().is_some()
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "local Ollama transport only accepts the fixed loopback origin",
        ));
    }

    if *method == http::Method::GET && uri.path() == "/api/tags" {
        Ok("/api/tags")
    } else if *method == http::Method::POST && uri.path() == "/api/show" {
        Ok("/api/show")
    } else if *method == http::Method::POST && uri.path() == "/api/generate" {
        Ok("/api/generate")
    } else if *method == http::Method::POST && uri.path() == "/api/chat" {
        Ok("/api/chat")
    } else {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "local Ollama transport rejected an unapproved method or route",
        ))
    }
}

fn validate_request_headers(headers: &http::HeaderMap) -> io::Result<Vec<(String, String)>> {
    let mut accepted = Vec::new();
    for (name, value) in headers {
        if !name.as_str().eq_ignore_ascii_case("accept")
            && !name.as_str().eq_ignore_ascii_case("content-type")
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "local Ollama transport rejected an unapproved request header",
            ));
        }
        let value = value.to_str().map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "local Ollama request header is not valid text",
            )
        })?;
        accepted.push((name.as_str().to_owned(), value.to_owned()));
    }
    Ok(accepted)
}

fn perform_request(
    method: &str,
    path: &str,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
    timeout: Duration,
) -> io::Result<(u16, Vec<u8>)> {
    let mut stream = TcpStream::connect_timeout(&OLLAMA_ADDRESS, timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;

    write!(
        stream,
        "{method} {path} HTTP/1.1\r\nHost: {OLLAMA_HOST}\r\nConnection: close\r\nAccept-Encoding: identity\r\nContent-Length: {}\r\n",
        body.len()
    )?;
    for (name, value) in headers {
        write!(stream, "{name}: {value}\r\n")?;
    }
    stream.write_all(b"\r\n")?;
    stream.write_all(&body)?;
    stream.flush()?;

    let mut reader = BufReader::new(stream);
    read_http_response(&mut reader)
}

fn read_limited_line<R: BufRead>(reader: &mut R, consumed: &mut usize) -> io::Result<String> {
    let mut bytes = Vec::with_capacity(128);
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "local Ollama returned an incomplete HTTP response",
            ));
        }
        let remaining = MAX_HEADER_LINE_BYTES.saturating_sub(bytes.len());
        if remaining == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "local Ollama HTTP line exceeds the configured limit",
            ));
        }
        let scan_length = available.len().min(remaining);
        let segment = &available[..scan_length];
        let newline = segment.iter().position(|byte| *byte == b'\n');
        let to_consume = newline.map_or(segment.len(), |index| index + 1);
        bytes.extend_from_slice(&segment[..to_consume]);
        reader.consume(to_consume);

        *consumed = (*consumed).saturating_add(to_consume);
        if *consumed > MAX_HEADER_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "local Ollama HTTP headers exceed the configured limit",
            ));
        }
        if newline.is_some() {
            break;
        }
        if bytes.len() == MAX_HEADER_LINE_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "local Ollama HTTP line exceeds the configured limit",
            ));
        }
    }

    String::from_utf8(bytes).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "local Ollama returned non-text HTTP headers",
        )
    })
}

fn read_http_response<R: BufRead>(reader: &mut R) -> io::Result<(u16, Vec<u8>)> {
    let mut consumed = 0;
    let status_line = read_limited_line(reader, &mut consumed)?;
    let mut fields = status_line.split_whitespace();
    let protocol = fields.next().unwrap_or_default();
    if protocol != "HTTP/1.0" && protocol != "HTTP/1.1" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "local Ollama returned an unsupported HTTP version",
        ));
    }
    let status: u16 = fields
        .next()
        .ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "local Ollama status is missing")
        })?
        .parse()
        .map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "local Ollama returned an invalid HTTP status",
            )
        })?;
    if !(100..=599).contains(&status) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "local Ollama returned an out-of-range HTTP status",
        ));
    }

    let mut content_length = None;
    let mut chunked = false;
    let mut header_count = 0;
    loop {
        let line = read_limited_line(reader, &mut consumed)?;
        if line == "\r\n" || line == "\n" {
            break;
        }
        header_count += 1;
        if header_count > MAX_HEADER_COUNT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "local Ollama returned too many HTTP headers",
            ));
        }
        let Some((name, value)) = line.split_once(':') else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "local Ollama returned a malformed HTTP header",
            ));
        };
        if name.eq_ignore_ascii_case("content-length") {
            let parsed: usize = value.trim().parse().map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "local Ollama returned an invalid Content-Length",
                )
            })?;
            if content_length.is_some_and(|current| current != parsed) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "local Ollama returned conflicting Content-Length headers",
                ));
            }
            content_length = Some(parsed);
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            chunked = value
                .split(',')
                .any(|encoding| encoding.trim().eq_ignore_ascii_case("chunked"));
        }
    }

    if chunked && content_length.is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "local Ollama response combines chunked encoding and Content-Length",
        ));
    }

    let body = if (100..200).contains(&status) || status == 204 || status == 304 {
        Vec::new()
    } else if chunked {
        read_chunked_body(reader)?
    } else if let Some(length) = content_length {
        if length > MAX_RESPONSE_BODY_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "local Ollama response body exceeds the configured limit",
            ));
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body)?;
        body
    } else {
        let mut body = Vec::new();
        reader
            .take((MAX_RESPONSE_BODY_BYTES + 1) as u64)
            .read_to_end(&mut body)?;
        if body.len() > MAX_RESPONSE_BODY_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "local Ollama response body exceeds the configured limit",
            ));
        }
        body
    };

    Ok((status, body))
}

fn read_chunked_body<R: BufRead>(reader: &mut R) -> io::Result<Vec<u8>> {
    let mut body = Vec::new();
    let mut consumed = 0;
    loop {
        let line = read_limited_line(reader, &mut consumed)?;
        let size_text = line
            .trim_end_matches(['\r', '\n'])
            .split(';')
            .next()
            .unwrap_or_default();
        let size = usize::from_str_radix(size_text.trim(), 16).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "local Ollama returned an invalid chunk size",
            )
        })?;
        if size == 0 {
            loop {
                let trailer = read_limited_line(reader, &mut consumed)?;
                if trailer == "\r\n" || trailer == "\n" {
                    return Ok(body);
                }
            }
        }
        if body.len().saturating_add(size) > MAX_RESPONSE_BODY_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "local Ollama chunked response exceeds the configured limit",
            ));
        }
        let previous_length = body.len();
        body.resize(previous_length + size, 0);
        reader.read_exact(&mut body[previous_length..])?;
        let mut terminator = [0; 2];
        reader.read_exact(&mut terminator)?;
        if terminator != *b"\r\n" {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "local Ollama returned a malformed chunk terminator",
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn reads_content_length_response() {
        let response =
            b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}";
        let mut reader = BufReader::new(Cursor::new(response));
        let (status, body) = read_http_response(&mut reader).unwrap();
        assert_eq!(status, 200);
        assert_eq!(body, b"{}");
    }

    #[test]
    fn reads_chunked_response() {
        let response = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\n{}\r\n0\r\n\r\n";
        let mut reader = BufReader::new(Cursor::new(response));
        let (status, body) = read_http_response(&mut reader).unwrap();
        assert_eq!(status, 200);
        assert_eq!(body, b"{}");
    }

    #[test]
    fn rejects_conflicting_response_framing() {
        let response = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nTransfer-Encoding: chunked\r\n\r\n2\r\n{}\r\n0\r\n\r\n";
        let mut reader = BufReader::new(Cursor::new(response));
        assert!(read_http_response(&mut reader).is_err());
    }

    #[test]
    fn rejects_unapproved_destinations_and_routes() {
        let method = http::Method::GET;
        let external: http::Uri = "http://example.com/api/tags".parse().unwrap();
        assert!(validate_destination(&method, &external).is_err());

        let wrong_path: http::Uri = "http://127.0.0.1:11434/api/version".parse().unwrap();
        assert!(validate_destination(&method, &wrong_path).is_err());

        let chat_method = http::Method::POST;
        let chat_path: http::Uri = "http://127.0.0.1:11434/api/chat".parse().unwrap();
        assert!(matches!(
            validate_destination(&chat_method, &chat_path),
            Ok("/api/chat")
        ));
    }
}
