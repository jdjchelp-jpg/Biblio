use std::path::Path;

use super::LoadedChapter;
use crate::chapters::Chapter;

pub fn load(path: &Path) -> anyhow::Result<Vec<LoadedChapter>> {
    let raw = std::fs::read_to_string(path).unwrap_or_default();
    let mut chapters = Vec::new();
    let mut title = "Start".to_string();
    let mut body = String::new();
    for line in raw.lines() {
        let is_md = line.starts_with("# ") || line.starts_with("## ");
        let is_txt = line.to_ascii_lowercase().starts_with("chapter ");
        if is_md || is_txt {
            if !body.trim().is_empty() {
                chapters.push(LoadedChapter {
                    title: title.clone(),
                    text: std::mem::take(&mut body),
                });
            }
            title = line.trim_start_matches('#').trim().to_string();
            if title.is_empty() {
                title = "Chapter".to_string();
            }
            body.clear();
        } else {
            body.push_str(line);
            body.push('\n');
        }
    }
    if !body.trim().is_empty() || chapters.is_empty() {
        chapters.push(LoadedChapter { title, text: body });
    }
    Ok(chapters)
}

pub fn auto_chapters(path: &Path) -> anyhow::Result<Vec<Chapter>> {
    let chapters = load(path)?;
    Ok(chapters
        .iter()
        .enumerate()
        .map(|(i, c)| Chapter {
            title: c.title.clone(),
            start: i as f64,
            end: (i + 1) as f64,
        })
        .collect())
}
