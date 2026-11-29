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

/// Accent roles used across the UI so every widget shares one palette.
pub struct Palette {
    pub bg: [u8; 3],
    pub panel: [u8; 3],
    pub text: [u8; 3],
    pub accent: [u8; 3],
    pub muted: [u8; 3],
    pub success: [u8; 3],
    pub warning: [u8; 3],
    pub danger: [u8; 3],
}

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

    pub fn palette(self) -> Palette {
        match self {
            Theme::Light => Palette {
                bg: [247, 248, 250],
                panel: [255, 255, 255],
                text: [30, 34, 42],
                accent: [56, 114, 224],
                muted: [120, 128, 140],
                success: [46, 160, 90],
                warning: [214, 140, 30],
                danger: [210, 70, 70],
            },
            Theme::Dark => Palette {
                bg: [22, 24, 30],
                panel: [32, 35, 44],
                text: [232, 234, 240],
                accent: [98, 162, 255],
                muted: [140, 148, 162],
                success: [88, 196, 132],
                warning: [230, 176, 72],
                danger: [240, 110, 110],
            },
            Theme::Sepia => Palette {
                bg: [243, 234, 214],
                panel: [250, 244, 228],
                text: [70, 52, 30],
                accent: [160, 100, 40],
                muted: [150, 124, 88],
                success: [96, 138, 70],
                warning: [176, 120, 40],
                danger: [176, 72, 56],
            },
            Theme::SolarizedLight => Palette {
                bg: [253, 246, 227],
                panel: [238, 232, 213],
                text: [88, 110, 117],
                accent: [38, 139, 210],
                muted: [147, 161, 161],
                success: [133, 153, 0],
                warning: [181, 137, 0],
                danger: [220, 50, 47],
            },
            Theme::SolarizedDark => Palette {
                bg: [0, 36, 46],
                panel: [7, 54, 66],
                text: [147, 161, 161],
                accent: [38, 139, 210],
                muted: [88, 110, 117],
                success: [133, 153, 0],
                warning: [181, 137, 0],
                danger: [220, 50, 47],
            },
            Theme::Nord => Palette {
                bg: [40, 46, 58],
                panel: [59, 66, 82],
                text: [216, 222, 233],
                accent: [136, 192, 208],
                muted: [120, 130, 150],
                success: [163, 190, 140],
                warning: [235, 203, 139],
                danger: [191, 97, 106],
            },
            Theme::Dracula => Palette {
                bg: [34, 36, 46],
                panel: [48, 50, 64],
                text: [248, 248, 242],
                accent: [189, 147, 249],
                muted: [130, 132, 150],
                success: [80, 250, 123],
                warning: [241, 250, 140],
                danger: [255, 85, 85],
            },
            Theme::Gruvbox => Palette {
                bg: [40, 40, 40],
                panel: [60, 56, 54],
                text: [235, 219, 178],
                accent: [215, 153, 33],
                muted: [146, 131, 116],
                success: [184, 187, 38],
                warning: [250, 189, 47],
                danger: [251, 73, 52],
            },
            Theme::RosePine => Palette {
                bg: [25, 23, 36],
                panel: [38, 35, 58],
                text: [224, 222, 244],
                accent: [235, 188, 186],
                muted: [110, 106, 134],
                success: [49, 116, 143],
                warning: [246, 193, 119],
                danger: [235, 111, 146],
            },
            Theme::HighContrast => Palette {
                bg: [0, 0, 0],
                panel: [16, 16, 16],
                text: [255, 255, 255],
                accent: [255, 220, 0],
                muted: [190, 190, 190],
                success: [80, 255, 120],
                warning: [255, 210, 0],
                danger: [255, 90, 90],
            },
        }
    }

    pub fn apply(self, ctx: &egui::Context) {
        let p = self.palette();
        let c = |a: [u8; 3]| egui::Color32::from_rgb(a[0], a[1], a[2]);
        let mut visuals = if self.dark() {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.override_text_color = Some(c(p.text));
        visuals.panel_fill = c(p.bg);
        visuals.window_fill = c(p.panel);
        visuals.extreme_bg_color = c(p.panel);
        visuals.faint_bg_color = c(p.panel);
        visuals.selection.bg_fill = c(p.accent).linear_multiply(0.5);
        visuals.selection.stroke = egui::Stroke::new(1.0, c(p.accent));
        visuals.hyperlink_color = c(p.accent);
        visuals.widgets.noninteractive.bg_fill = c(p.panel);
        visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, c(p.muted).linear_multiply(0.4));
        visuals.widgets.inactive.bg_fill = c(p.panel);
        visuals.widgets.inactive.weak_bg_fill = c(p.panel);
        visuals.widgets.hovered.bg_fill = c(p.accent).linear_multiply(0.7);
        visuals.widgets.hovered.weak_bg_fill = c(p.accent).linear_multiply(0.35);
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, c(p.accent));
        visuals.widgets.active.bg_fill = c(p.accent);
        visuals.widgets.active.weak_bg_fill = c(p.accent);
        visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, c(p.accent));
        visuals.window_corner_radius = egui::CornerRadius::same(10);
        visuals.menu_corner_radius = egui::CornerRadius::same(8);
        ctx.set_visuals(visuals);
        ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(10.0, 8.0);
            style.spacing.button_padding = egui::vec2(12.0, 7.0);
            style.spacing.interact_size.y = 30.0;
        });
    }
}
