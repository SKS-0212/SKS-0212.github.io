use crate::model::game::{GameInfo, format_size};

use super::utils::escape_html;

/// Small labels for lists: "Playable" and "Download".
pub(super) fn render_game_badges(game: Option<&GameInfo>) -> String {
    let Some(game) = game else {
        return String::new();
    };

    let mut badges = String::new();

    if game.play_url.is_some() {
        badges.push_str(r#"<span class="game-badge">Playable</span>"#);
    }

    if !game.downloads.is_empty() {
        badges.push_str(r#"<span class="game-badge">Download</span>"#);
    }

    badges
}

/// The wide screen at the top of a game page.
///
/// A playable game gets a Play button that swaps the live preview for the
/// real game. Anything else shows the preview with a short note.
pub(super) fn render_banner(game: Option<&GameInfo>, name: &str, kind: &str) -> String {
    let title = escape_html(name);
    let kind = escape_html(kind);

    let Some(play_url) = game.and_then(|game| game.play_url.as_deref()) else {
        let note = if game.is_none() {
            "System preview"
        } else {
            "No browser build yet"
        };

        return format!(
            r#"
            <div class="stage-banner hud" id="play">
                <div class="game-screen">
                    <canvas class="preview" width="640" height="240" data-preview="{kind}" aria-hidden="true"></canvas>
                    <p class="banner-note">{note}</p>
                </div>
            </div>"#
        );
    };

    let url = escape_html(play_url);

    format!(
        r#"
            <div class="stage-banner hud" id="play" data-game-player data-src="{url}" data-title="{title}">
                <div class="game-screen" data-game-screen>
                    <canvas class="preview" width="640" height="240" data-preview="{kind}" aria-hidden="true"></canvas>
                    <div class="banner-overlay">
                        <button type="button" class="button button-primary" data-game-play>
                            <i class="ph ph-play" aria-hidden="true"></i>Play {title}
                        </button>
                        <p class="game-hint">Loads in your browser. Click the game once so the keyboard works. Games are shy.</p>
                    </div>
                </div>
            </div>
            <div class="banner-actions">
                <a class="link-quiet" href="{url}" target="_blank" rel="noopener noreferrer">Open in a new tab <i class="ph ph-arrow-up-right" aria-hidden="true"></i></a>
            </div>"#
    )
}

/// The download table for a game page.
pub(super) fn render_downloads(game: Option<&GameInfo>) -> String {
    let Some(game) = game else {
        return String::new();
    };

    if game.downloads.is_empty() {
        return String::new();
    }

    let mut rows = String::new();

    for download in &game.downloads {
        let url = escape_html(&download.url);
        let file = escape_html(&download.name);
        let platform = download.platform.label();
        let size = format_size(download.size_bytes);

        rows.push_str(&format!(
            r#"
                    <li class="download-row">
                        <span class="download-platform">{platform}</span>
                        <span class="download-file">{file}</span>
                        <span class="download-size">{size}</span>
                        <a class="download-link" href="{url}" rel="noopener noreferrer" download><i class="ph ph-download-simple" aria-hidden="true"></i>Download</a>
                    </li>"#
        ));
    }

    let release_html = match (&game.release_tag, &game.release_url) {
        (Some(tag), Some(url)) => format!(
            r#"<a class="link-quiet" href="{}" target="_blank" rel="noopener noreferrer">Release {} <i class="ph ph-arrow-up-right" aria-hidden="true"></i></a>"#,
            escape_html(url),
            escape_html(tag)
        ),
        _ => String::new(),
    };

    format!(
        r#"
            <div class="stage-section" id="downloads">
                <div class="section-row">
                    <h2 class="title-2">Take it home</h2>
                    {release_html}
                </div>
                <ul class="download-list">{rows}
                </ul>
            </div>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::game::{Download, Platform};

    fn sample() -> GameInfo {
        GameInfo {
            play_url: Some("https://example.github.io/pong/".to_string()),
            release_tag: Some("v1.0.0".to_string()),
            release_url: Some("https://github.com/example/pong/releases/tag/v1.0.0".to_string()),
            downloads: vec![Download {
                name: "pong-windows.zip".to_string(),
                url: "https://example.test/pong-windows.zip".to_string(),
                size_bytes: 3 * 1024 * 1024,
                platform: Platform::Windows,
            }],
        }
    }

    #[test]
    fn banner_has_player_and_live_preview() {
        let html = render_banner(Some(&sample()), "Pong", "game");

        assert!(html.contains("data-game-player"));
        assert!(html.contains("https://example.github.io/pong/"));
        assert!(html.contains(r#"data-preview="game""#));
    }

    #[test]
    fn banner_without_a_web_build_has_no_player() {
        let html = render_banner(Some(&GameInfo::default()), "Pong", "game");

        assert!(!html.contains("data-game-player"));
        assert!(html.contains("No browser build yet"));
    }

    #[test]
    fn downloads_list_platform_and_size() {
        let html = render_downloads(Some(&sample()));

        assert!(html.contains("pong-windows.zip"));
        assert!(html.contains("3.0 MB"));
        assert!(html.contains("Windows"));
    }

    #[test]
    fn renders_nothing_without_downloads() {
        assert!(render_downloads(None).is_empty());
        assert!(render_downloads(Some(&GameInfo::default())).is_empty());
        assert!(render_game_badges(Some(&GameInfo::default())).is_empty());
    }

    #[test]
    fn escapes_game_names_and_urls() {
        let mut game = sample();
        game.play_url = Some(r#"https://x.test/"><script>"#.to_string());

        let html = render_banner(Some(&game), "<b>Pong</b>", "game");

        assert!(!html.contains("<script>"));
        assert!(!html.contains("<b>Pong"));
    }

    #[test]
    fn badges_reflect_what_is_available() {
        let badges = render_game_badges(Some(&sample()));

        assert!(badges.contains("Playable"));
        assert!(badges.contains("Download"));
    }
}
