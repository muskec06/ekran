//! Fonts: egui's defaults plus one bold face (Liberation Sans Bold, SIL OFL
//! 1.1, see fonts/LiberationSans-LICENSE.txt) for headings, bold text and
//! table headers; egui's default fonts have no bold weight (D-025).

use egui::{FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

const BOLD: &str = "ekran-bold";

/// The bold font family.
pub fn bold() -> FontFamily {
    FontFamily::Name(BOLD.into())
}

/// Installs the fonts in `ctx` (takes effect from the next frame).
pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        BOLD.into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../fonts/LiberationSans-Bold.ttf"
        ))),
    );
    // Glyphs Liberation lacks (emoji, symbols) fall back to the defaults.
    let mut family = vec![BOLD.to_owned()];
    family.extend(
        fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default(),
    );
    fonts.families.insert(bold(), family);
    ctx.set_fonts(fonts);
}
