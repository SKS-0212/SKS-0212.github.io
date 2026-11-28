use std::path::Path;

/// The resume must have this name inside the assets folder.
const RESUME_FILE: &str = "resume.pdf";

/// Returns the resume's path from the site root when the assets folder has one.
pub fn find_resume(assets_dir: &Path) -> Option<String> {
    assets_dir
        .join(RESUME_FILE)
        .is_file()
        .then(|| format!("assets/{RESUME_FILE}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn there_is_no_resume_until_the_file_exists() {
        let assets = tempfile::tempdir().unwrap();

        assert_eq!(find_resume(assets.path()), None);

        fs::write(assets.path().join("resume.pdf"), "%PDF").unwrap();

        assert_eq!(
            find_resume(assets.path()).as_deref(),
            Some("assets/resume.pdf")
        );
    }
}
