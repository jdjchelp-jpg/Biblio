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

    pub fn stroke(self) -> f32 {
        match self {
            IconTheme::Neon => 2.6,
            IconTheme::Pixel => 2.8,
            _ => 2.0,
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

    pub fn icon(self) -> Icon {
        match self {
            Tab::Library => Icon::Home,
            Tab::Player => Icon::Headphones,
            Tab::Reader => Icon::BookOpen,
            Tab::Manga => Icon::Image,
            Tab::Youtube => Icon::Play,
            Tab::Settings => Icon::Settings,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Home,
    Headphones,
    BookOpen,
    Image,
    Play,
    Settings,
    Search,
    Plus,
    Sun,
    Moon,
    Clock,
    Prev,
    Next,
    Pause,
    ChevronRight,
}

/// Draw a lucide-style icon centred in `rect` using painter primitives.
/// Coordinates below are in a 0..1 box that is mapped onto `rect`.
pub fn paint(painter: &egui::Painter, rect: egui::Rect, icon: Icon, color: egui::Color32, w: f32) {
    let ob = rect.height() * 0.04;
    let r = rect.shrink(ob);
    let map = |x: f32, y: f32| egui::pos2(r.left() + x * r.width(), r.top() + y * r.height());
    let line = |a: (f32, f32), b: (f32, f32), wt: f32| {
        painter.line_segment([map(a.0, a.1), map(b.0, b.1)], egui::Stroke::new(wt, color));
    };
    let poly = |pts: &[(f32, f32)], wt: f32| {
        for pair in pts.windows(2) {
            line(pair[0], pair[1], wt);
        }
    };
    let circ = |cx: f32, cy: f32, rad: f32, wt: f32| {
        painter.circle_stroke(map(cx, cy), rad * r.width(), egui::Stroke::new(wt, color));
    };

    match icon {
        Icon::Home => {
            poly(&[(0.16, 0.46), (0.5, 0.14), (0.84, 0.46)], w);
            poly(&[(0.2, 0.44), (0.2, 0.86), (0.8, 0.86), (0.8, 0.44)], w);
            poly(&[(0.42, 0.86), (0.42, 0.62), (0.58, 0.62), (0.58, 0.86)], w);
        }
        Icon::Headphones => {
            let pts: Vec<(f32, f32)> = (0..=16)
                .map(|i| {
                    let a = std::f32::consts::PI * (1.0 - i as f32 / 16.0);
                    (0.5 + 0.32 * a.cos(), 0.52 + 0.32 * a.sin())
                })
                .collect();
            poly(&pts, w);
            painter.rect_stroke(
                egui::Rect::from_min_max(map(0.14, 0.52), map(0.3, 0.8)),
                egui::CornerRadius::same(3),
                egui::Stroke::new(w, color),
                egui::StrokeKind::Middle,
            );
            painter.rect_stroke(
                egui::Rect::from_min_max(map(0.7, 0.52), map(0.86, 0.8)),
                egui::CornerRadius::same(3),
                egui::Stroke::new(w, color),
                egui::StrokeKind::Middle,
            );
        }
        Icon::BookOpen => {
            line((0.5, 0.24), (0.5, 0.82), w);
            poly(&[(0.15, 0.3), (0.5, 0.24), (0.5, 0.82), (0.15, 0.76), (0.15, 0.3)], w);
            poly(&[(0.85, 0.3), (0.5, 0.24), (0.5, 0.82), (0.85, 0.76), (0.85, 0.3)], w);
        }
        Icon::Image => {
            painter.rect_stroke(
                egui::Rect::from_min_max(map(0.16, 0.2), map(0.84, 0.8)),
                egui::CornerRadius::same(3),
                egui::Stroke::new(w, color),
                egui::StrokeKind::Middle,
            );
            circ(0.36, 0.4, 0.06, w);
            poly(&[(0.2, 0.74), (0.44, 0.5), (0.6, 0.66), (0.7, 0.56), (0.8, 0.66)], w);
        }
        Icon::Play => {
            poly(&[(0.34, 0.2), (0.8, 0.5), (0.34, 0.8), (0.34, 0.2)], w);
        }
        Icon::Settings => {
            circ(0.5, 0.5, 0.16, w);
            circ(0.5, 0.5, 0.34, w);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::PI / 4.0;
                line(
                    (0.5 + 0.34 * a.cos(), 0.5 + 0.34 * a.sin()),
                    (0.5 + 0.44 * a.cos(), 0.5 + 0.44 * a.sin()),
                    w,
                );
            }
        }
        Icon::Search => {
            circ(0.42, 0.42, 0.24, w);
            line((0.6, 0.6), (0.82, 0.82), w);
        }
        Icon::Plus => {
            line((0.5, 0.2), (0.5, 0.8), w);
            line((0.2, 0.5), (0.8, 0.5), w);
        }
        Icon::Sun => {
            circ(0.5, 0.5, 0.18, w);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::PI / 4.0;
                line(
                    (0.5 + 0.28 * a.cos(), 0.5 + 0.28 * a.sin()),
                    (0.5 + 0.4 * a.cos(), 0.5 + 0.4 * a.sin()),
                    w,
                );
            }
        }
        Icon::Moon => {
            let pts: Vec<(f32, f32)> = (0..=16)
                .map(|i| {
                    let a = std::f32::consts::PI * (0.35 + 1.3 * i as f32 / 16.0);
                    (0.55 + 0.33 * a.cos(), 0.5 + 0.33 * a.sin())
                })
                .collect();
            poly(&pts, w);
        }
        Icon::Prev => {
            line((0.62, 0.3), (0.62, 0.7), w);
            poly(&[(0.42, 0.3), (0.42, 0.7), (0.18, 0.5)], w);
        }
        Icon::Next => {
            line((0.38, 0.3), (0.38, 0.7), w);
            poly(&[(0.58, 0.3), (0.58, 0.7), (0.82, 0.5)], w);
        }
        Icon::Pause => {
            line((0.36, 0.3), (0.36, 0.7), w);
            line((0.64, 0.3), (0.64, 0.7), w);
        }
        Icon::Clock => {
            circ(0.5, 0.5, 0.34, w);
            line((0.5, 0.5), (0.5, 0.28), w);
            line((0.5, 0.5), (0.66, 0.56), w);
        }
        Icon::ChevronRight => {
            poly(&[(0.4, 0.28), (0.62, 0.5), (0.4, 0.72)], w);
        }
    }
}

/// Allocate a square icon box and paint the icon inside it; returns the rect used.
pub fn show(ui: &mut egui::Ui, icon: Icon, size: f32, color: egui::Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    paint(ui.painter(), rect, icon, color, (size * 0.09).clamp(1.4, 2.4));
    resp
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
                set(&mut rgba, x, y, [65, 108, 85, 255]);
            }
        }
    }
    for y in 18..46 {
        for x in 18..31 {
            set(&mut rgba, x, y, [248, 249, 246, 255]);
        }
        for x in 33..46 {
            set(&mut rgba, x, y, [238, 241, 234, 255]);
        }
        set(&mut rgba, 31, y, [43, 74, 58, 255]);
        set(&mut rgba, 32, y, [43, 74, 58, 255]);
    }
    egui::IconData {
        rgba,
        width: N as u32,
        height: N as u32,
    }
}
