//! Ekran egui renderer: draws a resolved A2UI component tree
//! ([`ekran_core::Node`]) with egui, in a window or headless to a PNG.
//!
//! Headless rendering tessellates egui's output and rasterizes it on the
//! CPU ([`raster`]), so it needs no GPU or display and gives the same pixels
//! on every OS.

mod dev;
mod draw;
mod fonts;
pub mod headless;
mod icons;
mod inputs;
mod media;
pub mod raster;
mod session;
pub mod terminal;
mod textblocks;
mod tree_chart;
mod window;

pub use draw::{draw, Activation, DrawOutput};
pub use fonts::install as install_fonts;
pub use headless::{render, render_messages, screenshot, Harness, HeadlessOptions, Screenshot};
pub use media::set_asset_policy;
pub use session::{parse_payload, Outcome, Session};
pub use terminal::{display_available, show_terminal, TerminalOptions};
pub use window::{
    mark_process_start, show_window, show_window_live, Live, LiveUpdate, WindowOptions,
};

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
