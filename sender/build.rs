fn main() {
    #[cfg(target_os = "windows")]
    {
        // Embed Windows VERSIONINFO metadata (Publisher: ADT) when building with MSVC (CI / release)
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            let mut res = winresource::WindowsResource::new();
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
