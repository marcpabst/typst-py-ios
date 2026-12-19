use typst_kit::downloader::Downloader;

/// Returns a new downloader.
#[cfg(not(target_os = "ios"))]
pub fn downloader() -> impl Downloader {
    let user_agent = concat!("typst-py/", env!("CARGO_PKG_VERSION"));
    typst_kit::downloader::SystemDownloader::new(user_agent)
}

/// Package downloads are unavailable on iOS, where OpenSSL is not built.
#[cfg(target_os = "ios")]
pub fn downloader() -> impl Downloader {
    struct Unsupported;

    impl Downloader for Unsupported {
        fn stream(
            &self,
            _key: &dyn std::any::Any,
            _url: &str,
        ) -> std::io::Result<(Option<usize>, Box<dyn std::io::Read>)> {
            Err(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "downloading packages is not supported on iOS",
            ))
        }
    }

    Unsupported
}
