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
    line_spacing: f32,
    reduce_motion: bool,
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
            line_spacing: 1.35,
            reduce_motion: false,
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

/// A short-lived status message shown at the bottom of the window.
struct Toast {
    text: String,
    until: Option<f64>,
}

impl Toast {
    fn show(&mut self, text: impl Into<String>, ctx: &egui::Context) {
        self.text = text.into();
        self.until = Some(ctx.input(|i| i.time) + 4.0);
    }

    fn active(&self, ctx: &egui::Context) -> bool {
        match self.until {
            Some(t) => ctx.input(|i| i.time) < t,
            None => false,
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
    toast: Toast,
    applied_theme: Option<usize>,
    applied_font: f32,
    seek_drag: Option<f64>,
    manga_zoom: f32,
    show_shortcuts: bool,
    updater: std::sync::Arc<std::sync::Mutex<crate::update::UpdateState>>,
    startup_checked: bool,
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
            toast: Toast {
                text: String::new(),
                until: None,
            },
            applied_theme: Some(settings.theme),
            applied_font: settings.font_size,
            seek_drag: None,
            manga_zoom: 1.0,
            show_shortcuts: false,
            updater: crate::update::UpdateState::new(),
            startup_checked: false,
            settings,
        };
        if let Some(p) = app.settings.last_media.clone() {
            if p.exists() {
                app.player.load(&p);
            }
        }
        app
    }

    fn notify(&mut self, ctx: &egui::Context, msg: impl Into<String>) {
        let msg = msg.into();
        self.status = msg.clone();
        self.toast.show(msg, ctx);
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
            self.settings.save();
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
                    self.settings.save();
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
                    self.manga_zoom = 1.0;
                    self.settings.last_manga = Some(path);
                    self.settings.save();
                    self.tab = Tab::Manga;
                }
                Err(e) => self.status = format!("Failed to open manga: {e}"),
            }
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        let icon_theme = IconTheme::from_index(self.settings.icon_theme);
        egui::Panel::left("sidebar")
            .resizable(false)
            .exact_size(212.0)
            .show(ui, |ui| {
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new("Biblio").size(22.0).strong());
                });
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                            .size(11.0)
                            .weak(),
                    );
                });
                ui.add_space(14.0);

                for tab in Tab::ALL {
                    let selected = self.tab == tab;
                    let label = format!("  {}   {}", tab.glyph(icon_theme), tab.label());
                    let text = egui::RichText::new(label).size(15.0);
                    let resp = ui.add_sized(
                        [ui.available_width(), 34.0],
                        egui::Button::selectable(selected, text),
                    );
                    let resp = resp.on_hover_text(format!(
                        "{}  ({})",
                        tab.hint(),
                        format!("{:?}", tab.shortcut())
                    ));
                    if resp.clicked() {
                        self.tab = tab;
                    }
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(10.0);
                    if ui.small_button("Keyboard shortcuts").clicked() {
                        self.show_shortcuts = !self.show_shortcuts;
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(&self.status).size(11.0).weak());
                    });
                    ui.add_space(4.0);
                });
            });
    }

    fn dashboard_card(
        ui: &mut egui::Ui,
        title: &str,
        body: &str,
        action: &str,
    ) -> bool {
        let mut clicked = false;
        egui::Frame::group(ui.style())
            .inner_margin(egui::Margin::same(14))
            .corner_radius(egui::CornerRadius::same(10))
            .show(ui, |ui| {
                ui.set_min_width(230.0);
                ui.label(egui::RichText::new(title).size(17.0).strong());
                ui.add_space(4.0);
                ui.label(egui::RichText::new(body).size(12.5).weak());
                ui.add_space(10.0);
                if ui.button(action).clicked() {
                    clicked = true;
                }
            });
        clicked
    }

    fn library_tab(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.label(egui::RichText::new("Your library").size(26.0).strong());
        ui.label(egui::RichText::new("Open something to begin, or pick up where you left off.").weak());
        ui.add_space(16.0);

        let mut open_media = false;
        let mut open_book = false;
        let mut open_manga = false;
        ui.horizontal_wrapped(|ui| {
            if Self::dashboard_card(
                ui,
                "Audiobooks & video",
                "m4b, m4a, mp3, mp4, mkv and more, with chapter detection.",
                "Open media",
            ) {
                open_media = true;
            }
            if Self::dashboard_card(
                ui,
                "Books",
                "EPUB with table of contents, PDF, and TXT/Markdown.",
                "Open book",
            ) {
                open_book = true;
            }
            if Self::dashboard_card(
                ui,
                "Manga & comics",
                "CBZ/ZIP archives or a folder of images.",
                "Open manga",
            ) {
                open_manga = true;
            }
            if Self::dashboard_card(
                ui,
                "YouTube",
                "Stream a video by URL ad-free via yt-dlp.",
                "Open YouTube",
            ) {
                self.tab = Tab::Youtube;
            }
        });
        if open_media {
            self.open_media();
        }
        if open_book {
            self.open_book();
        }
        if open_manga {
            self.open_manga();
        }

        ui.add_space(18.0);
        ui.separator();
        ui.add_space(8.0);
        ui.label(egui::RichText::new("Continue").size(17.0).strong());
        ui.add_space(6.0);

        let mut go = None;
        if let Some(p) = &self.player.path {
            let name = p.file_name().and_then(|s| s.to_str()).unwrap_or("media");
            if ui
                .selectable_label(
                    false,
                    format!("\u{25B6}  {name}  ({} chapters)", self.player.chapters.len()),
                )
                .clicked()
            {
                go = Some(Tab::Player);
            }
        }
        if !self.book.chapters.is_empty() {
            if ui
                .selectable_label(
                    false,
                    format!("\u{1F4D6}  {}  ({} chapters)", self.book.title, self.book.chapters.len()),
                )
                .clicked()
            {
                go = Some(Tab::Reader);
            }
        }
        if !self.manga.pages.is_empty() {
            if ui
                .selectable_label(
                    false,
                    format!("\u{1F5BC}  {}  ({} pages)", self.manga.title, self.manga.pages.len()),
                )
                .clicked()
            {
                go = Some(Tab::Manga);
            }
        }
        if self.player.path.is_none() && self.book.chapters.is_empty() && self.manga.pages.is_empty()
        {
            ui.label(egui::RichText::new("Nothing opened yet.").weak());
        }
        if let Some(t) = go {
            self.tab = t;
        }
    }

    fn player_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Open media").clicked() {
                self.open_media();
            }
            if let Some(p) = &self.player.path {
                ui.label(
                    egui::RichText::new(p.file_name().and_then(|s| s.to_str()).unwrap_or(""))
                        .strong(),
                );
            }
        });
        ui.add_space(6.0);
        if !self.player.is_loaded() {
            ui.label(egui::RichText::new("No media loaded.").weak());
            return;
        }

        let dur = self.player.duration.max(1.0);
        let mut pos = self.seek_drag.unwrap_or(self.player.position);
        ui.add_space(4.0);
        if ui
            .add(
                egui::Slider::new(&mut pos, 0.0..=dur)
                    .show_value(false)
                    .trailing_fill(true),
            )
            .changed()
        {
            self.seek_drag = Some(pos);
        }
        if let Some(p) = self.seek_drag {
            if ui.input(|i| i.pointer.any_released()) {
                self.player.seek(p);
                self.seek_drag = None;
            }
        }
        ui.label(
            egui::RichText::new(format!(
                "{} / {}   {:.2}x",
                crate::util::fmt_time(self.player.position),
                crate::util::fmt_time(self.player.duration),
                self.player.speed
            ))
            .size(12.0)
            .weak(),
        );

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("\u{23EE} Prev").clicked() {
                self.player.prev_chapter();
            }
            let label = if self.player.playing { "\u{23F8} Pause" } else { "\u{25B6} Play" };
            if ui.add_sized([96.0, 32.0], egui::Button::new(label)).clicked() {
                self.player.toggle();
            }
            if ui.button("Next \u{23ED}").clicked() {
                self.player.next_chapter();
            }
            ui.separator();
            ui.add(egui::Slider::new(&mut self.player.speed, 0.5..=3.0).text("speed"));
            ui.add(
                egui::Slider::new(&mut self.player.volume, 0.0..=1.0)
                    .text("volume")
                    .show_value(false),
            );
            let mut sleep = self.player.sleep_timer.is_some();
            if ui.checkbox(&mut sleep, "sleep 30m").changed() {
                self.player.set_sleep_minutes(if sleep { 30 } else { 0 });
            }
        });

        ui.add_space(10.0);
        ui.separator();
        ui.label(egui::RichText::new("Chapters").size(17.0).strong());
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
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
                                "{:>2}. {}   ({})",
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
                    ui.label(
                        egui::RichText::new("No chapters found (file may not embed them).").weak(),
                    );
                }
            });
    }

    fn reader_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Open book").clicked() {
                self.open_book();
            }
            ui.add(egui::Slider::new(&mut self.settings.font_size, 12.0..=32.0).text("font"));
            ui.add(
                egui::Slider::new(&mut self.settings.line_spacing, 1.0..=2.2)
                    .text("line spacing"),
            );
            if ui.button("Save").clicked() {
                self.settings.save();
            }
        });
        if self.book.chapters.is_empty() {
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(
                    "No book loaded. Supports EPUB (with TOC), PDF and TXT/Markdown with auto chapters.",
                )
                .weak(),
            );
            return;
        }
        ui.separator();

        let mut jump: Option<usize> = None;
        ui.horizontal(|ui| {
            if ui.button("\u{25C0} Previous").clicked() && self.book.current > 0 {
                jump = Some(self.book.current - 1);
            }
            let cur = self.book.current.min(self.book.chapters.len() - 1);
            egui::ComboBox::from_id_salt("toc")
                .selected_text(&self.book.chapters[cur].title)
                .width(360.0)
                .show_ui(ui, |ui| {
                    for (i, ch) in self.book.chapters.iter().enumerate() {
                        if ui.selectable_label(self.book.current == i, &ch.title).clicked() {
                            jump = Some(i);
                        }
                    }
                });
            if ui.button("Next \u{25B6}").clicked() && self.book.current + 1 < self.book.chapters.len()
            {
                jump = Some(self.book.current + 1);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{} / {}",
                        self.book.current.min(self.book.chapters.len() - 1) + 1,
                        self.book.chapters.len()
                    ))
                    .weak(),
                );
            });
        });
        if let Some(i) = jump {
            self.book.current = i;
            self.book.scroll = 0.0;
        }

        ui.separator();
        let idx = self.book.current.min(self.book.chapters.len() - 1);
        let text = self.book.chapters[idx].text.clone();
        let style = egui::RichText::new(&text)
            .size(self.settings.font_size)
            .line_height(Some(self.settings.font_size * self.settings.line_spacing));
        egui::ScrollArea::vertical()
            .id_salt("reader")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add(egui::Label::new(style).wrap());
            });
    }

    fn manga_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Open manga").clicked() {
                self.open_manga();
            }
            ui.checkbox(&mut self.manga.fit_width, "fit width");
            ui.checkbox(&mut self.manga.double_page, "double page");
            ui.add(
                egui::Slider::new(&mut self.manga_zoom, 0.5..=3.0)
                    .text("zoom")
                    .logarithmic(true),
            );
            if ui.button("Reset zoom").clicked() {
                self.manga_zoom = 1.0;
            }
        });
        if self.manga.pages.is_empty() {
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("No manga loaded. Supports CBZ/ZIP archives or a folder of images.")
                    .weak(),
            );
            return;
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("\u{25C0} Prev").clicked() {
                self.manga.prev_page();
            }
            ui.label(format!(
                "Page {} / {}",
                self.manga.current + 1,
                self.manga.pages.len()
            ));
            if ui.button("Next \u{25B6}").clicked() {
                self.manga.next_page();
            }
            ui.separator();
            ui.label(
                egui::RichText::new("Keys: \u{2190}/\u{2192} or Space to page")
                    .size(11.0)
                    .weak(),
            );
        });
        egui::ScrollArea::both()
            .id_salt("manga")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if let Some(img) = &self.manga.pages[self.manga.current].image {
                    let rgba = img.to_rgba8();
                    let size = [rgba.width() as usize, rgba.height() as usize];
                    let color_image =
                        egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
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
                    w *= self.manga_zoom;
                    h *= self.manga_zoom;
                    ui.image((tex.id(), egui::vec2(w, h)));
                } else {
                    ui.label("Page image failed to decode.");
                }
            });
    }

    fn youtube_tab(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.label(egui::RichText::new("YouTube").size(26.0).strong());
        ui.label(
            egui::RichText::new(
                "Plays via yt-dlp with no ads and no cookies: yt-dlp resolves the direct stream, ffplay plays it.",
            )
            .weak(),
        );
        ui.add_space(14.0);

        ui.label(egui::RichText::new("Video URL").strong());
        let edit = ui.add(
            egui::TextEdit::singleline(&mut self.youtube.url)
                .desired_width(f32::INFINITY)
                .hint_text("https://www.youtube.com/watch?v=..."),
        );
        let valid = self.youtube.url.contains("youtu");
        if !self.youtube.url.is_empty() && !valid {
            ui.label(
                egui::RichText::new("That does not look like a YouTube link.")
                    .color(ui.visuals().warn_fg_color)
                    .size(12.0),
            );
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.youtube.audio_only, "audio only");
            ui.checkbox(&mut self.youtube.ad_free, "ad-free (yt-dlp)");
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let play = ui.add_enabled(valid, egui::Button::new("\u{25B6} Play"));
            if play.clicked() {
                match self.youtube.play() {
                    Ok(_) => self.status = "Streaming via yt-dlp.".to_string(),
                    Err(e) => self.status = format!("YouTube failed: {e}"),
                }
            }
            if ui.add_enabled(valid, egui::Button::new("Resolve URL only")).clicked() {
                match self.youtube.resolve() {
                    Ok(u) => self.status = format!("Stream: {u}"),
                    Err(e) => self.status = format!("Resolve failed: {e}"),
                }
            }
        });
        if valid && edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            match self.youtube.play() {
                Ok(_) => self.status = "Streaming via yt-dlp.".to_string(),
                Err(e) => self.status = format!("YouTube failed: {e}"),
            }
        }
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.label(egui::RichText::new("Settings").size(26.0).strong());
        ui.add_space(10.0);

        ui.label(egui::RichText::new("Appearance").size(17.0).strong());
        ui.add_space(6.0);
        ui.label(format!("Color theme ({} available)", THEME_COUNT));
        let mut theme_idx = self.settings.theme.min(THEME_COUNT - 1);
        egui::ComboBox::from_id_salt("theme")
            .selected_text(Theme::from_index(theme_idx).name())
            .width(240.0)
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
            .width(240.0)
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
        ui.add(
            egui::Slider::new(&mut self.settings.line_spacing, 1.0..=2.2)
                .text("reader line spacing"),
        );
        ui.checkbox(&mut self.settings.reduce_motion, "reduce motion");

        ui.add_space(16.0);
        if ui.button("Save settings").clicked() {
            self.settings.save();
            self.status = "Settings saved.".to_string();
        }
        ui.add_space(8.0);
        ui.label(egui::RichText::new(format!("Settings file: {:?}", config_path())).weak());
        ui.label(
            egui::RichText::new(format!("Biblio version {}", env!("CARGO_PKG_VERSION"))).weak(),
        );

        ui.add_space(16.0);
        ui.separator();
        ui.add_space(8.0);
        self.updates_section(ui);
    }

    fn updates_section(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui.label(egui::RichText::new("Updates").size(17.0).strong());
        ui.add_space(6.0);
        let status = crate::update::UpdateState::snapshot(&self.updater);
        ui.horizontal(|ui| {
            let busy = matches!(
                status,
                crate::update::UpdateStatus::Checking | crate::update::UpdateStatus::Downloading { .. }
            );
            if ui.add_enabled(!busy, egui::Button::new("Check for updates")).clicked() {
                crate::update::spawn_check(self.updater.clone(), ctx.clone());
            }
            match &status {
                crate::update::UpdateStatus::Idle => {
                    ui.label(egui::RichText::new("not checked yet").weak());
                }
                crate::update::UpdateStatus::Checking => {
                    ui.spinner();
                    ui.label("checking GitHub...");
                }
                crate::update::UpdateStatus::UpToDate => {
                    ui.label(egui::RichText::new("up to date").weak());
                }
                crate::update::UpdateStatus::Available { version, .. } => {
                    ui.label(format!("update available: {version}"));
                }
                crate::update::UpdateStatus::Downloading { version } => {
                    ui.spinner();
                    ui.label(format!("downloading {version}..."));
                }
                crate::update::UpdateStatus::ReadyToInstall(_) => {
                    ui.label("installer ready");
                }
                crate::update::UpdateStatus::Failed(e) => {
                    ui.label(egui::RichText::new(format!("failed: {e}")).color(
                        ui.visuals().error_fg_color,
                    ));
                }
            }
        });
        if let crate::update::UpdateStatus::Available { version, url } = status {
            if ui
                .button(format!("Download {version}"))
                .clicked()
            {
                crate::update::spawn_download(self.updater.clone(), ctx.clone(), url, version);
            }
        }
        if let crate::update::UpdateStatus::ReadyToInstall(path) = crate::update::UpdateState::snapshot(&self.updater) {
            if ui.button("Install now and restart").clicked() {
                if crate::update::run_installer(&path).is_ok() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.memory(|m| m.focused().is_some()) {
            return;
        }
        let pressed = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Num1),
                i.key_pressed(egui::Key::Num2),
                i.key_pressed(egui::Key::Num3),
                i.key_pressed(egui::Key::Num4),
                i.key_pressed(egui::Key::Num5),
                i.key_pressed(egui::Key::Num6),
                i.key_pressed(egui::Key::Space),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::ArrowLeft),
            )
        });
        let (n1, n2, n3, n4, n5, n6, space, right, left) = pressed;
        if n1 {
            self.tab = Tab::Library;
        }
        if n2 {
            self.tab = Tab::Player;
        }
        if n3 {
            self.tab = Tab::Reader;
        }
        if n4 {
            self.tab = Tab::Manga;
        }
        if n5 {
            self.tab = Tab::Youtube;
        }
        if n6 {
            self.tab = Tab::Settings;
        }
        match self.tab {
            Tab::Player if space => self.player.toggle(),
            Tab::Manga if space || right => self.manga.next_page(),
            Tab::Manga if left => self.manga.prev_page(),
            Tab::Reader if right && self.book.current + 1 < self.book.chapters.len() => {
                self.book.current += 1;
                self.book.scroll = 0.0;
            }
            Tab::Reader if left && self.book.current > 0 => {
                self.book.current -= 1;
                self.book.scroll = 0.0;
            }
            _ => {}
        }
    }

    fn shortcuts_window(&mut self, ctx: &egui::Context) {
        if !self.show_shortcuts {
            return;
        }
        let mut open = self.show_shortcuts;
        egui::Window::new("Keyboard shortcuts")
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                let rows = [
                    ("1 - 6", "Switch between tabs"),
                    ("Space", "Play/pause (player) or next page (manga)"),
                    ("Left / Right", "Previous/next chapter or page"),
                    ("Enter", "Play YouTube URL in the URL box"),
                ];
                egui::Grid::new("shortcuts-grid")
                    .num_columns(2)
                    .spacing([18.0, 8.0])
                    .show(ui, |ui| {
                        for (k, d) in rows {
                            ui.label(egui::RichText::new(k).strong());
                            ui.label(d);
                            ui.end_row();
                        }
                    });
            });
        self.show_shortcuts = open;
    }
}

impl eframe::App for BiblioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.applied_theme != Some(self.settings.theme) {
            Theme::from_index(self.settings.theme).apply(&ctx);
            self.applied_theme = Some(self.settings.theme);
        }
        if (self.applied_font - self.settings.font_size).abs() > f32::EPSILON {
            self.applied_font = self.settings.font_size;
        }

        if !self.startup_checked {
            self.startup_checked = true;
            crate::update::spawn_check(self.updater.clone(), ctx.clone());
        }

        self.handle_shortcuts(&ctx);
        self.sidebar(ui);

        egui::Panel::bottom("statusbar").show(ui, |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&self.status).size(12.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("Biblio {}", env!("CARGO_PKG_VERSION")))
                            .size(11.0)
                            .weak(),
                    );
                });
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            match self.tab {
                Tab::Library => self.library_tab(ui),
                Tab::Player => self.player_tab(ui),
                Tab::Reader => self.reader_tab(ui),
                Tab::Manga => self.manga_tab(ui),
                Tab::Youtube => self.youtube_tab(ui),
                Tab::Settings => self.settings_tab(ui),
            }
        });

        self.shortcuts_window(&ctx);

        if self.toast.active(&ctx) {
            ctx.request_repaint();
        }
    }
}