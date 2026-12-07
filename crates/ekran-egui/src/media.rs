//! Image, Video and AudioPlayer. Asset bytes come only through the
//! session's [`AssetPolicy`] (D-023); Video and AudioPlayer show a poster or
//! label box with the URL, without playback (Phase 1).

use crate::draw::{str_prop, DrawOutput};
use egui::{
    pos2, vec2, Align2, Color32, ColorImage, CornerRadius, FontId, Id, Rect, Sense, Stroke,
    TextureHandle, TextureOptions, Ui, Vec2,
};
use ekran_core::{AssetError, AssetPolicy, Node};
use std::sync::Arc;

/// Largest decoded image side, in pixels.
const MAX_SIDE: u32 = 8192;

/// Makes `policy` the asset policy for everything drawn in `ctx`.
pub fn set_asset_policy(ctx: &egui::Context, policy: Arc<AssetPolicy>) {
    ctx.data_mut(|d| d.insert_temp(policy_id(), policy));
}

fn policy_id() -> Id {
    Id::NULL.with("ekran-asset-policy")
}

type Loaded = Result<(TextureHandle, [usize; 2]), AssetError>;

/// The texture for `url`, loaded once per context.
fn texture(ui: &Ui, url: &str) -> Loaded {
    let id = Id::NULL.with(("ekran-image", url));
    if let Some(loaded) = ui.ctx().data(|d| d.get_temp::<Loaded>(id)) {
        return loaded;
    }
    let policy = ui
        .ctx()
        .data(|d| d.get_temp::<Arc<AssetPolicy>>(policy_id()))
        .unwrap_or_default();
    let loaded = policy.load(url).and_then(|bytes| {
        let image = decode(&bytes).map_err(AssetError::Failed)?;
        let size = image.resolution();
        Ok((
            ui.ctx()
                .load_texture(short(url), image, TextureOptions::LINEAR),
            size,
        ))
    });
    ui.ctx().data_mut(|d| d.insert_temp(id, loaded.clone()));
    loaded
}

/// Decodes PNG or JPEG bytes to RGBA.
fn decode(bytes: &[u8]) -> Result<ColorImage, String> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    if reader.format().is_none() {
        return Err("not a PNG or JPEG image".into());
    }
    let rgba = reader.decode().map_err(|e| e.to_string())?.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()))
}

/// `url` shortened for messages (data URIs can be megabytes long).
fn short(url: &str) -> String {
    const MAX: usize = 80;
    if url.chars().count() <= MAX {
        url.to_owned()
    } else {
        let head: String = url.chars().take(MAX - 1).collect();
        format!("{head}…")
    }
}

/// Box size (points) for an Image `variant`.
fn box_size(variant: &str, available: f32) -> Vec2 {
    let size = match variant {
        "icon" => vec2(24.0, 24.0),
        "avatar" => vec2(48.0, 48.0),
        "smallFeature" => vec2(120.0, 90.0),
        "largeFeature" => vec2(400.0, 300.0),
        "header" => vec2(available, 160.0),
        _ => vec2(240.0, 180.0), // mediumFeature, the default
    };
    if size.x > available && available > 0.0 {
        size * (available / size.x)
    } else {
        size
    }
}

/// Where the image goes inside `rect` and which part of it shows, for a
/// CSS `object-fit` value.
fn fit_rect(fit: &str, rect: Rect, image: [usize; 2]) -> (Rect, Rect) {
    let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let (iw, ih) = (image[0].max(1) as f32, image[1].max(1) as f32);
    let (w, h) = (rect.width(), rect.height());
    let contain = (w / iw).min(h / ih);
    let scale = match fit {
        "fill" => return (rect, full),
        "contain" => contain,
        "cover" => (w / iw).max(h / ih),
        "none" => 1.0,
        "scaleDown" => contain.min(1.0),
        _ => return (rect, full),
    };
    let scaled = vec2(iw * scale, ih * scale);
    let shown = vec2(scaled.x.min(w), scaled.y.min(h));
    let uv = vec2(shown.x / scaled.x, shown.y / scaled.y);
    let uv_min = pos2((1.0 - uv.x) / 2.0, (1.0 - uv.y) / 2.0);
    (
        Rect::from_center_size(rect.center(), shown),
        Rect::from_min_size(uv_min, uv),
    )
}

pub(crate) fn image(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    let url = str_prop(node, "url").unwrap_or_default();
    let description = str_prop(node, "description").unwrap_or_default();
    let variant = str_prop(node, "variant").unwrap_or("mediumFeature");
    let size = box_size(variant, ui.available_width());
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let radius = if variant == "avatar" {
        CornerRadius::same((size.x / 2.0) as u8)
    } else {
        CornerRadius::same(4)
    };
    match texture(ui, url) {
        Ok((texture, pixels)) => {
            let (dest, uv) = fit_rect(str_prop(node, "fit").unwrap_or("fill"), rect, pixels);
            egui::Image::from_texture(&texture)
                .uv(uv)
                .corner_radius(radius)
                .paint_at(ui, dest);
        }
        Err(error) => {
            out.asset_errors.push((short(url), error.to_string()));
            let label = if description.is_empty() {
                "Image"
            } else {
                description
            };
            failed_box(ui, rect, radius, label, &error.to_string(), variant);
        }
    }
    if !description.is_empty() {
        response.on_hover_text(description);
    }
}

/// A box with the description and why the asset did not load.
fn failed_box(ui: &Ui, rect: Rect, radius: CornerRadius, label: &str, reason: &str, variant: &str) {
    let visuals = ui.visuals();
    let painter = ui.painter_at(rect);
    painter.rect(
        rect.shrink(0.5),
        radius,
        visuals.faint_bg_color,
        Stroke::new(1.0, visuals.weak_text_color()),
        egui::StrokeKind::Inside,
    );
    if matches!(variant, "icon" | "avatar") {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "?",
            FontId::proportional(rect.height() * 0.5),
            visuals.weak_text_color(),
        );
        return;
    }
    painter.text(
        rect.center() - vec2(0.0, 8.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(13.0),
        visuals.text_color(),
    );
    painter.text(
        rect.center() + vec2(0.0, 9.0),
        Align2::CENTER_CENTER,
        reason,
        FontId::proportional(10.0),
        visuals.weak_text_color(),
    );
}

pub(crate) fn video(ui: &mut Ui, node: &Node, out: &mut DrawOutput) {
    let url = str_prop(node, "url").unwrap_or_default();
    let size = {
        let width = ui.available_width().min(320.0);
        vec2(width, width * 9.0 / 16.0)
    };
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(rect);
    let radius = CornerRadius::same(4);
    painter.rect_filled(rect, radius, Color32::from_gray(32));
    if let Some(poster) = str_prop(node, "posterUrl").filter(|p| !p.is_empty()) {
        match texture(ui, poster) {
            Ok((texture, pixels)) => {
                let (dest, uv) = fit_rect("cover", rect, pixels);
                egui::Image::from_texture(&texture)
                    .uv(uv)
                    .corner_radius(radius)
                    .paint_at(ui, dest);
            }
            Err(error) => out.asset_errors.push((short(poster), error.to_string())),
        }
    }
    painter.circle_filled(rect.center(), 22.0, Color32::from_black_alpha(160));
    painter.text(
        rect.center() + vec2(2.0, 0.0),
        Align2::CENTER_CENTER,
        "▶",
        FontId::proportional(22.0),
        Color32::WHITE,
    );
    let band = Rect::from_min_max(pos2(rect.min.x, rect.max.y - 20.0), rect.max);
    painter.rect_filled(band, CornerRadius::ZERO, Color32::from_black_alpha(160));
    painter.text(
        band.left_center() + vec2(6.0, 0.0),
        Align2::LEFT_CENTER,
        short(url),
        FontId::proportional(11.0),
        Color32::from_gray(230),
    );
    response.on_hover_text(format!("Video (no playback): {}", short(url)));
}

pub(crate) fn audio(ui: &mut Ui, node: &Node) {
    let url = str_prop(node, "url").unwrap_or_default();
    let description = str_prop(node, "description").unwrap_or_default();
    egui::Frame::new()
        .stroke(Stroke::new(
            1.0,
            ui.visuals().widgets.noninteractive.bg_stroke.color,
        ))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("🔊").size(18.0));
                ui.vertical(|ui| {
                    if !description.is_empty() {
                        ui.label(description);
                    }
                    ui.label(egui::RichText::new(short(url)).small().weak());
                });
            });
        })
        .response
        .on_hover_text("Audio (no playback)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_modes() {
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 100.0));
        let image = [100, 100];
        let (dest, uv) = fit_rect("contain", rect, image);
        assert_eq!(dest.size(), vec2(100.0, 100.0));
        assert_eq!(uv.size(), vec2(1.0, 1.0));
        let (dest, uv) = fit_rect("cover", rect, image);
        assert_eq!(dest, rect);
        assert_eq!(uv.size(), vec2(1.0, 0.5));
        let (dest, _) = fit_rect("fill", rect, image);
        assert_eq!(dest, rect);
        let (dest, _) = fit_rect("scaleDown", rect, [50, 50]);
        assert_eq!(dest.size(), vec2(50.0, 50.0));
        let (dest, uv) = fit_rect("none", rect, [400, 50]);
        assert_eq!(dest.size(), vec2(200.0, 50.0));
        assert_eq!(uv.size(), vec2(0.5, 1.0));
    }

    #[test]
    fn decode_rejects_non_images() {
        assert!(decode(b"not an image").is_err());
    }
}
