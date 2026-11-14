use super::utils::escape_html;

/// Where a tagline sits on the page. Mixing these keeps the page from feeling like one column.
#[derive(Clone, Copy)]
pub(super) enum TaglineAlign {
    Left,
    Center,
    Right,
}

impl TaglineAlign {
    fn class(self) -> &'static str {
        match self {
            TaglineAlign::Left => "tagline-left",
            TaglineAlign::Center => "tagline-center",
            TaglineAlign::Right => "tagline-right",
        }
    }
}

/// A large statement whose words light up one by one while scrolling.
pub(super) fn render_tagline(text: &str, align: TaglineAlign) -> String {
    let align_class = align.class();
    let words = text
        .split_whitespace()
        .map(|word| format!(r#"<span class="tagline-word">{}</span>"#, escape_html(word)))
        .collect::<Vec<_>>()
        .join(" ");

    format!(
        r#"
<section class="tagline {align_class} container">
    <p class="tagline-text heading-2" data-tagline>{words}</p>
</section>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_each_word_and_escapes_text() {
        let html = render_tagline("Play <it> now", TaglineAlign::Left);

        assert_eq!(html.matches("tagline-word").count(), 3);
        assert!(html.contains("&lt;it&gt;"));
    }

    #[test]
    fn alignment_is_a_class() {
        assert!(render_tagline("Hi", TaglineAlign::Center).contains("tagline-center"));
        assert!(render_tagline("Hi", TaglineAlign::Right).contains("tagline-right"));
    }
}
