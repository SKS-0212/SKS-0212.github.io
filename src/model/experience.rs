#[derive(Debug)]
pub struct Experience {
    pub company: String,
    pub role: String,
    pub start: String,
    pub end: Option<String>,
    pub description: String,
    pub highlights: Vec<String>,
}
