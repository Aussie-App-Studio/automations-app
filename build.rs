fn main() {
    #[cfg(windows)]
    {
        if std::path::Path::new("assets/app.ico").exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/app.ico");
            res.set("ProductName", "Automations");
            res.set("FileDescription", "Lightweight Windows Automation Manager");
            res.set("OriginalFilename", "automations.exe");
            res.compile().expect("Failed to compile Windows resources");
        }
    }
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/icon.png");
}
