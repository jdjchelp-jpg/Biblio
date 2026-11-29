use std::path::PathBuf;

use crate::icon::{ICON_THEME_COUNT, IconTheme, Tab};
use crate::manga::Manga;
use crate::media::Player;
use crate::reader::Book;
use crate::themes::{THEME_COUNT, Theme};
use crate::youtube::Youtube;

#[derive(serde::Serialize, serde::Deserialize)]
struct Settings {
    theme: usize,
    icon_theme: usize,
    font_size: f32,
    last_media: Option<PathBuf>,
    last_book: Option<PathBuf>,
    last_manga: Option<PathBuf>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: 1,
            icon_theme: 0,
            font_size: 18.0,
            last_media: None,
            last_book: None,
            last_manga: None,
        }
    }
}

fn config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("Biblio").join("settings.json"))
}

impl Settings {
    fn load() -> Self {
        config_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    fn save(&self) {
        if let Some(p) = config_path() {
            if let Some(dir) = p.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(s) = serde_json::to_string_pretty(self) {
                let _ = std::fs::write(p, s);
            }
        }
    }
}

pub struct BiblioApp {
    tab: Tab,
    settings: Settings,
    player: Player,
    book: Book,
    manga: Manga,
    youtube: Youtube,
    status: String,
    applied_theme: Option<usize>,
    applied_font: f32,
}

impl BiblioApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = Settings::load();
        Theme::from_index(settings.theme).apply(&cc.egui_ctx);
        let mut app = Self {
            tab: Tab::Library,
            player: Player::default(),
            book: Book::empty(),
            manga: Manga::empty(),
            youtube: Youtube::default(),
            status: "Welcome to Biblio.".to_string(),
            applied_theme: Some(settings.theme),
            applied_font: settings.font_size,
            settings,
        };
        if let Some(p) = app.settings.last_media.clone() {
            if p.exists() {
                app.player.load(&p);
            }
        }
        app
    }

    fn open_media(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "Media",
                &["m4b", "m4a", "mp3", "mp4", "mkv", "mov", "webm", "ogg"],
            )
            .pick_file()
        {
            self.player.load(&path);
            self.status = format!(
                "Loaded {} ({} chapters)",
                path.display(),
                self.player.chapters.len()
            );
            self.settings.last_media = Some(path);
            self.tab = Tab::Player;
        }
    }

    fn open_book(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Books", &["epub", "pdf", "txt", "md"])
            .pick_file()
        {
            match Book::load(&path) {
                Ok(b) => {
                    self.status = format!("Loaded {} ({} chapters)", b.title, b.chapters.len());
                    self.book = b;
                    self.settings.last_book = Some(path);
                    self.tab = Tab::Reader;
                }
                Err(e) => self.status = format!("Failed to open book: {e}"),
            }
        }
    }

    fn open_manga(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Manga", &["cbz", "zip"])
            .pick_file()
        {
            match Manga::load(&path) {
                Ok(m) => {
                    self.status = format!("Loaded {} ({} pages)", m.title, m.pages.len());
                    self.manga = m;
                    self.settings.last_manga = Some(path);
                    self.tab = Tab::Manga;
                }
                Err(e) => self.status = format!("Failed to open manga: {e}"),
            }
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let icon_theme = IconTheme::from_index(self.settings.icon_theme);
        ui.horizontal(|ui| {
            ui.heading("Biblio");
            ui.separator();
            for tab in Tab::ALL {
                let label = format!("{} {}", tab.glyph(icon_theme), tab.label());
                if ui.selectable_label(self.tab == tab, label).clicked() {
                    self.tab = tab;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                egui::widgets::global_theme_preference_buttons(ui);
            });
        });
    }

    fn library_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Library");
        ui.add_space(8.0);
        ui.label("Open your media, books, manga or a YouTube video.");
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui.button("Open audiobook / video").clicked() {
                self.open_media();
            }
            if ui.button("Open book (EPUB / PDF / TXT)").clicked() {
                self.open_book();
            }
            if ui.button("Open manga (CBZ)").clicked() {
                self.open_manga();
            }
        });
        ui.add_space(16.0);
        ui.separator();
        ui.label(format!("Status: {}", self.status));
        if let Some(p) = &self.player.path {
            ui.label(format!(
                "Media: {} ({} chapters)",
                p.display(),
                self.player.chapters.len()
            ));
        }
        if !self.book.chapters.is_empty() {
            ui.label(format!(
                "Book: {} ({} chapters)",
                self.book.title,
                self.book.chapters.len()
            ));
        }
        if !self.manga.pages.is_empty() {
            ui.label(format!(
                "Manga: {} ({} pages)",
                self.manga.title,
                self.manga.pages.len()
            ));
        }
    }

    fn player_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Open media").clicked() {
                self.open_media();
            }
            if let Some(p) = &self.player.path {
                ui.label(p.file_name().and_then(|s| s.to_str()).unwrap_or(""));
            }
        });
        if !self.player.is_loaded() {
            ui.label("No media loaded.");
            return;
        }
        ui.add_space(8.0);
        let dur = self.player.duration.max(1.0);
        let mut pos = self.player.position;
        if ui
            .add(egui::Slider::new(&mut pos, 0.0..=dur).show_value(false))
            .changed()
        {
            self.player.seek(pos);
        }
        ui.label(format!(
            "{} / {}  speed {:.2}x",
            crate::util::fmt_time(self.player.position),
            crate::util::fmt_time(self.player.duration),
            self.player.speed
        ));
        ui.horizontal(|ui| {
            if ui.button("Prev ch").clicked() {
                self.player.prev_chapter();
            }
            let label = if self.player.playing { "Pause" } else { "Play" };
            if ui.button(label).clicked() {
                self.player.toggle();
            }
            if ui.button("Next ch").clicked() {
                self.player.next_chapter();
            }
            ui.add(egui::Slider::new(&mut self.player.speed, 0.5..=3.0).text("speed"));
            let mut sleep = self.player.sleep_timer.is_some();
            if ui.checkbox(&mut sleep, "sleep 30m").changed() {
                self.player.set_sleep_minutes(if sleep { 30 } else { 0 });
            }
        });
        ui.separator();
        ui.heading("Chapters");
        egui::ScrollArea::vertical()
            .max_height(320.0)
            .show(ui, |ui| {
                let current = self.player.current_chapter();
                let labels: Vec<(bool, String)> = self
                    .player
                    .chapters
                    .iter()
                    .enumerate()
                    .map(|(i, ch)| {
                        (
                            current == Some(i),
                            format!(
                                "{:>2}. {}  ({})",
                                i + 1,
                                ch.title,
                                crate::util::fmt_time(ch.duration())
                            ),
                        )
                    })
                    .collect();
                for (i, (sel, label)) in labels.into_iter().enumerate() {
                    if ui.selectable_label(sel, label).clicked() {
                        self.player.seek_chapter(i);
                    }
                }
                if self.player.chapters.is_empty() {
                    ui.label("No chapters found (file may not embed them).");
                }
            });
    }

    fn reader_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Open book").clicked() {
                self.open_book();
            }
            ui.add(egui::Slider::new(&mut self.settings.font_size, 12.0..=32.0).text("font"));
        });
        if self.book.chapters.is_empty() {
            ui.label("No book loaded. Supports EPUB (with TOC), PDF and TXT/Markdown with auto chapters.");
            return;
        }
        ui.separator();
        ui.horizontal(|ui| {
            egui::ScrollArea::horizontal()
                .id_salt("toc")
                .show(ui, |ui| {
                    for (i, ch) in self.book.chapters.iter().enumerate() {
                        if ui
                            .selectable_label(self.book.current == i, &ch.title)
                            .clicked()
                        {
                            self.book.current = i;
                            self.book.scroll = 0.0;
                        }
                    }
                });
        });
        ui.separator();
        let idx = self.book.current.min(self.book.chapters.len() - 1);
        let text = self.book.chapters[idx].text.clone();
        egui::ScrollArea::vertical()
            .id_salt("reader")
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(egui::RichText::new(&text).size(self.settings.font_size))
                        .wrap(),
                );
            });
    }

    fn manga_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Open manga").clicked() {
                self.open_manga();
            }
            ui.checkbox(&mut self.manga.fit_width, "fit width");
            ui.checkbox(&mut self.manga.double_page, "double page");
        });
        if self.manga.pages.is_empty() {
            ui.label("No manga loaded. Supports CBZ/ZIP archives or a folder of images.");
            return;
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("Prev").clicked() {
                self.manga.prev_page();
            }
            ui.label(format!(
                "Page {} / {}",
                self.manga.current + 1,
                self.manga.pages.len()
            ));
            if ui.button("Next").clicked() {
                self.manga.next_page();
            }
        });
        egui::ScrollArea::vertical()
            .id_salt("manga")
            .show(ui, |ui| {
                if let Some(img) = &self.manga.pages[self.manga.current].image {
                    let rgba = img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                    let tex = ui.ctx().load_texture(
                        &self.manga.pages[self.manga.current].name,
                        color_image,
                        egui::TextureOptions::LINEAR,
                    );
                    let max_w = ui.available_width();
                    let mut w = size[0] as f32;
                    let mut h = size[1] as f32;
                    if self.manga.fit_width && w > max_w {
                        h *= max_w / w;
                        w = max_w;
                    }
                    ui.image((tex.id(), egui::vec2(w, h)));
                } else {
                    ui.label("Page image failed to decode.");
                }
            });
    }

    fn youtube_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("YouTube");
        ui.add_space(4.0);
        ui.label("Plays via yt-dlp with no ads and no cookies: yt-dlp resolves the direct stream, ffplay plays it.");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label("URL:");
            ui.add(egui::TextEdit::singleline(&mut self.youtube.url).desired_width(420.0));
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.youtube.audio_only, "audio only");
            ui.checkbox(&mut self.youtube.ad_free, "ad-free (yt-dlp)");
        });
        ui.add_space(8.0);
        if ui.button("Play").clicked() {
            match self.youtube.play() {
                Ok(_) => self.status = "Streaming via yt-dlp.".to_string(),
                Err(e) => self.status = format!("YouTube failed: {e}"),
            }
        }
        if ui.button("Resolve URL only").clicked() {
            match self.youtube.resolve() {
                Ok(u) => self.status = format!("Stream: {u}"),
                Err(e) => self.status = format!("Resolve failed: {e}"),
            }
        }
        ui.separator();
        ui.label(format!("Status: {}", self.status));
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui) {
        ui.heading("Appearance");
        ui.add_space(8.0);
        ui.label(format!("Color theme ({} available)", THEME_COUNT));
        let mut theme_idx = self.settings.theme.min(THEME_COUNT - 1);
        egui::ComboBox::from_id_salt("theme")
            .selected_text(Theme::from_index(theme_idx).name())
            .show_ui(ui, |ui| {
                for (i, t) in Theme::ALL.iter().enumerate() {
                    ui.selectable_value(&mut theme_idx, i, t.name());
                }
            });
        if theme_idx != self.settings.theme {
            self.settings.theme = theme_idx;
        }
        ui.add_space(12.0);
        ui.label(format!("Icon theme ({} available)", ICON_THEME_COUNT));
        let mut icon_idx = self.settings.icon_theme.min(ICON_THEME_COUNT - 1);
        egui::ComboBox::from_id_salt("icons")
            .selected_text(IconTheme::from_index(icon_idx).name())
            .show_ui(ui, |ui| {
                for (i, t) in IconTheme::ALL.iter().enumerate() {
                    ui.selectable_value(&mut icon_idx, i, t.name());
                }
            });
        self.settings.icon_theme = icon_idx;
        ui.add_space(12.0);
        ui.add(
            egui::Slider::new(&mut self.settings.font_size, 12.0..=32.0).text("reader font size"),
        );
        ui.add_space(12.0);
        if ui.button("Save settings").clicked() {
            self.settings.save();
            self.status = "Settings saved.".to_string();
        }
        ui.label(format!("Settings file: {:?}", config_path()));
    }
}

impl eframe::App for BiblioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.player.tick();
        let wanted_theme = self.settings.theme;
        let wanted_font = self.settings.font_size;
        if self.applied_theme != Some(wanted_theme) {
            Theme::from_index(wanted_theme).apply(&ctx);
            self.applied_theme = Some(wanted_theme);
        }
        if (self.applied_font - wanted_font).abs() > 0.01 {
            ctx.style_mut_of(egui::Theme::from_dark_mode(true), |s| {
                s.text_styles.insert(
                    egui::TextStyle::Body,
                    egui::FontId::proportional(wanted_font),
                );
            });
            self.applied_font = wanted_font;
        }
        if self.player.playing {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }

        egui::Panel::top("top").show_inside(ui, |ui| self.top_bar(ui));
        egui::Panel::bottom("status").show_inside(ui, |ui| {
            ui.horizontal(|ui| ui.label(format!("{}", self.status)));
        });
        egui::CentralPanel::default().show_inside(ui, |ui| match self.tab {
            Tab::Library => self.library_tab(ui),
            Tab::Player => self.player_tab(ui),
            Tab::Reader => self.reader_tab(ui),
            Tab::Manga => self.manga_tab(ui),
            Tab::Youtube => self.youtube_tab(ui),
            Tab::Settings => self.settings_tab(ui),
        });
    }
}
