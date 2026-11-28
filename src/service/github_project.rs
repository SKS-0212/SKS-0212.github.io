use crate::github::client::GithubClient;
use crate::github::error::GithubError;
use crate::github::model::{GithubRelease, GithubRepository};
use crate::model::game::{Download, GameInfo, Platform};
use crate::model::project::Project;
use crate::scanner::cargo::CargoScanError;
use crate::scanner::cargo::parse_cargo;
use crate::scanner::readme::ReadmeScanError;
use crate::scanner::readme::parse_readme;

#[derive(Debug)]
pub enum GithubProjectError {
    GithubRequestError(GithubError),
    CargoParsingError(CargoScanError),
    ReadmeParsingError(ReadmeScanError),
    InvalidRepositoryName(String),
}

impl From<GithubError> for GithubProjectError {
    fn from(value: GithubError) -> Self {
        GithubProjectError::GithubRequestError(value)
    }
}
impl From<CargoScanError> for GithubProjectError {
    fn from(value: CargoScanError) -> Self {
        GithubProjectError::CargoParsingError(value)
    }
}

impl From<ReadmeScanError> for GithubProjectError {
    fn from(value: ReadmeScanError) -> Self {
        GithubProjectError::ReadmeParsingError(value)
    }
}

impl std::fmt::Display for GithubProjectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GithubRequestError(error) => write!(f, "GitHub request failed: {error}"),
            Self::CargoParsingError(error) => write!(f, "Cargo parsing failed: {error}"),
            Self::ReadmeParsingError(error) => write!(f, "README parsing failed: {error}"),
            Self::InvalidRepositoryName(name) => {
                write!(f, "Invalid GitHub repository name: {name}")
            }
        }
    }
}

impl std::error::Error for GithubProjectError {}

pub fn load_github_project(
    client: &GithubClient,
    repository: &GithubRepository,
) -> Result<Option<Project>, GithubProjectError> {
    let (owner, repo) = repository
        .full_name
        .split_once('/')
        .filter(|(owner, repo)| !owner.is_empty() && !repo.is_empty() && !repo.contains('/'))
        .ok_or_else(|| GithubProjectError::InvalidRepositoryName(repository.full_name.clone()))?;

    let cargo_content = client.fetch_file(owner, repo, "Cargo.toml")?;

    let Some(cargo_content) = cargo_content else {
        return Ok(None);
    };

    let readme_content = client.fetch_file(owner, repo, "README.md")?;

    let Some(readme_content) = readme_content else {
        return Ok(None);
    };

    let mut project = build_github_project(repository, &cargo_content, &readme_content)?;

    if repository.is_game() || repository.is_app() {
        let release = client.fetch_latest_release(owner, repo)?;

        if let Some(published) = release_date(release.as_ref()) {
            project.released = Some(published);
        }

        project.game = Some(build_game_info(owner, repository, release));
    }

    Ok(Some(project))
}

/// When the release was published. Drafts have not been released yet.
fn release_date(release: Option<&GithubRelease>) -> Option<String> {
    release
        .filter(|release| !release.draft)
        .and_then(|release| release.published_at.clone())
}

/// Builds the playable and downloadable data for a game or app repository.
///
/// A game's browser build is expected at the repository's GitHub Pages address.
/// An app never gets one, even if Pages is on for its documentation.
pub fn build_game_info(
    owner: &str,
    repository: &GithubRepository,
    release: Option<GithubRelease>,
) -> GameInfo {
    let desktop_app = repository.is_app();
    let play_url = (repository.has_pages && !desktop_app).then(|| {
        format!(
            "https://{}.github.io/{}/",
            owner.to_ascii_lowercase(),
            repository.name
        )
    });

    let Some(release) = release.filter(|release| !release.draft) else {
        return GameInfo {
            desktop_app,
            play_url,
            ..GameInfo::default()
        };
    };

    let downloads = release
        .assets
        .into_iter()
        .map(|asset| Download {
            platform: Platform::from_asset_name(&asset.name),
            name: asset.name,
            url: asset.browser_download_url,
            size_bytes: asset.size,
        })
        .collect();

    GameInfo {
        desktop_app,
        play_url,
        release_tag: Some(release.tag_name),
        release_url: Some(release.html_url),
        downloads,
    }
}

pub fn build_github_project(
    repository: &GithubRepository,
    cargo_content: &str,
    readme_content: &str,
) -> Result<Project, GithubProjectError> {
    let cargo = parse_cargo(cargo_content)?;
    let readme = parse_readme(readme_content)?;

    let project = Project {
        name: cargo.package.name,
        description: cargo
            .package
            .description
            .or_else(|| repository.description.clone()),
        version: cargo.package.version,
        repository: Some(repository.html_url.clone()),
        category: readme.metadata.category,
        featured: readme.metadata.featured,
        technologies: vec![],
        readme: readme.content,
        game: None,
        learned: readme.metadata.learned,
        broke: readme.metadata.broke,
        preview: readme.metadata.preview,
        released: repository.created_at.clone(),
    };

    Ok(project)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game_repository(has_pages: bool) -> GithubRepository {
        GithubRepository {
            name: "Pong".to_string(),
            full_name: "Example/Pong".to_string(),
            html_url: "https://github.com/Example/Pong".to_string(),
            description: None,
            language: Some("Rust".to_string()),
            private: false,
            fork: false,
            topics: vec!["rustfolio-game".to_string()],
            has_pages,
            created_at: None,
        }
    }

    fn release(draft: bool) -> GithubRelease {
        serde_json::from_value(serde_json::json!({
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/Example/Pong/releases/tag/v0.2.0",
            "draft": draft,
            "published_at": "2026-11-20T10:00:00Z",
            "assets": [
                {"name": "pong-windows.zip", "browser_download_url": "https://example.test/w.zip", "size": 2048},
                {"name": "pong-linux.zip", "browser_download_url": "https://example.test/l.zip", "size": 4096}
            ]
        }))
        .expect("Valid release")
    }

    #[test]
    fn game_info_has_play_url_and_downloads() {
        let repository = game_repository(true);
        let info = build_game_info("Example", &repository, Some(release(false)));

        assert_eq!(
            info.play_url.as_deref(),
            Some("https://example.github.io/Pong/")
        );
        assert_eq!(info.release_tag.as_deref(), Some("v0.2.0"));
        assert_eq!(info.downloads.len(), 2);
        assert_eq!(info.downloads[0].platform, Platform::Windows);
        assert_eq!(info.downloads[1].platform, Platform::Linux);
    }

    #[test]
    fn game_without_pages_or_release_has_nothing_to_offer() {
        let repository = game_repository(false);
        let info = build_game_info("Example", &repository, None);

        assert_eq!(info, GameInfo::default());
    }

    #[test]
    fn draft_releases_are_ignored() {
        let repository = game_repository(true);
        let info = build_game_info("Example", &repository, Some(release(true)));

        assert!(info.downloads.is_empty());
        assert!(info.play_url.is_some());
    }

    #[test]
    fn only_a_published_release_gives_a_release_date() {
        assert_eq!(
            release_date(Some(&release(false))).as_deref(),
            Some("2026-11-20T10:00:00Z")
        );
        assert_eq!(release_date(Some(&release(true))), None);
        assert_eq!(release_date(None), None);
    }

    #[test]
    fn app_gets_downloads_but_no_play_url() {
        let mut repository = game_repository(true);
        repository.topics = vec!["rustfolio-app".to_string()];

        let info = build_game_info("Example", &repository, Some(release(false)));

        assert!(info.desktop_app);
        assert_eq!(info.play_url, None);
        assert_eq!(info.downloads.len(), 2);
    }

    #[test]
    fn game_topic_wins_over_app_topic() {
        let mut repository = game_repository(true);
        repository.topics.push("rustfolio-app".to_string());

        let info = build_game_info("Example", &repository, None);

        assert!(!info.desktop_app);
        assert!(info.play_url.is_some());
    }

    #[test]
    fn only_topic_marks_a_game() {
        assert!(game_repository(false).is_game());

        let mut repository = game_repository(false);
        repository.topics.clear();
        assert!(!repository.is_game());
    }

    #[test]
    fn builds_project_from_github_content() {
        // Arrange: Create sample GitHub repository metadata
        let repository = GithubRepository {
            name: "rust-shell".to_string(),
            full_name: "example/rust-shell".to_string(),
            html_url: "https://github.com/example/rust-shell".to_string(),
            description: Some("A Rust shell project".to_string()),
            language: Some("Rust".to_string()),
            private: false,
            fork: false,
            topics: vec![],
            has_pages: false,
            created_at: None,
        };

        // Arrange: Sample Cargo.toml
        let cargo_content = r#"
[package]
name = "rust-shell"
version = "0.1.0"
edition = "2024"
description = "A Unix-like shell written in Rust"
"#;

        // Arrange: Sample README.md
        let readme_content = r#"---
category: Systems Programming
featured: true
---
# Rust Shell

A shell built with Rust.
"#;

        // Act: Build a Project from the provided content
        let project = build_github_project(&repository, cargo_content, readme_content)
            .expect("Project should be constructed");

        // Assert: Verify the generated Project
        assert_eq!(project.name, "rust-shell");
        assert_eq!(project.version, "0.1.0");

        assert_eq!(
            project.description.as_deref(),
            Some("A Unix-like shell written in Rust")
        );

        assert_eq!(project.category.as_deref(), Some("Systems Programming"));

        assert!(project.featured);

        assert_eq!(
            project.repository.as_deref(),
            Some("https://github.com/example/rust-shell")
        );

        assert!(project.readme.contains("# Rust Shell"));
    }

    #[test]
    fn rejects_invalid_github_cargo() {
        let repository = GithubRepository {
            name: "rust-shell".to_string(),
            full_name: "example/rust-shell".to_string(),
            html_url: "https://github.com/example/rust-shell".to_string(),
            description: None,
            language: Some("Rust".to_string()),
            private: false,
            fork: false,
            topics: vec![],
            has_pages: false,
            created_at: None,
        };

        let cargo_content = r#"
[package
name = "rust-shell"
version = "0.1.0"
"#;

        let readme_content = r#"---
category: Systems Programming
featured: true
---
# Rust Shell
"#;

        let result = build_github_project(&repository, cargo_content, readme_content);

        assert!(matches!(
            result,
            Err(GithubProjectError::CargoParsingError(_))
        ));
    }

    #[test]
    fn rejects_invalid_github_readme() {
        let repository = GithubRepository {
            name: "rust-shell".to_string(),
            full_name: "example/rust-shell".to_string(),
            html_url: "https://github.com/example/rust-shell".to_string(),
            description: None,
            language: Some("Rust".to_string()),
            private: false,
            fork: false,
            topics: vec![],
            has_pages: false,
            created_at: None,
        };

        let cargo_content = r#"
[package]
name = "rust-shell"
version = "0.1.0"
edition = "2024"
"#;

        // Invalid README: opening frontmatter without a closing delimiter.
        let readme_content = r#"---
category: Systems Programming
featured: true
"#;

        let result = build_github_project(&repository, cargo_content, readme_content);

        assert!(matches!(
            result,
            Err(GithubProjectError::ReadmeParsingError(
                ReadmeScanError::MissingClosingDelimiter
            ))
        ));
    }

    #[test]
    fn builds_github_project_without_readme_frontmatter() {
        let repository = GithubRepository {
            name: "hexview".to_string(),
            full_name: "example/hexview".to_string(),
            html_url: "https://github.com/example/hexview".to_string(),
            description: Some("A hexadecimal file viewer".to_string()),
            language: Some("Rust".to_string()),
            private: false,
            fork: false,
            topics: vec![],
            has_pages: false,
            created_at: None,
        };

        let cargo_content = r#"
[package]
name = "hexview"
version = "0.1.0"
edition = "2024"
description = "A hexadecimal file viewer"
"#;

        let readme_content = "# Hexview\n\nA hexadecimal file viewer written in Rust.";

        let result = build_github_project(&repository, cargo_content, readme_content)
            .expect("GitHub project should load without README frontmatter");

        assert_eq!(result.name, "hexview");
        assert_eq!(result.version, "0.1.0");
        assert_eq!(result.readme, readme_content);
        assert_eq!(result.category, None);
        assert!(!result.featured);
        assert!(result.technologies.is_empty());

        assert_eq!(
            result.repository.as_deref(),
            Some("https://github.com/example/hexview")
        );
    }
}
