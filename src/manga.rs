use std::io::Read;
use std::path::Path;

use image::DynamicImage;

pub struct Page {
    pub name: String,
    pub image: Option<DynamicImage>,
}

pub struct Manga {
    pub title: String,
    pub pages: Vec<Page>,
    pub current: usize,
    pub fit_width: bool,
    pub double_page: bool,
}

impl Manga {
    pub fn empty() -> Self {
        Self {
            title: String::new(),
            pages: Vec::new(),
            current: 0,
            fit_width: true,
            double_page: false,
        }
    }

    pub fn load(path: &Path) -> anyhow::Result<Manga> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Manga")
            .to_string();
        let mut pages = Vec::new();
        if ext == "cbz" || ext == "zip" {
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
            for name in names {
                let lower = name.to_ascii_lowercase();
                if lower.ends_with(".png")
                    || lower.ends_with(".jpg")
                    || lower.ends_with(".jpeg")
                    || lower.ends_with(".webp")
                    || lower.ends_with(".gif")
                {
                    let mut bytes = Vec::new();
                    if let Ok(mut f) = zip.by_name(&name) {
                        let _ = f.read_to_end(&mut bytes);
                    }
                    let image = image::load_from_memory(&bytes).ok();
                    pages.push(Page { name, image });
                }
            }
        } else if path.is_dir() {
            let mut entries: Vec<_> = std::fs::read_dir(path)?
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| {
                    let l = p.to_string_lossy().to_ascii_lowercase();
                    l.ends_with(".png")
                        || l.ends_with(".jpg")
                        || l.ends_with(".jpeg")
                        || l.ends_with(".webp")
                        || l.ends_with(".gif")
                })
                .collect();
            entries.sort();
            for p in entries {
                let name = p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                let image = image::open(&p).ok();
                pages.push(Page { name, image });
            }
        } else {
            anyhow::bail!("unsupported manga format: {ext}");
        }
        Ok(Manga {
            title,
            pages,
            current: 0,
            fit_width: true,
            double_page: false,
        })
    }

    pub fn next_page(&mut self) {
        if self.current + 1 < self.pages.len() {
            self.current += 1;
        }
    }

    pub fn prev_page(&mut self) {
        self.current = self.current.saturating_sub(1);
    }
}
