use crate::generator::paths::SitePaths;
use crate::model::game::{GameInfo, format_size};
use crate::model::profile::Profile;
use crate::model::project::Project;

use super::game::{render_banner, render_downloads};
use super::shell::render_document;
use super::utils::{escape_html, preview_kind, project_path, render_markdown};

fn is_playable(project: &Project) -> bool {
    project
        .game
        .as_ref()
        .is_some_and(|game| game.play_url.is_some())
}

fn has_downloads(project: &Project) -> bool {
    project
        .game
        .as_ref()
        .is_some_and(|game| !game.downloads.is_empty())
}

/// The game library on the left: every game, with the current one highlighted.
fn render_library(current: &Project, all: &[Project], root: &str) -> String {
    let items: String = all
        .iter()
        .map(|project| {
            let href = escape_html(&format!("{root}{}", project_path(project)));
            let name = escape_html(&project.name);
            let is_current = project.name == current.name;
            let aria = if is_current {
                r#" aria-current="page""#
            } else {
                ""
            };

            let (state, off) = if is_playable(project) {
                ("Playable", "")
            } else if has_downloads(project) {
                ("Download", "")
            } else {
                ("Source", " is-off")
            };

            format!(
                r#"
                <a class="library-item" href="{href}"{aria}><span class="dot{off}"></span>{name}<span class="item-state">{state}</span></a>"#
            )
        })
        .collect();

    format!(
        r#"
            <aside class="library" aria-label="Projects">
                <p class="library-title">Library</p>{items}
            </aside>"#
    )
}

fn stat(value: &str, label: &str) -> String {
    format!(
        r#"<div class="stat"><strong>{}</strong><span>{label}</span></div>"#,
        escape_html(value)
    )
}

fn render_stats(project: &Project) -> String {
    let mut stats = vec![stat(&format!("v{}", project.version), "Version")];

    if let Some(game) = &project.game {
        if let Some(largest) = game
            .downloads
            .iter()
            .map(|download| download.size_bytes)
            .max()
        {
            stats.push(stat(&format_size(largest), "Download size"));
        }

        if let Some(tag) = &game.release_tag {
            stats.push(stat(tag, "Release"));
        }
    }

    if let Some(category) = &project.category {
        stats.push(stat(category, "Category"));
    }

    if !project.technologies.is_empty() {
        stats.push(stat(&project.technologies.join(", "), "Built with"));
    }

    format!(r#"<div class="stage-stats">{}</div>"#, stats.join(""))
}

fn render_list(title: &str, items: &[String]) -> String {
    let list: String = items
        .iter()
        .map(|item| format!("<li>{}</li>", escape_html(item)))
        .collect();

    format!(
        r#"<div><h3 class="title-2">{title}</h3><ul class="note-list body-6">{list}</ul></div>"#
    )
}

fn render_lessons(project: &Project) -> String {
    let mut columns = String::new();

    if !project.learned.is_empty() {
        columns.push_str(&render_list("What I learned", &project.learned));
    }

    if !project.broke.is_empty() {
        columns.push_str(&render_list("What broke", &project.broke));
    }

    if columns.is_empty() {
        return String::new();
    }

    format!(r#"<div class="stage-columns">{columns}</div>"#)
}

fn render_actions(project: &Project) -> String {
    let mut actions = String::new();
    let mut primary_used = false;

    if is_playable(project) {
        actions.push_str(
            r#"<button type="button" class="button button-primary" data-game-trigger><i class="ph ph-play" aria-hidden="true"></i>Play now</button>"#,
        );
        primary_used = true;
    }

    if has_downloads(project) {
        let class = if primary_used {
            "button"
        } else {
            "button button-primary"
        };

        actions.push_str(&format!(
            r##"<a class="{class}" href="#downloads"><i class="ph ph-download-simple" aria-hidden="true"></i>Download</a>"##
        ));
    }

    if let Some(repository) = &project.repository {
        actions.push_str(&format!(
            r#"<a class="link-quiet" href="{}" target="_blank" rel="noopener noreferrer">Source <i class="ph ph-arrow-up-right" aria-hidden="true"></i></a>"#,
            escape_html(repository)
        ));
    }

    actions
}

fn status_label(game: Option<&GameInfo>) -> &'static str {
    let playable = game.is_some_and(|game| game.play_url.is_some());
    let downloadable = game.is_some_and(|game| !game.downloads.is_empty());

    match (playable, downloadable) {
        (true, true) => "Playable and downloadable",
        (true, false) => "Playable in browser",
        (false, true) => "Download only",
        (false, false) => "Source only",
    }
}

pub fn render_project(
    project: &Project,
    paths: &SitePaths,
    profile: &Profile,
    all: &[Project],
) -> String {
    let name = escape_html(&project.name);
    let root = paths.root_prefix();
    let home_url = escape_html(&paths.home_url());
    let archive_url = escape_html(&format!("{root}#archive"));

    let description_html = project
        .description
        .as_deref()
        .map(|description| {
            format!(
                r#"<p class="stage-text body-3">{}</p>"#,
                escape_html(description)
            )
        })
        .unwrap_or_default();

    let library_html = render_library(project, all, &root);
    let banner_html = render_banner(
        project.game.as_ref(),
        &project.name,
        &project.version,
        preview_kind(project),
    );
    let status = status_label(project.game.as_ref());
    let status_class = match status {
        "Download only" => " is-download",
        "Source only" => " is-source",
        _ => "",
    };
    let actions_html = render_actions(project);
    let stats_html = render_stats(project);
    let lessons_html = render_lessons(project);
    let downloads_html = render_downloads(project.game.as_ref());

    let notes_html = if project.readme.trim().is_empty() {
        String::new()
    } else {
        format!(
            r#"
            <div class="stage-section">
                <h2 class="title-2">Dev notes</h2>
                <article class="prose">{}</article>
            </div>"#,
            render_markdown(&project.readme)
        )
    };

    let main_html = format!(
        r#"
<section class="entry-page container">
    <nav class="breadcrumb" aria-label="Breadcrumb">
        <a href="{home_url}"><i class="ph ph-arrow-left" aria-hidden="true"></i> Home</a>
        <span aria-hidden="true">/</span>
        <a href="{archive_url}">Projects</a>
        <span aria-hidden="true">/</span>
        <span aria-current="page">{name}</span>
    </nav>
    <div class="launcher">{library_html}
        <div class="stage">{banner_html}
            <div class="stage-body">
                <div class="stage-head">
                    <div>
                        <span class="game-badge{status_class}">{status}</span>
                        <h1 class="heading-4 stage-title">{name}</h1>
                    </div>
                    <div class="stage-actions">{actions_html}</div>
                </div>
                {description_html}
                {stats_html}
                {lessons_html}{downloads_html}{notes_html}
            </div>
        </div>
    </div>
</section>"#
    );

    let description = project
        .description
        .clone()
        .unwrap_or_else(|| format!("{} by {}", project.name, profile.name));

    render_document(
        &format!("{} · {}", project.name, profile.name),
        &description,
        &root,
        profile,
        &main_html,
    )
}
