fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        // System libmp3lame (same deployment as the original makefile: -lmp3lame).
        println!("cargo:rustc-link-lib=dylib=mp3lame");
    }
}
