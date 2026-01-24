use serde::Serialize;

#[derive(Serialize)]
pub struct Item {
    pub title: String,
    pub link: String,
    pub description: String,
}
