use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

use super::LoadedChapter;
use crate::chapters::Chapter;

fn strip_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    let decoded = out
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"");
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn load(path: &Path) -> anyhow::Result<Vec<LoadedChapter>> {
    let file = std::fs::File::open(path)?;
    let mut zip = zip::ZipArchive::new(file)?;
    let mut names: Vec<String> = (0..zip.len())
        .filter_map(|i| {
            zip.by_index(i)
                .ok()
                .and_then(|f| f.name().ok().map(|n| n.to_string()))
        })
        .collect();
    names.sort();

    let opf_name = names
        .iter()
        .find(|n| n.to_ascii_lowercase().ends_with(".opf"))
        .cloned();
    let mut spine_ids: Vec<String> = Vec::new();
    let mut manifest: HashMap<String, String> = HashMap::new();
    let mut base = String::new();
    if let Some(opf) = &opf_name {
        if let Some((dir, _)) = opf.rsplit_once('/') {
            base = format!("{dir}/");
        }
        let mut xml = String::new();
        if let Ok(mut f) = zip.by_name(opf) {
            let _ = f.read_to_string(&mut xml);
        }
        let mut reader = quick_xml::Reader::from_str(&xml);
        let mut buf = Vec::new();
        let mut in_spine = false;
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(quick_xml::events::Event::Start(e)) => {
                    let name = e.local_name();
                    let name = name.as_ref();
                    if name == "item" {
                        let mut id = String::new();
                        let mut href = String::new();
                        for a in e.attributes().flatten() {
                            let key = a.key.local_name();
                            let val = a
                                .unescape_value()
                                .map(|v| v.to_string())
                                .unwrap_or_default();
                            if key.as_ref() == "id" {
                                id = val;
                            } else if key.as_ref() == "href" {
                                href = val;
                            }
                        }
                        if !id.is_empty() && !href.is_empty() {
                            manifest.insert(id, href);
                        }
                    } else if name == "spine" {
                        in_spine = true;
                    } else if name == "itemref" && in_spine {
                        for a in e.attributes().flatten() {
                            if a.key.local_name().as_ref() == "idref" {
                                spine_ids.push(
                                    a.unescape_value()
                                        .map(|v| v.to_string())
                                        .unwrap_or_default(),
                                );
                            }
                        }
                    }
                }
                Ok(quick_xml::events::Event::End(e)) => {
                    if e.local_name().as_ref() == "spine" {
                        in_spine = false;
                    }
                }
                Ok(quick_xml::events::Event::Eof) => break,
                Err(_) => break,
                _ => {}
            }
            buf.clear();
        }
    }

    let mut chapters = Vec::new();
    let order: Vec<String> = if spine_ids.is_empty() {
        names
            .iter()
            .filter(|n| n.ends_with(".html") || n.ends_with(".xhtml") || n.ends_with(".htm"))
            .cloned()
            .collect()
    } else {
        spine_ids
            .iter()
            .filter_map(|id| manifest.get(id).map(|h| format!("{base}{h}")))
            .collect()
    };
    for (i, name) in order.iter().enumerate() {
        let mut html = String::new();
        if let Ok(mut f) = zip.by_name(name) {
            let _ = f.read_to_string(&mut html);
        }
        if html.is_empty() {
            continue;
        }
        chapters.push(LoadedChapter {
            title: format!("Chapter {}", i + 1),
            text: strip_tags(&html),
        });
    }
    if chapters.is_empty() {
        chapters.push(LoadedChapter {
            title: "Book".to_string(),
            text: String::new(),
        });
    }
    Ok(chapters)
}

pub fn epub_chapters(path: &Path) -> anyhow::Result<Vec<Chapter>> {
    let ch = load(path)?;
    Ok(ch
        .iter()
        .enumerate()
        .map(|(i, c)| Chapter {
            title: c.title.clone(),
            start: i as f64,
            end: (i + 1) as f64,
        })
        .collect())
}
