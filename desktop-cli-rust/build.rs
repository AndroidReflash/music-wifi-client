use std::env::var;

use cc::Build;

fn main() {
    if var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") {
        return;
    }
    println!("cargo:rerun-if-changed=src/alsa_silence.c");
    Build::new()
        .file("src/alsa_silence.c")
        .compile("musicwifi_alsa_silence");
    println!("cargo:rustc-link-lib=asound");
}
