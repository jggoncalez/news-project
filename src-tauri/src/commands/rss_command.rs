use crate::service::rss_parser;

#[tauri::command]
pub fn get_rss_url(url: String) -> Result<String, String>{
    rss_parser::rss_to_json(url)
        .map_err(|e:Box<dyn std::error::Error>| e.to_string())
}