use super::utils::escape_html;
use crate::model::profile::Profile;

fn spec_row(label: &str, value_html: &str) -> String {
    format!(
        r#"
            <div class="spec-row">
                <dt class="spec-label">{label}</dt>
                <dd class="spec-value body-5">{value_html}</dd>
            </div>"#
    )
}

/// Skills that behave like the project titles: hover one and the rest dim.
fn skill_list(items: &[String]) -> String {
    let skills: String = items
        .iter()
        .map(|skill| {
            let skill = escape_html(skill);

            format!(r#"<li class="skill" tabindex="0" data-text="{skill}">{skill}</li>"#)
        })
        .collect();

    format!(r#"<ul class="skill-list">{skills}</ul>"#)
}

/// Grouped skills when groups are configured, otherwise one flat list.
fn render_skills(profile: &Profile) -> String {
    if !profile.skill_groups.is_empty() {
        let groups: String = profile
            .skill_groups
            .iter()
            .filter(|group| !group.items.is_empty())
            .map(|group| {
                format!(
                    r#"<div class="skill-group"><p class="skill-group-label">{}</p>{}</div>"#,
                    escape_html(&group.name),
                    skill_list(&group.items)
                )
            })
            .collect();

        return format!(r#"<div class="skill-groups">{groups}</div>"#);
    }

    if profile.skills.is_empty() {
        return String::new();
    }

    skill_list(&profile.skills)
}

pub(super) fn render_about(profile: &Profile) -> String {
    let bio = escape_html(&profile.bio);

    let mut rows = spec_row("Role", &escape_html(&profile.headline));

    if let Some(location) = &profile.location {
        rows.push_str(&spec_row("Location", &escape_html(location)));
    }

    let skills_html = render_skills(profile);

    if !skills_html.is_empty() {
        rows.push_str(&spec_row("Skills", &skills_html));
    }

    format!(
        r#"
<section class="section container reveal" id="about">
    <div class="section-head">
        <p class="eyebrow">About</p>
        <h2 class="heading-3">Who keeps pressing the buttons</h2>
    </div>
    <div class="about-grid">
        <p class="about-text body-3">{bio}</p>
        <dl class="spec-list">{rows}
        </dl>
    </div>
</section>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::profile::SkillGroup;

    fn profile() -> Profile {
        Profile {
            name: "Sam".to_string(),
            headline: "Engineer".to_string(),
            bio: "Bio".to_string(),
            location: None,
            skills: vec!["Rust".to_string()],
            skill_groups: vec![],
            email: None,
            links: vec![],
            sections: vec![],
            resume: None,
        }
    }

    #[test]
    fn flat_skills_render_without_groups() {
        let html = render_about(&profile());

        assert!(html.contains(r#"data-text="Rust""#));
        assert!(!html.contains("skill-group-label"));
    }

    #[test]
    fn groups_replace_the_flat_list() {
        let mut item = profile();
        item.skill_groups = vec![SkillGroup {
            name: "Languages".to_string(),
            items: vec!["Java".to_string()],
        }];

        let html = render_about(&item);

        assert!(html.contains("Languages"));
        assert!(html.contains(r#"data-text="Java""#));
        assert!(!html.contains(r#"data-text="Rust""#));
    }

    #[test]
    fn empty_groups_are_skipped_and_names_escaped() {
        let mut item = profile();
        item.skill_groups = vec![
            SkillGroup {
                name: "Empty".to_string(),
                items: vec![],
            },
            SkillGroup {
                name: "<b>x</b>".to_string(),
                items: vec!["Go".to_string()],
            },
        ];

        let html = render_about(&item);

        assert!(!html.contains("Empty"));
        assert!(!html.contains("<b>x</b>"));
    }
}
