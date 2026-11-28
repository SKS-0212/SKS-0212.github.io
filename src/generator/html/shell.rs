use super::utils::escape_html;
use crate::model::profile::Profile;

/// Applies the saved theme before first paint. Dark is the default.
const INIT_SCRIPT: &str = r#"(function(){var d=document.documentElement;d.classList.add("js");try{var t=localStorage.getItem("rustfolio-theme");d.dataset.theme=(t==="light"||t==="dark")?t:"dark";}catch(e){d.dataset.theme="dark";}})();"#;

/// Wraps page content in the shared document, navigation and footer.
///
/// `root` is the path prefix that reaches the site root from the page,
/// such as `./`, `../../` or `/`.
pub(super) fn render_document(
    title: &str,
    description: &str,
    root: &str,
    profile: &Profile,
    main_html: &str,
) -> String {
    let title = escape_html(title);
    let description = escape_html(description);
    let root_attr = escape_html(root);
    let nav_html = render_nav(profile, root);
    let footer_html = render_footer(profile, root);

    format!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="dark">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <meta name="color-scheme" content="dark light">
    <title>{title}</title>
    <meta name="description" content="{description}">
    <meta property="og:type" content="website">
    <meta property="og:title" content="{title}">
    <meta property="og:description" content="{description}">
    <meta name="twitter:card" content="summary">
    <link rel="icon" href="{root_attr}assets/favicon.svg" type="image/svg+xml">
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600&amp;family=Geist+Mono:wght@400;500&amp;display=swap">
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/@phosphor-icons/web@2.1.1/src/regular/style.css">
    <link rel="stylesheet" href="{root_attr}assets/style.css">
    <script>{INIT_SCRIPT}</script>
</head>
<body>
    <a class="skip-link" href="#main">Skip to content</a>
    {nav_html}
    <main id="main">
        {main_html}
    </main>
    {footer_html}
    <script src="{root_attr}assets/previews.js"></script>
    <script src="{root_attr}assets/main.js"></script>
</body>
</html>"##
    )
}

fn external_icon() -> &'static str {
    r#"<i class="ph ph-arrow-up-right" aria-hidden="true"></i>"#
}

fn render_nav(profile: &Profile, root: &str) -> String {
    let name = escape_html(&profile.name);
    let root = escape_html(root);

    let mut desktop = String::new();
    let mut mobile = String::new();

    for (index, section) in profile.sections.iter().enumerate() {
        let label = escape_html(&section.label);
        let anchor = escape_html(&section.url);
        let current = if index == 0 {
            r#" aria-current="page""#
        } else {
            ""
        };

        desktop.push_str(&format!(
            r#"
            <a class="nav-link"{current} href="{root}{anchor}">{label}</a>"#
        ));

        mobile.push_str(&format!(
            r#"
        <a class="menu-link" style="--i:{index}" href="{root}{anchor}">{label}</a>"#
        ));
    }

    let mut offset = profile.sections.len();

    if let Some(resume) = &profile.resume {
        let url = format!("{root}{}", escape_html(resume));
        let icon = external_icon();

        desktop.push_str(&format!(
            r#"
            <a class="nav-link" href="{url}" target="_blank" rel="noopener">Resume {icon}</a>"#
        ));

        mobile.push_str(&format!(
            r#"
        <a class="menu-link" style="--i:{offset}" href="{url}" target="_blank" rel="noopener">Resume</a>"#
        ));

        offset += 1;
    }

    for (index, link) in profile.links.iter().enumerate() {
        let label = escape_html(&link.label);
        let url = escape_html(&link.url);
        let step = index + offset;
        let icon = external_icon();

        desktop.push_str(&format!(
            r#"
            <a class="nav-link" href="{url}" target="_blank" rel="noopener noreferrer">{label} {icon}</a>"#
        ));

        mobile.push_str(&format!(
            r#"
        <a class="menu-link" style="--i:{step}" href="{url}" target="_blank" rel="noopener noreferrer">{label}</a>"#
        ));
    }

    format!(
        r#"<header class="site-header" data-header>
        <div class="header-inner container">
            <a class="brand" href="{root}">{name}</a>
            <nav class="nav-links" aria-label="Primary">
                {desktop}
            </nav>
            <div class="header-tools">
                <button type="button" class="icon-button" data-theme-toggle aria-label="Switch color theme">
                    <i class="ph ph-sun" aria-hidden="true"></i>
                </button>
                <button type="button" class="icon-button menu-toggle" data-menu-toggle aria-label="Open menu" aria-expanded="false" aria-controls="menu-panel">
                    <span></span><span></span>
                </button>
            </div>
        </div>
    </header>
    <nav class="menu-panel" id="menu-panel" aria-label="Menu" data-menu-panel>
        {mobile}
    </nav>"#
    )
}

fn render_footer(profile: &Profile, root: &str) -> String {
    let name = escape_html(&profile.name);
    let root = escape_html(root);
    let icon = external_icon();

    let mut links = String::new();

    for link in &profile.links {
        links.push_str(&format!(
            r#"<a class="link-quiet" href="{}" target="_blank" rel="noopener noreferrer">{} {icon}</a>"#,
            escape_html(&link.url),
            escape_html(&link.label),
        ));
    }

    format!(
        r#"<footer class="site-footer">
        <div class="container">
            <div class="footer-inner">
                <div>
                    <p class="body-4">{name}</p>
                    <p class="caption-5 footer-note">Built with Rust. Compiled on the third try. No cookies, only pixels.</p>
                </div>
                <nav class="footer-links" aria-label="Footer">
                    {links}
                    <a class="link-quiet" href="{root}privacy/">Privacy</a>
                    <a class="link-quiet" href="{root}terms/">Terms</a>
                </nav>
            </div>
        </div>
    </footer>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(resume: Option<&str>) -> Profile {
        Profile {
            name: "Ada".to_string(),
            headline: String::new(),
            bio: String::new(),
            location: None,
            skills: vec![],
            skill_groups: vec![],
            email: None,
            links: vec![],
            sections: vec![],
            resume: resume.map(str::to_string),
        }
    }

    #[test]
    fn the_resume_link_works_from_any_page_depth() {
        let html = render_nav(&profile(Some("assets/resume.pdf")), "../../");

        assert!(html.contains(r#"href="../../assets/resume.pdf""#));
    }

    #[test]
    fn there_is_no_resume_link_without_a_resume() {
        assert!(!render_nav(&profile(None), "./").contains("Resume"));
    }
}
