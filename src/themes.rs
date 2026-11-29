use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Leaf,
    LeafDark,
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

pub const THEME_COUNT: usize = 12;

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
    /// Soft tinted surface for cards, chips and the hero block.
    pub soft: [u8; 3],
    /// Hairline borders between sections.
    pub line: [u8; 3],
}

impl Theme {
    pub const ALL: [Theme; THEME_COUNT] = [
        Theme::Leaf,
        Theme::LeafDark,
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
            Theme::Leaf => "Leaf",
            Theme::LeafDark => "Leaf Dark",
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
        !matches!(
            self,
            Theme::Leaf | Theme::Light | Theme::Sepia | Theme::SolarizedLight
        )
    }

    pub fn palette(self) -> Palette {
        match self {
            // Leaf's reading-room green on warm paper.
            Theme::Leaf => Palette {
                bg: [248, 249, 246],
                panel: [255, 255, 255],
                text: [38, 53, 45],
                accent: [65, 108, 85],
                muted: [138, 149, 141],
                success: [65, 108, 85],
                warning: [185, 153, 127],
                danger: [176, 72, 56],
                soft: [241, 245, 239],
                line: [232, 236, 231],
            },
            Theme::LeafDark => Palette {
                bg: [26, 32, 28],
                panel: [33, 41, 36],
                text: [224, 232, 226],
                accent: [133, 178, 146],
                muted: [135, 150, 139],
                success: [133, 178, 146],
                warning: [201, 176, 138],
                danger: [224, 122, 108],
                soft: [40, 50, 44],
                line: [52, 63, 55],
            },
            Theme::Light => Palette {
                bg: [247, 248, 250],
                panel: [255, 255, 255],
                text: [30, 34, 42],
                accent: [56, 114, 224],
                muted: [120, 128, 140],
                success: [46, 160, 90],
                warning: [214, 140, 30],
                danger: [210, 70, 70],
                soft: [238, 241, 247],
                line: [228, 231, 238],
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
                soft: [40, 44, 54],
                line: [50, 54, 66],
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
                soft: [237, 226, 202],
                line: [224, 211, 184],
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
                soft: [245, 238, 219],
                line: [226, 220, 201],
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
                soft: [10, 62, 74],
                line: [18, 72, 86],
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
                soft: [66, 74, 92],
                line: [76, 85, 104],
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
                soft: [56, 58, 74],
                line: [66, 68, 86],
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
                soft: [68, 64, 60],
                line: [78, 74, 70],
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
                soft: [45, 42, 66],
                line: [55, 52, 78],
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
                soft: [24, 24, 24],
                line: [48, 48, 48],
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
        visuals.extreme_bg_color = c(p.soft);
        visuals.faint_bg_color = c(p.soft);
        visuals.selection.bg_fill = c(p.accent).linear_multiply(0.5);
        visuals.selection.stroke = egui::Stroke::new(1.0, c(p.accent));
        visuals.hyperlink_color = c(p.accent);
        visuals.widgets.noninteractive.bg_fill = c(p.panel);
        visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, c(p.line));
        visuals.widgets.inactive.bg_fill = c(p.panel);
        visuals.widgets.inactive.weak_bg_fill = c(p.panel);
        visuals.widgets.hovered.bg_fill = c(p.soft);
        visuals.widgets.hovered.weak_bg_fill = c(p.soft);
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, c(p.accent));
        visuals.widgets.active.bg_fill = c(p.accent);
        visuals.widgets.active.weak_bg_fill = c(p.accent).linear_multiply(0.85);
        visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, c(p.accent));
        visuals.window_corner_radius = egui::CornerRadius::same(14);
        visuals.menu_corner_radius = egui::CornerRadius::same(10);
        ctx.set_visuals(visuals);
        ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(9.0, 8.0);
            style.spacing.button_padding = egui::vec2(13.0, 8.0);
            style.spacing.interact_size.y = 30.0;
            style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(8);
            style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(8);
            style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(8);
        });
    }
}
