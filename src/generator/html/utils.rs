use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd, html};

pub(super) fn render_markdown(markdown: &str) -> String {
    let mut html_output = String::new();
    let parser = Parser::new(markdown);

    let transformed = parser.map(|event| match event {
        Event::Start(Tag::Heading {
            level,
            id,
            classes,
            attrs,
        }) => Event::Start(Tag::Heading {
            level: shift_heading_level(level),
            id,
            classes,
            attrs,
        }),
        Event::End(TagEnd::Heading(level)) => {
            Event::End(TagEnd::Heading(shift_heading_level(level)))
        }
        event => event,
    });

    html::push_html(&mut html_output, transformed);
    html_output
}

pub(super) fn escape_html(input: &str) -> String {
    input
        .replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace("\"", "&quot;")
        .replace("'", "&#39;")
}

/// Relative path from the homepage to a project page, such as `projects/rsh/`.
pub(super) fn project_path(project: &crate::model::project::Project) -> String {
    format!(
        "projects/{}/",
        crate::generator::slug::slugify(&project.name)
    )
}

/// The preview animations. "app" is a drawn scene, the others are canvases.
const PREVIEWS: [&str; 4] = ["game", "system", "backend", "app"];

const BACKEND_WORDS: [&str; 12] = [
    "backend", "server", "api", "http", "proxy", "service", "database", "sql", "web", "site",
    "folio", "net",
];

const SYSTEM_WORDS: [&str; 9] = [
    "system", "hex", "dump", "byte", "shell", "rsh", "cli", "term", "kernel",
];

const GAME_WORDS: [&str; 9] = [
    "game", "pong", "breakout", "asteroid", "platform", "shoot", "shmup", "arcade", "puzzle",
];

fn matches_any(text: &str, words: &[&str]) -> bool {
    words.iter().any(|word| text.contains(word))
}

/// Chooses which preview represents a project: game, system, backend or app.
///
/// A desktop app (the `rustfolio-app` topic) always gets the app preview. Then
/// an explicit `preview` from the README wins. Then the category and the name
/// are matched against keywords. Projects that are listed as games default to
/// the game preview and everything else defaults to the system preview.
pub(super) fn preview_kind(project: &crate::model::project::Project) -> &'static str {
    if project.game.as_ref().is_some_and(|game| game.desktop_app) {
        return "app";
    }

    if let Some(requested) = project.preview.as_deref()
        && let Some(kind) = PREVIEWS.iter().find(|kind| **kind == requested)
    {
        return kind;
    }

    let category = project
        .category
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let name = project.name.to_ascii_lowercase();

    for text in [category.as_str(), name.as_str()] {
        if matches_any(text, &GAME_WORDS) {
            return "game";
        }

        if matches_any(text, &BACKEND_WORDS) {
            return "backend";
        }

        if matches_any(text, &SYSTEM_WORDS) {
            return "system";
        }
    }

    if project.game.is_some() {
        "game"
    } else {
        "system"
    }
}

fn shift_heading_level(level: HeadingLevel) -> HeadingLevel {
    match level {
        HeadingLevel::H1 => HeadingLevel::H4,
        HeadingLevel::H2 => HeadingLevel::H5,
        HeadingLevel::H3 => HeadingLevel::H6,

        HeadingLevel::H4 | HeadingLevel::H5 | HeadingLevel::H6 => HeadingLevel::H6,
    }
}

#[cfg(test)]
mod preview_tests {
    use super::*;
    use crate::model::game::GameInfo;
    use crate::model::project::Project;

    fn project(name: &str, category: Option<&str>, game: Option<GameInfo>) -> Project {
        Project {
            name: name.to_string(),
            description: None,
            version: "0.1.0".to_string(),
            repository: None,
            category: category.map(str::to_string),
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
    fn names_pick_the_matching_kind() {
        assert_eq!(preview_kind(&project("Pong", None, None)), "game");
        assert_eq!(preview_kind(&project("hexview", None, None)), "system");
        assert_eq!(preview_kind(&project("rsh", None, None)), "system");
        assert_eq!(preview_kind(&project("billing-api", None, None)), "backend");
    }

    #[test]
    fn the_category_is_checked_too() {
        let item = project("zzz", Some("Backend services"), None);
        assert_eq!(preview_kind(&item), "backend");

        let item = project("zzz", Some("Systems Programming"), None);
        assert_eq!(preview_kind(&item), "system");
    }

    #[test]
    fn unknown_projects_default_by_whether_they_are_games() {
        assert_eq!(preview_kind(&project("zzz", None, None)), "system");

        let game = project("zzz", None, Some(GameInfo::default()));
        assert_eq!(preview_kind(&game), "game");
    }

    #[test]
    fn a_desktop_app_gets_the_app_preview() {
        let app = GameInfo {
            desktop_app: true,
            ..GameInfo::default()
        };

        assert_eq!(preview_kind(&project("zzz", None, Some(app))), "app");
    }

    #[test]
    fn the_app_topic_wins_over_the_readme_preview() {
        let app = GameInfo {
            desktop_app: true,
            ..GameInfo::default()
        };
        let mut item = project("hexview", None, Some(app));
        item.preview = Some("system".to_string());

        assert_eq!(preview_kind(&item), "app");
    }

    #[test]
    fn an_explicit_preview_wins() {
        let mut item = project("hexview", None, None);
        item.preview = Some("backend".to_string());

        assert_eq!(preview_kind(&item), "backend");
    }

    #[test]
    fn an_unknown_explicit_preview_is_ignored() {
        let mut item = project("hexview", None, None);
        item.preview = Some("pong".to_string());

        assert_eq!(preview_kind(&item), "system");
    }
}
