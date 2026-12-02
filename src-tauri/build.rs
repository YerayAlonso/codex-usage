fn main() {
    // Tauri's Windows resource uses icon.ico; Cargo must rebuild it after icon-only changes.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
