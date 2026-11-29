pub mod epub;
pub mod pdf;
pub mod plain;

pub struct Book {
    pub title: String,
    pub chapters: Vec<LoadedChapter>,
    pub current: usize,
    pub scroll: f32,
}

pub struct LoadedChapter {
    pub title: String,
    pub text: String,
}

impl Book {
    pub fn empty() -> Self {
        Self {
            title: String::new(),
            chapters: Vec::new(),
            current: 0,
            scroll: 0.0,
        }
    }

    pub fn load(path: &std::path::Path) -> anyhow::Result<Book> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Book")
            .to_string();
        let chapters = match ext.as_str() {
            "epub" => epub::load(path)?,
            "pdf" => pdf::load(path)?,
            "txt" | "md" => plain::load(path)?,
            _ => anyhow::bail!("unsupported reader format: {ext}"),
        };
        Ok(Book {
            title,
            chapters,
            current: 0,
            scroll: 0.0,
        })
    }
}
