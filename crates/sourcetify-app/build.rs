//! Build script for `sourcetify-app` — embeds the Windows application icon
//! and executable metadata when building on Windows and `assets/logo/sourcetify.ico` exists.

fn main() {
    println!("cargo:rerun-if-changed=../../assets/logo/sourcetify.ico");

    #[cfg(target_os = "windows")]
    embed_windows_resources();
}

#[cfg(target_os = "windows")]
fn embed_windows_resources() {
    use std::env;
    use std::path::PathBuf;

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = match env::var_os("CARGO_MANIFEST_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => return,
    };

    let icon_path = manifest_dir
        .join("..")
        .join("..")
        .join("assets")
        .join("logo")
        .join("sourcetify.ico");

    if !icon_path.exists() {
        return;
    }

    let mut res = winresource::WindowsResource::new();
    res.set_icon(&icon_path.to_string_lossy());
    res.set("ProductName", "Sourcetify");
    res.set("FileDescription", "Sourcetify — 120fps Rust Spotify Client");

    if let Err(err) = res.compile() {
        println!("cargo:warning=Skipping Windows icon resource embedding: {err}");
    }
}
