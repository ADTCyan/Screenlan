fn main() {
    #[cfg(target_os = "windows")]
    {
        // Embed Windows VERSIONINFO metadata (Publisher: ADT) and app icon when building with MSVC
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/icon.ico");
            res.set("ProductName", "ScreenLAN");
            res.set("FileDescription", "ScreenLAN — Secondary display over LAN");
            res.set("CompanyName", "ADT");
            res.set("LegalCopyright", "Copyright (c) ADT");
            res.set("OriginalFilename", "screenlan-sender.exe");
            res.set("InternalName", "ScreenLAN");
            let _ = res.compile();
        }
    }
}
