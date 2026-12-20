//! Build script: embeds `assets/icon.ico` into the Windows executable resource table.

fn main() {
    #[cfg(target_os = "windows")]
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        println!("cargo:rerun-if-changed=../assets/icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/icon.ico");
        if let Err(err) = res.compile() {
            eprintln!("ezeyes build.rs: failed to embed Windows icon: {err}");
            std::process::exit(1);
        }
    }
}
