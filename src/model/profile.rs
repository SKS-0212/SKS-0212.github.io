use crate::model::link::Link;

#[derive(Debug)]
pub struct Profile {
    pub name: String,
    pub headline: String,
    pub bio: String,
    pub location: Option<String>,
    pub skills: Vec<String>,
    pub skill_groups: Vec<SkillGroup>,
    pub email: Option<String>,
    pub links: Vec<Link>,
    /// Navigation entries that point at sections of the homepage, in order.
    pub sections: Vec<Link>,
    /// Path from the site root to the resume PDF, when there is one.
    pub resume: Option<String>,
}

#[derive(Debug)]
pub struct SkillGroup {
    pub name: String,
    pub items: Vec<String>,
}
