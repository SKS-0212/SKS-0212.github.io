use super::utils::escape_html;
use crate::model::profile::Profile;

/// The contact section. Nothing is sent to this site: the form builds a draft
/// in the visitor's own email app.
///
/// The address is split into two attributes and joined by a script, so it does
/// not appear as a plain address in the page source for simple scrapers.
pub(super) fn render_contact(profile: &Profile) -> String {
    let Some(email) = profile.email.as_deref() else {
        return String::new();
    };

    let Some((user, domain)) = email.split_once('@') else {
        return String::new();
    };

    let user = escape_html(user);
    let domain = escape_html(domain);
    let name = escape_html(&profile.name);
    let spoken = format!("{user} at {domain}").replace('.', " dot ");

    format!(
        r##"
<section class="section container reveal" id="contact">
    <div class="section-head">
        <p class="eyebrow">Contact</p>
        <h2 class="heading-3">Let us build something together</h2>
        <p class="section-note body-3">Write to me about a project, a job or a bug you found. The form opens a draft in your email app, so nothing is stored on this site.</p>
    </div>

    <div class="contact-grid">
        <div class="contact-direct hud">
            <p class="spec-label">Email</p>
            <a class="contact-email heading-5" href="#contact" data-contact-email data-user="{user}" data-domain="{domain}">Show email address</a>
            <noscript><p class="body-6 contact-fallback">{spoken}</p></noscript>
            <div class="contact-actions">
                <button type="button" class="button button-small" data-copy-email>Copy address</button>
                <span class="contact-status body-6" role="status" aria-live="polite" data-copy-status></span>
            </div>
        </div>

        <form class="contact-form" data-contact-form data-recipient-name="{name}" novalidate>
            <div class="field">
                <label class="field-label" for="contact-name">Your name</label>
                <input class="field-input" id="contact-name" name="name" type="text" autocomplete="name" required>
                <p class="field-error body-6" data-error-for="name" hidden></p>
            </div>

            <div class="field">
                <label class="field-label" for="contact-subject">Subject <span class="field-hint">optional</span></label>
                <input class="field-input" id="contact-subject" name="subject" type="text" autocomplete="off">
            </div>

            <div class="field">
                <label class="field-label" for="contact-message">Message</label>
                <textarea class="field-input field-area" id="contact-message" name="message" rows="5" required></textarea>
                <p class="field-error body-6" data-error-for="message" hidden></p>
            </div>

            <div class="contact-submit">
                <button type="submit" class="button button-primary"><i class="ph ph-paper-plane-tilt" aria-hidden="true"></i>Open in my email app</button>
                <p class="contact-status body-6" role="status" aria-live="polite" data-form-status></p>
            </div>

            <div class="contact-alternatives" data-alternatives hidden>
                <p class="body-6 contact-status">No email app on this computer? Send the same message another way:</p>
                <div class="contact-actions">
                    <a class="button button-small" data-gmail target="_blank" rel="noopener noreferrer"><i class="ph ph-arrow-up-right" aria-hidden="true"></i>Write in Gmail</a>
                    <a class="button button-small" data-outlook target="_blank" rel="noopener noreferrer"><i class="ph ph-arrow-up-right" aria-hidden="true"></i>Write in Outlook</a>
                    <button type="button" class="button button-small" data-copy-message>Copy message</button>
                </div>
            </div>
        </form>
    </div>
</section>
"##
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(email: Option<&str>) -> Profile {
        Profile {
            name: "Sam".to_string(),
            headline: String::new(),
            bio: String::new(),
            location: None,
            skills: vec![],
            skill_groups: vec![],
            email: email.map(str::to_string),
            links: vec![],
            sections: vec![],
            resume: None,
        }
    }

    #[test]
    fn no_email_means_no_section() {
        assert!(render_contact(&profile(None)).is_empty());
        assert!(render_contact(&profile(Some("not an address"))).is_empty());
    }

    #[test]
    fn the_address_is_not_written_in_one_piece() {
        let html = render_contact(&profile(Some("sam.dev@example.com")));

        assert!(html.contains(r#"data-user="sam.dev""#));
        assert!(html.contains(r#"data-domain="example.com""#));
        assert!(!html.contains("sam.dev@example.com"));
        assert!(!html.contains("mailto:"));
    }

    #[test]
    fn the_form_has_the_expected_fields() {
        let html = render_contact(&profile(Some("sam@example.com")));

        assert!(html.contains(r#"name="name""#));
        assert!(html.contains(r#"name="message""#));
        assert!(html.contains("data-contact-form"));
    }
}
