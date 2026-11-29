use std::path::Path;
use std::process::Command;

use serde::Serialize;

#[derive(Debug, Clone, Serialize, Default)]
pub struct Chapter {
    pub title: String,
    pub start: f64,
    pub end: f64,
}

impl Chapter {
    pub fn duration(&self) -> f64 {
        (self.end - self.start).max(0.0)
    }
}

pub fn load_chapters(path: &Path) -> anyhow::Result<Vec<Chapter>> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "m4b" | "m4a" | "mp3" | "mp4" | "mkv" | "mov" | "webm" | "ogg" => ffprobe_chapters(path),
        "epub" => crate::reader::epub::epub_chapters(path),
        "txt" | "md" => crate::reader::plain::auto_chapters(path),
        "pdf" => Ok(vec![Chapter {
            title: "Document".to_string(),
            start: 0.0,
            end: 0.0,
        }]),
        _ => Ok(Vec::new()),
    }
}

pub fn ffprobe_chapters(path: &Path) -> anyhow::Result<Vec<Chapter>> {
    let out = match Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_chapters",
            "-show_format",
        ])
        .arg(path)
        .output()
    {
        Ok(o) => o,
        Err(_) => return Ok(Vec::new()),
    };
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_default();
    let mut chapters = Vec::new();
    if let Some(arr) = json.get("chapters").and_then(|c| c.as_array()) {
        for ch in arr {
            let title = ch
                .get("tags")
                .and_then(|t| t.get("title"))
                .and_then(|t| t.as_str())
                .unwrap_or("Chapter")
                .to_string();
            let start = ch
                .get("start_time")
                .and_then(|s| s.as_str())
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0);
            let end = ch
                .get("end_time")
                .and_then(|s| s.as_str())
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(start);
            chapters.push(Chapter { title, start, end });
        }
    }
    Ok(chapters)
}

pub fn media_duration(path: &Path) -> f64 {
    let out = Command::new("ffprobe")
        .args(["-v", "quiet", "-print_format", "json", "-show_format"])
        .arg(path)
        .output();
    if let Ok(o) = out {
        if let Ok(json) = serde_json::from_slice::<serde_json::Value>(&o.stdout) {
            if let Some(d) = json
                .get("format")
                .and_then(|f| f.get("duration"))
                .and_then(|d| d.as_str())
                .and_then(|d| d.parse::<f64>().ok())
            {
                return d;
            }
        }
    }
    0.0
}
