#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum IconTheme {
    Classic,
    Minimal,
    Rounded,
    Outline,
    Neon,
    Mono,
    Pastel,
    Pixel,
    Retro,
}

pub const ICON_THEME_COUNT: usize = 9;

impl IconTheme {
    pub const ALL: [IconTheme; ICON_THEME_COUNT] = [
        IconTheme::Classic,
        IconTheme::Minimal,
        IconTheme::Rounded,
        IconTheme::Outline,
        IconTheme::Neon,
        IconTheme::Mono,
        IconTheme::Pastel,
        IconTheme::Pixel,
        IconTheme::Retro,
    ];

    pub fn from_index(i: usize) -> IconTheme {
        IconTheme::ALL[i % ICON_THEME_COUNT]
    }

    pub fn name(self) -> &'static str {
        match self {
            IconTheme::Classic => "Classic",
            IconTheme::Minimal => "Minimal",
            IconTheme::Rounded => "Rounded",
            IconTheme::Outline => "Outline",
            IconTheme::Neon => "Neon",
            IconTheme::Mono => "Mono",
            IconTheme::Pastel => "Pastel",
            IconTheme::Pixel => "Pixel",
            IconTheme::Retro => "Retro",
        }
    }

    /// Preferred sidebar icon width so the labels line up across themes.
    pub fn sidebar_width(self) -> f32 {
        match self {
            IconTheme::Minimal | IconTheme::Mono => 56.0,
            IconTheme::Pixel => 60.0,
            _ => 68.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Library,
    Player,
    Reader,
    Manga,
    Youtube,
    Settings,
}

impl Tab {
    pub const ALL: [Tab; 6] = [
        Tab::Library,
        Tab::Player,
        Tab::Reader,
        Tab::Manga,
        Tab::Youtube,
        Tab::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Tab::Library => "Library",
            Tab::Player => "Player",
            Tab::Reader => "Reader",
            Tab::Manga => "Manga",
            Tab::Youtube => "YouTube",
            Tab::Settings => "Settings",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Tab::Library => "Open media, books and manga",
            Tab::Player => "Audiobooks and audio",
            Tab::Reader => "Read books chapter by chapter",
            Tab::Manga => "Browse comic archives",
            Tab::Youtube => "Play a video by URL",
            Tab::Settings => "Appearance, fonts and updates",
        }
    }

    /// Single-key shortcut shown in the sidebar tooltip.
    pub fn shortcut(self) -> egui::Key {
        match self {
            Tab::Library => egui::Key::Num1,
            Tab::Player => egui::Key::Num2,
            Tab::Reader => egui::Key::Num3,
            Tab::Manga => egui::Key::Num4,
            Tab::Youtube => egui::Key::Num5,
            Tab::Settings => egui::Key::Num6,
        }
    }

    pub fn glyph(self, theme: IconTheme) -> &'static str {
        let glyphs: [&str; 6] = match theme {
            IconTheme::Classic => [
                "\u{1F4DA}",
                "\u{25B6}",
                "\u{1F4D6}",
                "\u{1F5BC}",
                "\u{1F4FA}",
                "\u{2699}",
            ],
            IconTheme::Minimal => ["L", ">", "R", "M", "Y", "*"],
            IconTheme::Rounded => [
                "\u{25CF}", "\u{25B6}", "\u{25CB}", "\u{25C9}", "\u{25CE}", "\u{2699}",
            ],
            IconTheme::Outline => [
                "\u{25A1}", "\u{25B7}", "\u{25A0}", "\u{25A3}", "\u{25B6}", "\u{25CB}",
            ],
            IconTheme::Neon => [
                "\u{2726}", "\u{25B6}", "\u{2727}", "\u{25C8}", "\u{25B6}", "\u{2739}",
            ],
            IconTheme::Mono => ["=", ">", "#", "[]", "||", "+"],
            IconTheme::Pastel => [
                "\u{2665}", "\u{25B6}", "\u{2661}", "\u{2740}", "\u{266A}", "\u{2699}",
            ],
            IconTheme::Pixel => [
                "\u{25A0}", "\u{25B6}", "\u{25A4}", "\u{25A6}", "\u{25AA}", "\u{25AB}",
            ],
            IconTheme::Retro => [
                "\u{263B}", "\u{25B6}", "\u{263C}", "\u{263D}", "\u{25B6}", "\u{263E}",
            ],
        };
        let idx = match self {
            Tab::Library => 0,
            Tab::Player => 1,
            Tab::Reader => 2,
            Tab::Manga => 3,
            Tab::Youtube => 4,
            Tab::Settings => 5,
        };
        glyphs[idx]
    }
}

pub fn window_icon() -> egui::IconData {
    const N: usize = 64;
    let mut rgba = vec![0u8; N * N * 4];
    let set = |px: &mut [u8], x: usize, y: usize, c: [u8; 4]| {
        let i = (y * N + x) * 4;
        px[i] = c[0];
        px[i + 1] = c[1];
        px[i + 2] = c[2];
        px[i + 3] = c[3];
    };
    for y in 0..N {
        for x in 0..N {
            let dx = x as f32 - 31.5;
            let dy = y as f32 - 31.5;
            if dx * dx + dy * dy <= 26.0 * 26.0 {
                set(&mut rgba, x, y, [40, 110, 200, 255]);
            }
        }
    }
    for y in 16..48 {
        for x in 14..30 {
            set(&mut rgba, x, y, [250, 250, 250, 255]);
        }
        for x in 34..50 {
            set(&mut rgba, x, y, [230, 235, 245, 255]);
        }
        set(&mut rgba, 31, y, [20, 60, 120, 255]);
        set(&mut rgba, 32, y, [20, 60, 120, 255]);
    }
    egui::IconData {
        rgba,
        width: N as u32,
        height: N as u32,
    }
}
