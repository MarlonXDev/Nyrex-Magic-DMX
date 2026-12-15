fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon_with_id("assets/icon.ico", "1");
        res.set_icon_with_id("assets/file-icon.ico", "2");
        res.set("ProductName", "Nyrex Magic DMX");
        res.set("FileDescription", "Nyrex Magic DMX");
        res.set("CompanyName", "NyrexFur");
        res.set("LegalCopyright", "Copyright (c) 2026 NyrexFur (MarlonXDev)");
        if let Err(e) = res.compile() {
            println!("cargo:warning=windows resources not embedded: {e}");
        }
    }
}
