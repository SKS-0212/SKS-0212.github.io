use crate::model::game::{GameInfo, format_size};

use super::app_scene::render_app_scene;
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

/// The line drawn controller scene. Letters are added by the page script, so the
/// markup is the same for the hover card, the list on touch screens and the banner.
pub(super) fn render_pad_scene(attrs: &str) -> String {
    format!(
        r##"<svg class="pad-scene" viewBox="0 0 320 200" aria-hidden="true" data-scene="game" {attrs}>
            <g class="pad-name"></g>
            <rect class="pad-bar" x="119" y="84" width="82" height="3"/>
            <text class="pad-sub" x="160" y="106" text-anchor="middle"></text>
            <g class="pad">
                <rect class="ln-dim" x="78" y="50" width="52" height="10" rx="5"/>
                <rect class="ln-dim" x="190" y="50" width="52" height="10" rx="5"/>
                <path class="ln" d="M96 64H224C248 64 262 80 266 104C270 124 266 148 250 164C240 174 224 172 218 158C214 148 208 140 196 138H124C112 140 106 148 102 158C96 172 80 174 70 164C54 148 50 124 54 104C58 80 72 64 96 64Z"/>
                <path class="ln" d="M90 82H102V92H112V104H102V114H90V104H80V92H90Z"/>
                <path class="pad-dpr" d="M102 92H112V104H102Z"/>
                <circle class="ln" cx="130" cy="120" r="11"/>
                <circle class="ln-dim" cx="130" cy="120" r="4"/>
                <circle class="ln" cx="190" cy="120" r="11"/>
                <circle class="ln-dim" cx="190" cy="120" r="4"/>
                <rect class="ln-dim" x="147" y="90" width="10" height="5" rx="2.5"/>
                <rect class="ln-dim" x="163" y="90" width="10" height="5" rx="2.5"/>
                <circle class="ln" cx="222" cy="84" r="8"/>
                <circle class="ln" cx="208" cy="98" r="8"/>
                <circle class="ln" cx="236" cy="98" r="8"/>
                <circle class="pad-ripple" cx="222" cy="112" r="8"/>
                <g class="pad-a"><circle class="pad-afill" cx="222" cy="112" r="8"/><circle class="ln" cx="222" cy="112" r="8"/></g>
                <rect class="pad-spark sp-a" x="222" y="112" width="4" height="4" style="--dx:-26px;--dy:-24px"/>
                <rect class="pad-spark sp-b" x="222" y="112" width="4" height="4" style="--dx:26px;--dy:-22px"/>
                <rect class="pad-spark sp-b" x="222" y="112" width="4" height="4" style="--dx:-30px;--dy:10px"/>
                <rect class="pad-spark sp-a" x="222" y="112" width="4" height="4" style="--dx:28px;--dy:14px"/>
            </g>
            <rect class="pad-flash" x="0" y="0" width="320" height="200"/>
        </svg>"##
    )
}

/// The wide screen at the top of a game page.
///
/// Games and apps show their drawn scene, other projects their live preview.
/// A playable project gets a Play button that swaps the screen for the real
/// game.
pub(super) fn render_banner(
    game: Option<&GameInfo>,
    name: &str,
    version: &str,
    kind: &str,
) -> String {
    // Games and apps have a drawn scene instead of a canvas.
    let has_scene = kind == "game" || kind == "app";
    let title = escape_html(name);
    let version = escape_html(version);
    let kind = escape_html(kind);

    let scene_attrs = format!(r#"data-pad-scene data-name="{title}" data-version="{version}""#);

    let preview_html = match kind.as_str() {
        "game" => render_pad_scene(&scene_attrs),
        "app" => render_app_scene(&scene_attrs),
        _ => format!(
            r#"<canvas class="preview" width="640" height="240" data-preview="{kind}" aria-hidden="true"></canvas>"#
        ),
    };

    let Some(play_url) = game.and_then(|game| game.play_url.as_deref()) else {
        // A desktop app never has a browser build, so it is not "missing" one.
        let note = if kind == "app" {
            "Desktop app"
        } else if game.is_none_or(|game| game.desktop_app) {
            "System preview"
        } else {
            "No browser build yet"
        };

        let inner = if has_scene {
            format!(r#"<div class="banner-console is-solo">{preview_html}</div>"#)
        } else {
            preview_html
        };

        return format!(
            r#"
            <div class="stage-banner hud" id="play">
                <div class="game-screen">
                    {inner}
                    <p class="banner-note">{note}</p>
                </div>
            </div>"#
        );
    };

    let url = escape_html(play_url);

    let play_block = format!(
        r#"<button type="button" class="button button-primary" data-game-play>
                            <i class="ph ph-play" aria-hidden="true"></i>Play {title}
                        </button>
                        <p class="game-hint">Loads in your browser. Click the game once so the keyboard works. Games are shy.</p>"#
    );

    let screen_inner = if has_scene {
        format!(
            r#"<div class="banner-console">{preview_html}<div class="banner-play">{play_block}</div></div>"#
        )
    } else {
        format!(r#"{preview_html}<div class="banner-overlay">{play_block}</div>"#)
    };

    format!(
        r#"
            <div class="stage-banner hud" id="play" data-game-player data-src="{url}" data-title="{title}">
                <div class="game-screen" data-game-screen>
                    {screen_inner}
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
            desktop_app: false,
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
        let html = render_banner(Some(&sample()), "Pong", "0.1.0", "game");

        assert!(html.contains("data-game-player"));
        assert!(html.contains("https://example.github.io/pong/"));
        assert!(html.contains("pad-scene"));
        assert!(html.contains("data-pad-scene"));
        assert!(!html.contains("data-game-fullscreen"));
    }

    #[test]
    fn non_games_keep_a_canvas_preview() {
        let html = render_banner(None, "hexview", "0.1.0", "system");

        assert!(html.contains(r#"data-preview="system""#));
        assert!(!html.contains("pad-scene"));
    }

    #[test]
    fn banner_without_a_web_build_has_no_player() {
        let html = render_banner(Some(&GameInfo::default()), "Pong", "0.1.0", "game");

        assert!(!html.contains("data-game-player"));
        assert!(html.contains("No browser build yet"));
    }

    #[test]
    fn desktop_app_banner_does_not_promise_a_browser_build() {
        let app = GameInfo {
            desktop_app: true,
            ..GameInfo::default()
        };

        let html = render_banner(Some(&app), "quick-launch", "0.1.0", "app");

        assert!(html.contains("Desktop app"));
        assert!(html.contains("app-scene"));
        assert!(!html.contains("<canvas"));
        assert!(!html.contains("No browser build yet"));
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

        let html = render_banner(Some(&game), "<b>Pong</b>", "0.1.0", "game");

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
