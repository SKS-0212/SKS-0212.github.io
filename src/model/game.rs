/// Playable and downloadable data for a game, or downloads for a desktop app.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GameInfo {
    /// True for a desktop program: it has downloads but is not a game.
    pub desktop_app: bool,
    /// Address of a browser build, shown in an embedded player.
    pub play_url: Option<String>,
    /// Tag of the release the downloads belong to, such as `v0.2.0`.
    pub release_tag: Option<String>,
    /// Address of the release page.
    pub release_url: Option<String>,
    pub downloads: Vec<Download>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Download {
    pub name: String,
    pub url: String,
    pub size_bytes: u64,
    pub platform: Platform,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Linux,
    MacOs,
    Other,
}

impl Platform {
    pub fn label(self) -> &'static str {
        match self {
            Platform::Windows => "Windows",
            Platform::Linux => "Linux",
            Platform::MacOs => "macOS",
            Platform::Other => "Other",
        }
    }

    /// Guesses the platform from a release asset file name.
    pub fn from_asset_name(name: &str) -> Platform {
        let name = name.to_ascii_lowercase();

        if name.contains("windows") || name.contains("win64") || name.ends_with(".exe") {
            Platform::Windows
        } else if name.contains("linux") {
            Platform::Linux
        } else if name.contains("macos") || name.contains("darwin") || name.contains("apple") {
            Platform::MacOs
        } else {
            Platform::Other
        }
    }
}

/// Formats a byte count such as `2.4 MB`.
pub fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    let value = bytes as f64;

    if value >= MB {
        format!("{:.1} MB", value / MB)
    } else if value >= KB {
        format!("{:.0} KB", value / KB)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_platform_from_asset_name() {
        assert_eq!(
            Platform::from_asset_name("pong-windows.zip"),
            Platform::Windows
        );
        assert_eq!(Platform::from_asset_name("pong.exe"), Platform::Windows);
        assert_eq!(
            Platform::from_asset_name("pong-Linux-x86_64.tar.gz"),
            Platform::Linux
        );
        assert_eq!(Platform::from_asset_name("pong-macos.zip"), Platform::MacOs);
        assert_eq!(Platform::from_asset_name("pong-web.zip"), Platform::Other);
    }

    #[test]
    fn formats_sizes() {
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(2048), "2 KB");
        assert_eq!(format_size(5 * 1024 * 1024 + 400 * 1024), "5.4 MB");
    }
}
