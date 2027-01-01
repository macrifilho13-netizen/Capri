//! Live smoke for Ollama's real HTTP API and Capri model selection.

use std::{
    env,
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicI32, Ordering},
    },
    time::Duration,
};

use capri_application::model_selection::ModelSelectionService;
use capri_domain::providers::{ModelId, ProviderId};
use capri_infrastructure::{
    local_ollama_http_client::LocalOllamaHttpClient, ollama::OllamaProviderAdapter,
};
use futures::io::AsyncReadExt;
use gpui::{App, QuitMode};
use http_client::{AsyncBody, HttpClient, HttpRequestExt, Json, Method, RedirectPolicy, Request};

const CHAT_URL: &str = "http://127.0.0.1:11434/api/chat";
const MAX_RESPONSE_BYTES: u64 = 1024 * 1024;

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let raw_a = args.next().unwrap_or_else(|| "qwen3.5:2b".to_owned());
    let raw_b = args.next().unwrap_or_else(|| "qwen3.5:0.8b".to_owned());
    let model_a = match ModelId::new(raw_a) {
        Ok(value) => value,
        Err(_) => {
            eprintln!("FAIL: invalid first model id");
            return ExitCode::FAILURE;
        }
    };
    let model_b = match ModelId::new(raw_b) {
        Ok(value) => value,
        Err(_) => {
            eprintln!("FAIL: invalid second model id");
            return ExitCode::FAILURE;
        }
    };
    let provider_id = ProviderId::new("ollama").expect("static provider id");

    let exit_code = Arc::new(AtomicI32::new(0));
    let task_exit_code = Arc::clone(&exit_code);
    gpui_platform::application()
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx: &mut App| {
            let client: Arc<dyn HttpClient> = Arc::new(LocalOllamaHttpClient::new());
            let service =
                ModelSelectionService::new(OllamaProviderAdapter::new(Arc::clone(&client)));
            cx.spawn(async move |cx| {
                let result = run_smoke(&service, client, &provider_id, &model_a, &model_b).await;
                if let Err(error) = result {
                    eprintln!("FAIL: {error}");
                    task_exit_code.store(1, Ordering::SeqCst);
                } else {
                    println!("PASS: live Ollama adapter, model switch and inference");
                }
                cx.update(|app| app.quit());
            })
            .detach();
        });

    if exit_code.load(Ordering::SeqCst) == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

async fn run_smoke(
    service: &ModelSelectionService<OllamaProviderAdapter>,
    client: Arc<dyn HttpClient>,
    provider_id: &ProviderId,
    model_a: &ModelId,
    model_b: &ModelId,
) -> Result<(), String> {
    if client.proxy().is_some() {
        return Err("GPUI HTTP client has a proxy; loopback request refused".into());
    }

    let catalog = service
        .list_models(provider_id)
        .await
        .map_err(|error| format!("GET /api/tags failed: {error:?}"))?;
    for expected in [model_a, model_b] {
        if !catalog.iter().any(|profile| profile.model_id() == expected) {
            return Err(format!("model is not installed: {}", expected.as_str()));
        }
    }
    println!("PASS: /api/tags listed {} installed models", catalog.len());

    let first = service
        .switch_model(provider_id, model_a)
        .await
        .map_err(|error| format!("first model selection failed: {error:?}"))?;
    if first.profile().model_id() != model_a {
        return Err("first model selection did not activate requested model".into());
    }
    println!(
        "PASS: /api/show validated capabilities for {}",
        model_a.as_str()
    );

    let second = service
        .switch_model(provider_id, model_b)
        .await
        .map_err(|error| format!("model switch failed: {error:?}"))?;
    if second.profile().model_id() != model_b {
        return Err("second model selection did not activate requested model".into());
    }
    let active = service
        .snapshot_for_request()
        .map_err(|error| format!("active request snapshot failed: {error:?}"))?;
    if active.profile().model_id() != model_b || first.profile().model_id() != model_a {
        return Err("model switch broke active selection or in-flight request snapshot".into());
    }
    println!(
        "PASS: switched {} -> {}; prior request snapshot remains immutable",
        model_a.as_str(),
        model_b.as_str()
    );

    verify_chat(&client, model_b.as_str()).await
}

async fn verify_chat(client: &Arc<dyn HttpClient>, model: &str) -> Result<(), String> {
    let payload = serde_json::json!({
        "model": model,
        "messages": [
            {
                "role": "user",
                "content": "What is 2 + 2? Reply briefly."
            }
        ],
        "stream": false,
        "options": { "num_predict": 128 }
    });
    let request = Request::builder()
        .method(Method::POST)
        .uri(CHAT_URL)
        .header("Accept", "application/json")
        .header("Content-Type", "application/json")
        .follow_redirects(RedirectPolicy::NoFollow)
        .timeout(Duration::from_secs(300))
        .body(AsyncBody::from(Json(payload)))
        .map_err(|_| "could not build inference request".to_owned())?;
    let response = client
        .send(request)
        .await
        .map_err(|_| "real /api/chat request failed".to_owned())?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!(
            "Ollama /api/chat returned HTTP {}",
            status.as_u16()
        ));
    }
    let mut bytes = Vec::new();
    response
        .into_body()
        .take(MAX_RESPONSE_BYTES + 1)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| "could not read inference response".to_owned())?;
    if bytes.len() as u64 > MAX_RESPONSE_BYTES {
        return Err("inference response exceeded 1 MiB".into());
    }
    let json: serde_json::Value = serde_json::from_slice(&bytes)
        .map_err(|_| "Ollama returned invalid inference JSON".to_owned())?;
    if json.get("done").and_then(serde_json::Value::as_bool) != Some(true) {
        return Err("Ollama did not complete generation".into());
    }
    let message = json
        .get("message")
        .ok_or_else(|| "Ollama chat response did not contain an assistant message".to_owned())?;
    let content = message
        .get("content")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let thinking = message
        .get("thinking")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    let generated = if !content.trim().is_empty() {
        content
    } else {
        thinking
    };
    let returned_model = json
        .get("model")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if returned_model != model {
        return Err("Ollama chat response model did not match the requested model".into());
    }
    if generated.trim().is_empty() {
        let eval_count = json
            .get("eval_count")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or_default();
        return Err(format!(
            "Ollama completed chat without assistant text (eval_count={eval_count})"
        ));
    }
    println!(
        "PASS: real /api/chat inference completed with {model}; generated {} characters",
        generated.chars().count()
    );
    Ok(())
}
