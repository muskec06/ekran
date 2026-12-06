//! Ekran egui renderer: draws a resolved A2UI component tree
//! ([`ekran_core::Node`]) with egui, in a window or headless to a PNG.
//!
//! Headless rendering tessellates egui's output and rasterizes it on the
//! CPU ([`raster`]), so it needs no GPU or display and gives the same pixels
//! on every OS.

mod draw;
pub mod headless;
mod icons;
pub mod raster;

pub use draw::{draw, Activation, DrawOutput};
pub use headless::{render, render_messages, HeadlessOptions};

/// Light or dark appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    /// Light background, dark text.
    #[default]
    Light,
    /// Dark background, light text.
    Dark,
}

impl Theme {
    /// The egui visuals for this theme.
    pub fn visuals(self) -> egui::Visuals {
        match self {
            Theme::Light => egui::Visuals::light(),
            Theme::Dark => egui::Visuals::dark(),
        }
    }
}
