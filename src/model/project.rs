use crate::model::game::GameInfo;

#[derive(Debug)]
pub struct Project {
    pub name: String,
    pub description: Option<String>,
    pub version: String,
    pub repository: Option<String>,
    pub category: Option<String>,
    pub featured: bool,
    pub technologies: Vec<String>,
    pub readme: String,
    /// Present when the project is a game with a browser build or downloads.
    pub game: Option<GameInfo>,
    /// What the game taught its author.
    pub learned: Vec<String>,
    /// What went wrong while building it.
    pub broke: Vec<String>,
    /// Preferred live preview name. Chosen automatically when absent.
    pub preview: Option<String>,
    /// Date of the latest release, or of the repository when there is none.
    /// ISO 8601 text, so newer dates also sort higher. Absent for local projects.
    pub released: Option<String>,
}
