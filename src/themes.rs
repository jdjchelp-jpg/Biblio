use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Light,
    Dark,
    Sepia,
    SolarizedLight,
    SolarizedDark,
    Nord,
    Dracula,
    Gruvbox,
    RosePine,
    HighContrast,
}

pub const THEME_COUNT: usize = 10;

impl Theme {
    pub const ALL: [Theme; THEME_COUNT] = [
        Theme::Light,
        Theme::Dark,
        Theme::Sepia,
        Theme::SolarizedLight,
        Theme::SolarizedDark,
        Theme::Nord,
        Theme::Dracula,
        Theme::Gruvbox,
        Theme::RosePine,
        Theme::HighContrast,
    ];

    pub fn from_index(i: usize) -> Theme {
        Theme::ALL[i % THEME_COUNT]
    }

    pub fn index(self) -> usize {
        Theme::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }

    pub fn name(self) -> &'static str {
        match self {
            Theme::Light => "Light",
            Theme::Dark => "Dark",
            Theme::Sepia => "Sepia",
            Theme::SolarizedLight => "Solarized Light",
            Theme::SolarizedDark => "Solarized Dark",
            Theme::Nord => "Nord",
            Theme::Dracula => "Dracula",
            Theme::Gruvbox => "Gruvbox",
            Theme::RosePine => "Rose Pine",
            Theme::HighContrast => "High Contrast",
        }
    }

    pub fn dark(self) -> bool {
        !matches!(self, Theme::Light | Theme::Sepia | Theme::SolarizedLight)
    }

    pub fn palette(self) -> ([u8; 3], [u8; 3], [u8; 3], [u8; 3]) {
        match self {
            Theme::Light => (
                [250, 250, 247],
                [238, 238, 234],
                [28, 28, 30],
                [40, 110, 200],
            ),
            Theme::Dark => ([24, 24, 28], [32, 32, 38], [230, 230, 235], [90, 160, 255]),
            Theme::Sepia => (
                [244, 236, 214],
                [232, 222, 196],
                [64, 48, 28],
                [150, 100, 40],
            ),
            Theme::SolarizedLight => (
                [253, 246, 227],
                [238, 232, 213],
                [88, 110, 117],
                [38, 139, 210],
            ),
            Theme::SolarizedDark => ([0, 43, 54], [7, 54, 66], [147, 161, 161], [38, 139, 210]),
            Theme::Nord => ([46, 52, 64], [59, 66, 82], [216, 222, 233], [136, 192, 208]),
            Theme::Dracula => ([40, 42, 54], [48, 50, 64], [248, 248, 242], [189, 147, 249]),
            Theme::Gruvbox => ([40, 40, 40], [60, 56, 54], [235, 219, 178], [215, 153, 33]),
            Theme::RosePine => ([25, 23, 36], [38, 35, 58], [224, 222, 244], [235, 188, 186]),
            Theme::HighContrast => ([0, 0, 0], [16, 16, 16], [255, 255, 255], [255, 220, 0]),
        }
    }

    pub fn apply(self, ctx: &egui::Context) {
        let (bg, panel, text, accent) = self.palette();
        let mut visuals = if self.dark() {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        let c = |a: [u8; 3]| egui::Color32::from_rgb(a[0], a[1], a[2]);
        visuals.override_text_color = Some(c(text));
        visuals.panel_fill = c(bg);
        visuals.window_fill = c(panel);
        visuals.extreme_bg_color = c(panel);
        visuals.faint_bg_color = c(panel);
        visuals.selection.bg_fill = c(accent).linear_multiply(0.55);
        visuals.selection.stroke = egui::Stroke::new(1.0, c(accent));
        visuals.widgets.active.bg_fill = c(accent);
        visuals.widgets.hovered.bg_fill = c(accent).linear_multiply(0.7);
        visuals.hyperlink_color = c(accent);
        ctx.set_visuals(visuals);
    }
}
