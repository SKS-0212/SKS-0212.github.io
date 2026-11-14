use crate::model::project::Project;

use super::game::render_game_badges;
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
    r#"
<div class="float-preview hud" data-float aria-hidden="true">
    <p class="float-label"></p>
    <div class="float-screen"><canvas class="preview" width="320" height="200"></canvas></div>
    <p class="float-caption body-6"></p>
</div>
"#
    .to_string()
}

fn render_empty_state() -> String {
    r#"
    <div class="empty-state hud">
        <h3 class="title-2">No projects yet</h3>
        <p class="body-6 entry-description">The borrow checker is still reviewing my first game. To add one, give a public Rust repository on GitHub the topic <code>rustfolio-game</code>. It shows up after the next build.</p>
    </div>"#
        .to_string()
}

fn render_row(number: usize, project: &Project) -> String {
    let name = escape_html(&project.name);
    let href = escape_html(&project_path(project));
    let kind = preview_kind(project);

    let caption = escape_html(
        project
            .description
            .as_deref()
            .unwrap_or("Open the page for details."),
    );

    let badges_html = render_game_badges(project.game.as_ref());

    format!(
        r#"
        <a class="big-row" href="{href}" data-kind="{kind}" data-caption="{caption}" data-name="{name}" aria-label="Open {name}">
            <span class="big-number">{number:03}</span>
            <h3 class="heading-7 big-title" data-text="{name}">{name}</h3>
            <div class="big-meta">{badges_html}<i class="ph ph-arrow-up-right" aria-hidden="true"></i></div>
            <div class="row-preview"><canvas class="preview" width="320" height="200" data-preview="{kind}" aria-hidden="true"></canvas></div>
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
        }
    }

    #[test]
    fn empty_archive_explains_how_to_add_a_game() {
        let html = render_projects(&[]);

        assert!(html.contains("rustfolio-game"));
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
    fn titles_are_escaped() {
        let html = render_projects(&[project("<b>x</b>", None)]);

        assert!(!html.contains("<b>x</b>"));
    }
}
