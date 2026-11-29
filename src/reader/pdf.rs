use std::path::Path;

use super::LoadedChapter;

pub fn load(path: &Path) -> anyhow::Result<Vec<LoadedChapter>> {
    let doc = lopdf::Document::load(path)?;
    let pages = doc.get_pages();
    let mut chapters = Vec::new();
    let mut ids: Vec<u32> = pages.values().map(|id| id.0).collect();
    ids.sort_unstable();
    for (i, id) in ids.into_iter().enumerate() {
        let text = doc.extract_text(&[id]).unwrap_or_default();
        chapters.push(LoadedChapter {
            title: format!("Page {}", i + 1),
            text,
        });
    }
    if chapters.is_empty() {
        chapters.push(LoadedChapter {
            title: "Document".to_string(),
            text: String::new(),
        });
    }
    Ok(chapters)
}
