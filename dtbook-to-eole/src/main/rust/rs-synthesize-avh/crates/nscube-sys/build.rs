fn main() {
    // The nscube library only exists on Linux (Acapela TTS Server deployment).
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        let lib_dir = std::env::var("NSCUBE_LIB_DIR")
            .unwrap_or_else(|_| "/opt/Acapela/TTS-Server/lib".to_string());
        println!("cargo:rustc-link-search=native={}", lib_dir);
        // libnscube64 on x86_64, libnscube otherwise (mirrors the makefile logic).
        let lib_name = if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64") {
            "nscube64"
        } else {
            "nscube"
        };
        println!("cargo:rustc-link-lib=dylib={}", lib_name);
        println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib_dir);
    }
}
