fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "Vibrain Commander");
        res.set("FileDescription", "Vibrain Commander — Dual-Pane File Explorer & SFTP Client");
        res.set("CompanyName", "Vibrain");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Could not embed Windows icon resource: {}", e);
        }
    }
}
