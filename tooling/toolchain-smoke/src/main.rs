fn main() {
    println!(
        "Capri Windows toolchain smoke: {} {} {}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        env!("CARGO_PKG_VERSION")
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn target_is_64_bit_windows_msvc() {
        assert!(cfg!(all(
            target_arch = "x86_64",
            target_os = "windows",
            target_env = "msvc"
        )));
    }

    #[test]
    fn package_identity_is_the_toolchain_smoke() {
        assert_eq!(env!("CARGO_PKG_NAME"), "capri-toolchain-smoke");
    }
}
