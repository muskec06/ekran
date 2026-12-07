//! Headless rendering: component tree → pixels → PNG, and image diffs for
//! snapshot tests.

use crate::raster::{Canvas, Rasterizer};
use crate::{draw, DrawOutput, Theme};
use egui::{Pos2, RawInput, Rect, Vec2};
use ekran_core::{A2uiRs, AssetPolicy, Node, Runtime, RuntimeError};
use serde_json::Value;
use std::sync::Arc;

/// Options for [`render`].
#[derive(Debug, Clone, PartialEq)]
pub struct HeadlessOptions {
    /// Width in points.
    pub width: f32,
    /// Pixels per point (2.0 for a crisp screenshot).
    pub pixels_per_point: f32,
    /// Appearance.
    pub theme: Theme,
    /// Where Image assets may load from (data URIs only by default).
    pub assets: Arc<AssetPolicy>,
}

impl Default for HeadlessOptions {
    fn default() -> Self {
        Self {
            width: 480.0,
            pixels_per_point: 1.0,
            theme: Theme::Light,
            assets: Arc::default(),
        }
    }
}

/// Margin around the content, in points.
const MARGIN: f32 = 16.0;
/// Height of the layout area; the image is cropped to the content.
const MAX_HEIGHT: f32 = 8192.0;
/// egui settles some layouts (sizes measured last frame) after a few passes.
const PASSES: usize = 3;

/// Renders `tree`; the height follows the content.
pub fn render(tree: &Node, options: &HeadlessOptions) -> (Canvas, DrawOutput) {
    let ctx = egui::Context::default();
    ctx.set_visuals(options.theme.visuals());
    crate::fonts::install(&ctx);
    ctx.set_pixels_per_point(options.pixels_per_point);
    crate::set_asset_policy(&ctx, options.assets.clone());
    let mut raster = Rasterizer::new();
    let mut last = None;
    for pass in 0..PASSES {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(options.width, MAX_HEIGHT),
            )),
            time: Some(0.0),
            ..Default::default()
        };
        let mut drawn = DrawOutput::default();
        let mut height = 0.0;
        let mut output = ctx.run_ui(input, |ui| {
            let inner = egui::Frame::new().inner_margin(MARGIN).show(ui, |ui| {
                ui.set_width(options.width - 2.0 * MARGIN);
                draw(ui, tree)
            });
            height = inner.response.rect.max.y;
            drawn = inner.inner;
        });
        raster.set_textures(&output.textures_delta);
        // Nothing is painted before the last pass, so freed textures can go
        // now; the last pass's frees no longer matter.
        raster.free_textures(&output.textures_delta);
        output.textures_delta.clear();
        if pass + 1 == PASSES {
            let ppp = output.pixels_per_point;
            let primitives = ctx.tessellate(output.shapes, ppp);
            last = Some((primitives, ppp, height, drawn));
        }
    }
    let (primitives, ppp, height, drawn) = last.expect("at least one pass");
    let width_px = (options.width * ppp).round() as usize;
    let height_px = ((height.min(MAX_HEIGHT)) * ppp).ceil().max(1.0) as usize;
    let mut canvas = Canvas::new(width_px, height_px, options.theme.visuals().panel_fill);
    raster.paint(&mut canvas, &primitives, ppp);
    (canvas, drawn)
}

/// Applies `messages` to a fresh runtime and renders surface `surface_id`
/// (the first surface when `None`).
pub fn render_messages(
    messages: &[Value],
    surface_id: Option<&str>,
    options: &HeadlessOptions,
) -> Result<(Canvas, DrawOutput), RuntimeError> {
    let mut runtime = A2uiRs::new()?;
    runtime.apply_all(messages)?;
    let id = match surface_id {
        Some(id) => id.to_owned(),
        None => runtime
            .surface_ids()
            .into_iter()
            .next()
            .ok_or_else(|| RuntimeError {
                code: "NO_SURFACE".into(),
                message: "the messages create no surface".into(),
            })?,
    };
    Ok(render(&runtime.tree(&id)?, options))
}

/// A rendered PNG and what it shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Screenshot {
    /// PNG bytes.
    pub png: Vec<u8>,
    /// Surface rendered.
    pub surface: String,
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// Components drawn as placeholders.
    pub placeholders: Vec<String>,
    /// Assets that did not load: (URL, reason).
    pub asset_errors: Vec<(String, String)>,
}

impl Screenshot {
    /// Summary for the CLI and MCP (`path` is where the PNG went, if saved).
    pub fn summary(&self, path: Option<&str>) -> Value {
        let mut value = serde_json::json!({
            "surface": self.surface,
            "width": self.width,
            "height": self.height,
            "placeholders": self.placeholders,
        });
        if !self.asset_errors.is_empty() {
            value["asset_errors"] = self
                .asset_errors
                .iter()
                .map(|(url, error)| serde_json::json!({"url": url, "error": error}))
                .collect();
        }
        if let Some(path) = path {
            value["screenshot"] = path.into();
        }
        value
    }
}

/// Renders `messages` headless to a PNG: the screenshot function the CLI
/// and the MCP server share.
pub fn screenshot(
    messages: &[Value],
    surface: Option<&str>,
    options: &HeadlessOptions,
) -> Result<Screenshot, RuntimeError> {
    let session = crate::Session::new(messages, surface)?;
    let (canvas, drawn) = render(&session.runtime().tree(session.surface())?, options);
    Ok(Screenshot {
        png: encode_png(&canvas),
        surface: session.surface().to_owned(),
        width: canvas.width,
        height: canvas.height,
        placeholders: drawn.placeholders,
        asset_errors: drawn.asset_errors,
    })
}

/// Encodes a canvas as an 8-bit RGB PNG (the canvas is opaque).
pub fn encode_png(canvas: &Canvas) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, canvas.width as u32, canvas.height as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::High);
        let rgb: Vec<u8> = canvas
            .pixels
            .iter()
            .flat_map(|c| [c.r(), c.g(), c.b()])
            .collect();
        let mut writer = encoder.write_header().expect("png header");
        writer.write_image_data(&rgb).expect("png data");
    }
    bytes
}

/// Decodes a PNG written by [`encode_png`] into `(width, height, rgb)`.
pub fn decode_png(bytes: &[u8]) -> Result<(usize, usize, Vec<u8>), String> {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("png too large")?];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    if info.color_type != png::ColorType::Rgb || info.bit_depth != png::BitDepth::Eight {
        return Err(format!("expected 8-bit RGB, got {:?}", info.color_type));
    }
    buf.truncate(info.buffer_size());
    Ok((info.width as usize, info.height as usize, buf))
}

/// Result of comparing two images.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Diff {
    /// Pixels whose largest channel difference exceeds the threshold.
    pub differing: usize,
    /// Share of differing pixels, 0.0..=1.0 (1.0 when sizes differ).
    pub ratio: f64,
}

/// Compares two RGB images; a pixel differs when any channel differs by
/// more than `channel_threshold`.
pub fn diff(a: (usize, usize, &[u8]), b: (usize, usize, &[u8]), channel_threshold: u8) -> Diff {
    if a.0 != b.0 || a.1 != b.1 {
        return Diff {
            differing: a.0 * a.1,
            ratio: 1.0,
        };
    }
    let differing =
        a.2.as_chunks::<3>()
            .0
            .iter()
            .zip(b.2.as_chunks::<3>().0)
            .filter(|(p, q)| {
                p.iter()
                    .zip(*q)
                    .any(|(x, y)| x.abs_diff(*y) > channel_threshold)
            })
            .count();
    Diff {
        differing,
        ratio: differing as f64 / (a.0 * a.1).max(1) as f64,
    }
}

/// Drives a [`Session`](crate::Session) headless with synthetic input, to
/// test interaction without a display.
pub struct Harness {
    ctx: egui::Context,
    session: crate::Session,
    options: HeadlessOptions,
    time: f64,
    raster: Rasterizer,
    screen_height: f32,
}

impl Harness {
    /// A harness showing `messages` (first surface).
    pub fn new(messages: &[Value], options: HeadlessOptions) -> Result<Self, RuntimeError> {
        let ctx = egui::Context::default();
        ctx.set_visuals(options.theme.visuals());
        crate::fonts::install(&ctx);
        ctx.set_pixels_per_point(options.pixels_per_point);
        crate::set_asset_policy(&ctx, options.assets.clone());
        Ok(Self {
            ctx,
            session: crate::Session::new(messages, None)?,
            options,
            time: 0.0,
            raster: Rasterizer::new(),
            screen_height: MAX_HEIGHT,
        })
    }

    /// Sets the screen height in points (default: very tall). Overlays such
    /// as an open Modal are centred on the screen, so give a window-like
    /// height before [`Self::screenshot`] when one is open.
    pub fn with_screen_height(mut self, height: f32) -> Self {
        self.screen_height = height;
        self
    }

    /// Applies more messages to the running session (a live update).
    pub fn apply(&mut self, messages: &[Value]) -> Result<(), RuntimeError> {
        self.session.apply(messages)
    }

    /// Runs one frame with `events`.
    pub fn frame(&mut self, events: Vec<egui::Event>) -> (DrawOutput, Option<crate::Outcome>) {
        let (drawn, outcome, _) = self.pass(events);
        (drawn, outcome)
    }

    /// Runs a frame and rasterizes it: the whole screen when a screen height
    /// was set, else cropped to the content.
    pub fn screenshot(&mut self) -> Canvas {
        let (_, _, (shapes, ppp, height)) = self.pass(Vec::new());
        let primitives = self.ctx.tessellate(shapes, ppp);
        let h = if self.screen_height < MAX_HEIGHT {
            self.screen_height
        } else {
            height
        };
        let mut canvas = Canvas::new(
            (self.options.width * ppp).round() as usize,
            (h * ppp).ceil().max(1.0) as usize,
            self.options.theme.visuals().panel_fill,
        );
        self.raster.paint(&mut canvas, &primitives, ppp);
        canvas
    }

    #[allow(clippy::type_complexity)]
    fn pass(
        &mut self,
        events: Vec<egui::Event>,
    ) -> (
        DrawOutput,
        Option<crate::Outcome>,
        (Vec<egui::epaint::ClippedShape>, f32, f32),
    ) {
        self.time += 1.0 / 60.0;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(self.options.width, self.screen_height),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let mut result = (DrawOutput::default(), None);
        let mut height = 0.0;
        let session = &mut self.session;
        let width = self.options.width;
        let mut output = self.ctx.run_ui(input, |ui| {
            let inner = egui::Frame::new().inner_margin(MARGIN).show(ui, |ui| {
                ui.set_width(width - 2.0 * MARGIN);
                result = session.ui(ui);
            });
            height = inner.response.rect.max.y;
        });
        self.raster.set_textures(&output.textures_delta);
        self.raster.free_textures(&output.textures_delta);
        output.textures_delta.clear();
        let ppp = output.pixels_per_point;
        (result.0, result.1, (output.shapes, ppp, height))
    }

    /// Clicks component `component_id` to focus it, then types `text`.
    pub fn type_text(&mut self, component_id: &str, text: &str) -> Option<crate::Outcome> {
        let clicked = self.click(component_id);
        clicked.or(self.frame(vec![egui::Event::Text(text.to_owned())]).1)
    }

    /// Presses and releases `key`; returns the outcome it produced.
    pub fn key(&mut self, key: egui::Key) -> Option<crate::Outcome> {
        let event = |pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let outcome = self.frame(vec![event(true)]).1;
        outcome.or(self.frame(vec![event(false)]).1)
    }

    /// The data-model value at absolute `path` of the shown surface.
    pub fn value(&self, path: &str) -> Option<Value> {
        use ekran_core::Runtime;
        self.session
            .runtime()
            .value(self.session.surface(), "/", path)
    }

    /// Clicks the centre of component `component_id` (the first instance
    /// drawn); returns the outcome the click produced.
    pub fn click(&mut self, component_id: &str) -> Option<crate::Outcome> {
        self.frame(Vec::new());
        let (drawn, _) = self.frame(Vec::new());
        let rect = drawn
            .hits
            .iter()
            .find(|(a, _)| a.component_id == component_id)
            .map(|(_, r)| *r)?;
        let pos = rect.center();
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut outcome = self.frame(vec![egui::Event::PointerMoved(pos)]).1;
        outcome = outcome.or(self.frame(vec![button(true)]).1);
        outcome.or(self.frame(vec![button(false)]).1)
    }
}
