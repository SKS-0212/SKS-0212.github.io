use crate::generator::html::utils::escape_html;
use crate::model::experience::Experience;
use crate::model::profile::Profile;

pub(super) fn render_experience(experiences: &[Experience], profile: &Profile) -> String {
    if experiences.is_empty() {
        return String::new();
    }

    let items: String = experiences.iter().map(render_experience_item).collect();
    let resume_html = render_resume_button(profile);

    format!(
        r#"
<section class="section container reveal" id="experience">
    <div class="section-head">
        <p class="eyebrow">Experience</p>
        <h2 class="heading-3">Where I have worked</h2>{resume_html}
    </div>
    <div class="experience-list">{items}</div>
</section>
"#
    )
}

/// The homepage sits at the site root, so the path needs no prefix.
fn render_resume_button(profile: &Profile) -> String {
    let Some(resume) = &profile.resume else {
        return String::new();
    };

    let url = escape_html(resume);
    let name = escape_html(&profile.name);

    format!(
        r#"
        <div><a class="button" href="./{url}" download="{name} Resume.pdf"><i class="ph ph-download-simple" aria-hidden="true"></i>Download resume</a></div>"#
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

    fn experience() -> Experience {
        Experience {
            company: "Engines".to_string(),
            role: "Programmer".to_string(),
            start: "1843".to_string(),
            end: None,
            description: String::new(),
            highlights: vec![],
        }
    }

    #[test]
    fn a_resume_adds_a_download_button() {
        let html = render_experience(&[experience()], &profile(Some("assets/resume.pdf")));

        assert!(html.contains(r#"href="./assets/resume.pdf""#));
        assert!(html.contains(r#"download="Ada Resume.pdf""#));
    }

    #[test]
    fn there_is_no_button_without_a_resume() {
        let html = render_experience(&[experience()], &profile(None));

        assert!(!html.contains("Download resume"));
    }
}
