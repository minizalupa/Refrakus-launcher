fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/icon.ico");
        res.set("ProductName", "Refrakus Launcher — NVIDIA Larp Edition");
        res.set("FileDescription", "Refrakus Launcher (NVIDIA Larp Edition) by @refrakus");
        res.set("CompanyName", "@refrakus");
        res.set("LegalCopyright", "Open-source configuration launcher — no third-party assets included");
        res.set("OriginalFilename", "RefrakusLauncher.exe");
        let _ = res.compile();
    }
}
