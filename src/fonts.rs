// language: Rust, file: src/fonts.rs, target: Windows 11
// Embeds leaf's type: DM Sans for UI, DM Serif Display for headlines.

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, FontId, TextStyle};

pub const SANS: &str = "dm-sans";
pub const SERIF: &str = "dm-serif";

static SANS_BYTES: &[u8] = include_bytes!("../assets/fonts/DMSans.ttf");
static SERIF_BYTES: &[u8] = include_bytes!("../assets/fonts/DMSerifDisplay-Regular.ttf");

/// The custom serif family leaf uses for headings and the welcome line.
pub fn serif() -> FontFamily {
    FontFamily::Name(SERIF.into())
}

pub fn install(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();

    defs.font_data.insert(
        SANS.to_owned(),
        Arc::new(FontData::from_static(SANS_BYTES)),
    );
    defs.font_data.insert(
        SERIF.to_owned(),
        Arc::new(FontData::from_static(SERIF_BYTES)),
    );

    if let Some(prop) = defs.families.get_mut(&FontFamily::Proportional) {
        prop.insert(0, SANS.to_owned());
    }
    if let Some(mono) = defs.families.get_mut(&FontFamily::Monospace) {
        mono.push(SANS.to_owned());
    }
    defs.families.insert(
        serif(),
        vec![SERIF.to_owned(), SANS.to_owned()],
    );

    ctx.set_fonts(defs);

    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(30.0, serif()),
            ),
            (TextStyle::Body, FontId::new(13.5, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(13.5, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(11.5, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
        ]
        .into();
    });
}
