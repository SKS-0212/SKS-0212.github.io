use crate::generator::html::utils::escape_html;
use crate::model::experience::Experience;

pub(super) fn render_experience(experiences: &[Experience]) -> String {
    if experiences.is_empty() {
        return String::new();
    }

    let items: String = experiences.iter().map(render_experience_item).collect();

    format!(
        r#"
<section class="section container reveal" id="experience">
    <div class="section-head">
        <p class="eyebrow">Experience</p>
        <h2 class="heading-3">Where I have worked</h2>
    </div>
    <div class="experience-list">{items}</div>
</section>
"#
    )
}

fn render_highlights(highlights: &[String]) -> String {
    if highlights.is_empty() {
        return String::new();
    }

    let items: String = highlights
        .iter()
        .map(|item| format!("<li>{}</li>", escape_html(item)))
        .collect();

    format!(r#"<ul class="note-list experience-highlights body-6">{items}</ul>"#)
}

fn render_experience_item(experience: &Experience) -> String {
    let role = escape_html(&experience.role);
    let company = escape_html(&experience.company);
    let description = escape_html(&experience.description);
    let highlights_html = render_highlights(&experience.highlights);
    let start = escape_html(&experience.start);

    let end = match &experience.end {
        Some(end) => escape_html(end),
        None => "Present".to_string(),
    };

    format!(
        r#"
        <article class="experience-item">
            <p class="experience-period">{start} to {end}</p>
            <div>
                <h3 class="title-2">{role}</h3>
                <p class="experience-company body-6">{company}</p>
                <p class="experience-description body-6">{description}</p>
                {highlights_html}
            </div>
        </article>"#
    )
}
