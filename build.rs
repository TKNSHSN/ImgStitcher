fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        let icon_path = std::path::Path::new("assets/icon.ico");
        if icon_path.exists() {
            res.set_icon("assets/icon.ico");
        }
        let _ = res.compile();
    }
}
