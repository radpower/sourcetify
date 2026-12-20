use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=CARGO_TARGET_DIR");
    println!("cargo:rerun-if-env-changed=PROFILE");

    if std::env::var_os("CARGO_FEATURE_EMBED_APP").is_none() {
        return;
    }

    let manifest_dir =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let profile = std::env::var("PROFILE").unwrap_or_else(|_| String::from("release"));

    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest_dir.join("..").join("..").join("target"));

    let exe_path = target_dir.join(&profile).join("sourcetify-app.exe");
    let resolved = if exe_path.is_file() {
        exe_path
    } else {
        target_dir.join("release").join("sourcetify-app.exe")
    };

    println!(
        "cargo:rustc-env=SOURCETIFY_APP_EXE_PATH={}",
        resolved.display()
    );
}
