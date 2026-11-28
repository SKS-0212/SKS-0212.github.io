use super::utils::{escape_html, project_path};
use crate::model::profile::Profile;
use crate::model::project::Project;

fn is_playable(project: &Project) -> bool {
    project
        .game
        .as_ref()
        .is_some_and(|game| game.play_url.is_some())
}

fn is_downloadable(project: &Project) -> bool {
    project
        .game
        .as_ref()
        .is_some_and(|game| !game.downloads.is_empty())
}

/// Picks the entry to promote: a playable game first, then a downloadable one.
pub(super) fn spotlight(projects: &[Project]) -> Option<&Project> {
    projects
        .iter()
        .find(|project| is_playable(project))
        .or_else(|| projects.iter().find(|project| is_downloadable(project)))
        .or_else(|| projects.first())
}

/// The single primary action of the page. Used in the hero and again at the end.
pub(super) fn render_primary_cta(projects: &[Project]) -> String {
    let browse = r##"<a class="button button-primary" href="#archive">Browse the projects</a>"##;

    let Some(project) = spotlight(projects) else {
        return browse.to_string();
    };

    let name = escape_html(&project.name);
    let path = escape_html(&project_path(project));

    if is_playable(project) {
        format!(
            r##"<a class="button button-primary" href="{path}#play"><i class="ph ph-play" aria-hidden="true"></i>Play {name}</a>"##
        )
    } else if is_downloadable(project) {
        format!(
            r##"<a class="button button-primary" href="{path}#downloads"><i class="ph ph-download-simple" aria-hidden="true"></i>Download {name}</a>"##
        )
    } else {
        browse.to_string()
    }
}

/// A playful score line under the hero. Every number comes from the loaded projects.
pub(super) fn proof_line(projects: &[Project]) -> String {
    let total = projects.len();

    if total == 0 {
        return "Score: 0. Add a project to get on the board.".to_string();
    }

    let playable = projects
        .iter()
        .filter(|project| is_playable(project))
        .count();
    let downloadable = projects
        .iter()
        .filter(|project| is_downloadable(project))
        .count();

    let noun = if total == 1 { "project" } else { "projects" };

    format!("Score: {total} {noun}. {playable} playable, {downloadable} downloadable.")
}

pub(super) fn render_hero(profile: &Profile, projects: &[Project]) -> String {
    let first_name = escape_html(profile.name.split_whitespace().next().unwrap_or("there"));
    let cta_html = render_primary_cta(projects);
    let proof = escape_html(&proof_line(projects));

    format!(
        r#"
<section class="hero container">
    <div class="hero-inner">
        <p class="eyebrow">System online<span class="caret" aria-hidden="true"></span></p>
        <p class="hello body-2">Hi, I am {first_name}.</p>
        <h1 class="hero-title heading-1">I build things to learn Rust. A few of them even work.</h1>
        <p class="hero-sub body-3">Try them in your browser or take them home. Bugs are included at no extra cost.</p>
        <div class="hero-actions">
            {cta_html}
            <span class="proof-line">{proof}</span>
        </div>
    </div>
</section>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::game::GameInfo;

    fn project(name: &str, game: Option<GameInfo>) -> Project {
        Project {
            name: name.to_string(),
            description: None,
            version: "0.1.0".to_string(),
            repository: None,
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

    fn playable() -> GameInfo {
        GameInfo {
            play_url: Some("https://example.test/pong/".to_string()),
            ..GameInfo::default()
        }
    }

    #[test]
    fn empty_archive_points_to_the_archive() {
        assert!(render_primary_cta(&[]).contains("#archive"));
        assert!(proof_line(&[]).starts_with("Score: 0"));
    }

    #[test]
    fn primary_action_prefers_a_playable_game() {
        let projects = vec![project("tool", None), project("Pong", Some(playable()))];

        let cta = render_primary_cta(&projects);

        assert!(cta.contains("projects/pong/#play"));
        assert!(cta.contains("Play Pong"));
    }

    #[test]
    fn proof_line_counts_real_entries() {
        let projects = vec![project("tool", None), project("Pong", Some(playable()))];

        assert_eq!(
            proof_line(&projects),
            "Score: 2 projects. 1 playable, 0 downloadable."
        );
    }
}
