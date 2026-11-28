use crate::model::profile::Profile;

use super::shell::render_document;

/// Privacy statement, served at `privacy/`.
pub fn render_privacy(profile: &Profile) -> String {
    let body = r#"
        <p>This site is static. It has no accounts, no analytics and no advertising, and it sets no cookies.</p>
        <p>Your light or dark theme choice is saved in your browser's local storage on your own device. It is never sent anywhere.</p>
        <p>Pages load fonts from Google Fonts and icons from jsDelivr. Those services receive your IP address and browser details when a page loads.</p>
        <p>Games open from GitHub Pages and downloads come from GitHub Releases. GitHub's own privacy statement applies to those requests.</p>
        <p>Games run inside your browser. Whether a game stores data locally is up to that game.</p>
        <p>The contact form never sends anything to this site. It prepares a draft in your own email app, and you decide whether to send it.</p>
"#;

    render_legal(profile, "Privacy", body)
}

/// Terms of use, served at `terms/`.
pub fn render_terms(profile: &Profile) -> String {
    let body = r#"
        <p>The games and downloads on this site are provided as they are, without warranty of any kind.</p>
        <p>Download files only from the release links on this site and scan them as you would any program before running them.</p>
        <p>Each game's license is stated in its source repository. If a repository has no license, all rights stay with the author.</p>
"#;

    render_legal(profile, "Terms", body)
}

fn render_legal(profile: &Profile, title: &str, body: &str) -> String {
    let main_html = format!(
        r#"
<section class="page-narrow container">
    <h1 class="heading-3">{title}</h1>
    <div class="prose">{body}</div>
</section>"#
    );

    render_document(
        &format!("{title} · {}", profile.name),
        &format!("{title} for {}", profile.name),
        "../",
        profile,
        &main_html,
    )
}

/// The 404 page. Uses absolute paths because it is served from any address.
pub fn render_not_found(profile: &Profile) -> String {
    let main_html = r#"
<section class="container">
    <div class="not-found">
        <p class="eyebrow">Game over</p>
        <h1 class="heading-2">You walked off the map.</h1>
        <p class="body-3 hero-sub">This level does not exist. Maybe it was never built, or maybe I deleted it in a panic.</p>
        <a class="button button-primary" href="/#archive">Respawn at the shelf</a>
    </div>
</section>"#;

    render_document(
        &format!("Page not found · {}", profile.name),
        "The page you asked for does not exist.",
        "/",
        profile,
        main_html,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> Profile {
        Profile {
            name: "Sam".to_string(),
            headline: String::new(),
            bio: String::new(),
            location: None,
            skills: vec![],
            skill_groups: vec![],
            email: None,
            links: vec![],
            sections: vec![],
            resume: None,
        }
    }

    #[test]
    fn legal_pages_use_the_right_asset_prefix() {
        assert!(render_privacy(&profile()).contains("../assets/style.css"));
        assert!(render_terms(&profile()).contains("../assets/style.css"));
    }

    #[test]
    fn not_found_uses_absolute_paths() {
        let html = render_not_found(&profile());

        assert!(html.contains(r#"href="/assets/style.css""#));
        assert!(html.contains("Respawn"));
    }
}
