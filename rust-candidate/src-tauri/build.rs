use std::path::Path;

fn main() {
    let is_release = std::env::var("PROFILE").as_deref() == Ok("release");
    if is_release && tauri_build::is_dev() {
        panic!(
            "Refusing to build a release binary without the `custom-protocol` feature \
             (which would connect WebView2 to devUrl http://127.0.0.1:1420 instead of \
             embedding ../ported/dist). Build rust-candidate/ported/dist first, then pass \
             `--features custom-protocol` or use `tauri build`."
        );
    }

    println!("cargo:rerun-if-changed=icons/demostrike-approved.ico");
    if Path::new("../ported/dist/index.html").exists() {
        println!("cargo:rerun-if-changed=../ported/dist");
    }

    tauri_build::build()
}
