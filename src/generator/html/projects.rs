use crate::model::project::Project;

use super::app_scene::render_app_scene;
use super::game::{render_game_badges, render_pad_scene};
use super::utils::{escape_html, preview_kind, project_path};

/// The game list: giant titles. On hover a live preview follows the cursor.
pub(super) fn render_projects(projects: &[Project]) -> String {
    let body_html = if projects.is_empty() {
        render_empty_state()
    } else {
        let rows: String = projects
            .iter()
            .enumerate()
            .map(|(index, project)| render_row(index + 1, project))
            .collect();

        format!(r#"<div class="big-list">{rows}</div>"#)
    };

    format!(
        r#"
<section class="section container reveal" id="archive">
    <div class="section-head">
        <p class="eyebrow">Projects</p>
        <h2 class="heading-3">Everything I have built so far</h2>
        <p class="section-note body-3">Hover a title for a live preview, then click to play or download. No account, no install, no judgement.</p>
    </div>
    {body_html}
</section>
"#
    )
}

/// The cursor preview card, shown while hovering a row on devices with a mouse.
pub(super) fn render_float_preview() -> String {
    let pad = render_pad_scene("hidden");
    let app = render_app_scene("hidden");

    format!(
        r#"
<div class="float-preview hud" data-float aria-hidden="true">
    <p class="float-label"></p>
    <div class="float-screen">
        <canvas class="preview" width="320" height="200"></canvas>
        {pad}
        {app}
    </div>
    <p class="float-caption body-6"></p>
</div>
"#
    )
}

fn render_empty_state() -> String {
    r#"
    <div class="empty-state hud">
        <h3 class="title-2">No projects yet</h3>
        <p class="body-6 entry-description">The borrow checker is still reviewing my first project. To add one, push a public Rust repository with a <code>Cargo.toml</code> and a <code>README.md</code> to GitHub. It shows up after the next build.</p>
    </div>"#
        .to_string()
}

fn render_row(number: usize, project: &Project) -> String {
    let name = escape_html(&project.name);
    let href = escape_html(&project_path(project));
    let kind = preview_kind(project);
    let version = escape_html(&project.version);

    let caption = escape_html(
        project
            .description
            .as_deref()
            .unwrap_or("Open the page for details."),
    );

    let badges_html = render_game_badges(project.game.as_ref());

    // On touch screens there is no hover, so each row shows its preview inline.
    // Games get the controller, apps the window, everything else a live canvas.
    let scene_attrs = format!(r#"data-pad-scene data-name="{name}" data-version="{version}""#);

    let row_preview = match kind {
        "game" => render_pad_scene(&scene_attrs),
        "app" => render_app_scene(&scene_attrs),
        _ => format!(
            r#"<canvas class="preview" width="320" height="200" data-preview="{kind}" aria-hidden="true"></canvas>"#
        ),
    };

    format!(
        r#"
        <a class="big-row" href="{href}" data-kind="{kind}" data-caption="{caption}" data-name="{name}" data-version="{version}" aria-label="Open {name}">
            <span class="big-number">{number:03}</span>
            <h3 class="heading-7 big-title" data-text="{name}">{name}</h3>
            <div class="big-meta">{badges_html}<i class="ph ph-arrow-up-right" aria-hidden="true"></i></div>
            <div class="row-preview">{row_preview}</div>
        </a>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::game::GameInfo;

    fn project(name: &str, game: Option<GameInfo>) -> Project {
        Project {
            name: name.to_string(),
            description: Some("A test game".to_string()),
            version: "0.1.0".to_string(),
            repository: Some("https://github.com/example/test".to_string()),
            category: None,
            featured: false,
            technologies: vec![],
            readme: String::new(),
            game,
            learned: vec![],
            broke: vec![],
            preview: None,
            released: None,
        }
    }

    #[test]
    fn empty_archive_explains_how_to_add_a_project() {
        let html = render_projects(&[]);

        assert!(html.contains("README.md"));
        assert!(html.contains(r#"id="archive""#));
    }

    #[test]
    fn rows_are_numbered_and_link_to_their_page() {
        let html = render_projects(&[project("Rust Shell", None), project("Pong", None)]);

        assert!(html.contains("001"));
        assert!(html.contains("002"));
        assert!(html.contains(r#"href="projects/rust-shell/""#));
    }

    #[test]
    fn rows_pick_a_preview_kind() {
        let html = render_projects(&[project("Pong", None), project("hexview", None)]);

        assert!(html.contains(r#"data-kind="game""#));
        assert!(html.contains(r#"data-kind="system""#));
    }

    #[test]
    fn playable_game_shows_a_badge() {
        let game = GameInfo {
            play_url: Some("https://example.test/".to_string()),
            ..GameInfo::default()
        };

        let html = render_projects(&[project("Pong", Some(game))]);

        assert!(html.contains("Playable"));
    }

    #[test]
    fn rows_carry_the_name_and_version_for_the_hover_card() {
        let html = render_projects(&[project("Pong", None)]);

        assert!(html.contains(r#"data-name="Pong""#));
        assert!(html.contains(r#"data-version="0.1.0""#));
    }

    #[test]
    fn app_rows_use_the_window_scene() {
        let app = GameInfo {
            desktop_app: true,
            ..GameInfo::default()
        };

        let html = render_projects(&[project("quick-launch", Some(app))]);

        assert!(html.contains(r#"data-kind="app""#));
        assert!(html.contains("app-scene"));
        assert!(!html.contains("<canvas"));
    }

    #[test]
    fn the_hover_card_has_a_controller_scene() {
        let html = render_float_preview();

        assert!(html.contains(r#"data-scene="game""#));
        assert!(html.contains(r#"data-scene="app""#));
        assert!(html.contains("<canvas"));
    }

    #[test]
    fn game_rows_show_the_controller_inline_for_touch_screens() {
        let html = render_projects(&[project("Pong", None), project("hexview", None)]);

        assert!(html.contains("data-pad-scene"));
        assert!(html.contains(r#"data-preview="system""#));
    }

    #[test]
    fn titles_are_escaped() {
        let html = render_projects(&[project("<b>x</b>", None)]);

        assert!(!html.contains("<b>x</b>"));
    }
}
