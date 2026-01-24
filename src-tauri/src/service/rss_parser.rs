use crate::models::rss_item::Item;
use rss::Channel;

pub fn rss_to_json(url: String) -> Result<String, Box<dyn std::error::Error>> {
    let content = reqwest::blocking::get(url)?.text()?;
    let channel = Channel::read_from(content.as_bytes())?;

    let items: Vec<Item> = channel
        .items()
        .iter()
        .map(|item| Item {
            title: item.title().unwrap_or("").to_string(),
            link: item.link().unwrap_or("").to_string(),
            description: item.description().unwrap_or("").to_string(),
        })
        .collect();

    let json = serde_json::to_string(&items)?;

    Ok(json)
}