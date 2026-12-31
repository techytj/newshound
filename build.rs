//! Windows gets its app icon. On Linux, sound links `-lasound`. If only the runtime `libasound.so.2` is installed
//! (no alsa-lib-devel), point the linker at that instead.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let target = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target == "windows" {
        winresource::WindowsResource::new().set_icon("packaging/icons/newshound.ico").compile().expect("the app icon");
    }
    if target != "linux" {
        return;
    }
    let dirs = ["/usr/lib64", "/usr/lib", "/usr/lib/x86_64-linux-gnu", "/usr/lib/aarch64-linux-gnu"].map(std::path::PathBuf::from);
    if dirs.iter().any(|d| d.join("libasound.so").exists()) {
        return;
    }
    if let Some(rt) = dirs.iter().map(|d| d.join("libasound.so.2")).find(|p| p.exists()) {
        let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
        let link = out.join("libasound.so");
        let _ = std::fs::remove_file(&link);
        #[cfg(unix)]
        std::os::unix::fs::symlink(&rt, &link).expect("symlink libasound");
        println!("cargo:rustc-link-search=native={}", out.display());
    }
}
