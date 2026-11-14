use crate::model::portfolio::Portfolio;

use super::about::render_about;
use super::contact::render_contact;
use super::experience::render_experience;
use super::hero::{render_hero, render_primary_cta};
use super::projects::{render_float_preview, render_projects};
use super::shell::render_document;
use super::tagline::{TaglineAlign, render_tagline};

// One closing line per section, each about the section it ends.
const TAGLINE_PROJECTS: &str =
    "Every game here taught me one thing. Usually that the borrow checker was right all along.";
const TAGLINE_EXPERIENCE: &str =
    "Production code is just a tutorial where the users notice your mistakes.";
const TAGLINE_ABOUT: &str = "Rust for the love of it, Flutter and Spring Boot for the day job, curiosity for everything else.";
const TAGLINE_CONTACT: &str = "Every project starts with one message. This could be yours.";

const TICKER: [&str; 5] = [
    "Playable in your browser",
    "Downloads for Windows, Linux and macOS",
    "Written in Rust",
    "Dev notes on every game",
    "Bugs included",
];

fn render_ticker() -> String {
    let items: String = TICKER
        .iter()
        .map(|text| format!("<span>{text}</span>"))
        .collect();

    // The track is doubled so the loop has no visible seam.
    format!(
        r#"<div class="marquee" aria-hidden="true"><div class="marquee-track">{items}{items}</div></div>"#
    )
}

pub fn render_portfolio(portfolio: &Portfolio) -> String {
    let profile = &portfolio.profile;
    let projects = &portfolio.projects;

    let hero_html = render_hero(profile, projects);
    let ticker_html = render_ticker();
    let projects_html = render_projects(projects);
    let projects_tagline = render_tagline(TAGLINE_PROJECTS, TaglineAlign::Left);

    // A section that is not shown gets no closing line either.
    let experience_html = render_experience(&portfolio.experience);
    let experience_tagline = if experience_html.is_empty() {
        String::new()
    } else {
        render_tagline(TAGLINE_EXPERIENCE, TaglineAlign::Right)
    };

    let about_html = render_about(profile);
    let about_tagline = render_tagline(TAGLINE_ABOUT, TaglineAlign::Center);

    let contact_html = render_contact(profile);
    let contact_tagline = if contact_html.is_empty() {
        String::new()
    } else {
        render_tagline(TAGLINE_CONTACT, TaglineAlign::Right)
    };
    let cta_html = render_primary_cta(projects);
    let float_html = render_float_preview();

    let main_html = format!(
        r#"{hero_html}
        {ticker_html}
        {projects_html}
        {projects_tagline}
        {experience_html}
        {experience_tagline}
        {about_html}
        {about_tagline}
        {contact_html}
        {contact_tagline}
        <section class="container reveal">
            <div class="final-cta">
                <h2 class="heading-3">Go on, press play.</h2>
                {cta_html}
            </div>
        </section>
        {float_html}"#
    );

    let description = format!("{}. {}", profile.name, profile.headline);

    render_document(&profile.name, &description, "./", profile, &main_html)
}
