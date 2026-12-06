//! Basic-catalog icon names → glyphs from egui's bundled fonts.

/// The glyph for a basic-catalog icon name, if one is mapped.
pub(crate) fn glyph(name: &str) -> Option<&'static str> {
    Some(match name {
        "accountCircle" | "person" => "👤",
        "add" => "➕",
        "arrowBack" => "⬅",
        "arrowForward" => "➡",
        "attachFile" => "📎",
        "calendarToday" | "event" => "📅",
        "call" | "phone" => "📞",
        "camera" | "photo" => "📷",
        "check" => "✔",
        "close" => "❌",
        "delete" => "🗑",
        "download" => "⬇",
        "edit" => "✏",
        "error" | "warning" => "⚠",
        "fastForward" => "⏩",
        "favorite" => "❤",
        "favoriteOff" => "♡",
        "folder" => "📁",
        "help" => "❓",
        "home" => "🏠",
        "info" => "ℹ",
        "locationOn" => "📍",
        "lock" => "🔒",
        "lockOpen" => "🔓",
        "mail" => "✉",
        "menu" => "☰",
        // No vertical ellipsis in the bundled fonts.
        "moreVert" | "moreHoriz" => "…",
        "notifications" => "🔔",
        "notificationsOff" => "🔕",
        "pause" => "⏸",
        "payment" => "💳",
        "shoppingCart" => "👜",
        "play" => "▶",
        "print" => "🖶",
        "refresh" => "🔄",
        "rewind" => "⏪",
        "search" => "🔍",
        "send" => "📤",
        "settings" => "⚙",
        "share" => "🔗",
        "skipNext" => "⏭",
        "skipPrevious" => "⏮",
        "star" => "★",
        "starHalf" => "⭐",
        "starOff" => "☆",
        "stop" => "⏹",
        "upload" => "⬆",
        "visibility" => "👁",
        "visibilityOff" => "🙈",
        "volumeDown" => "🔉",
        "volumeMute" | "volumeOff" => "🔇",
        "volumeUp" => "🔊",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::glyph;
    use serde_json::Value;

    /// Every basic-catalog icon name maps to a glyph egui's fonts can draw.
    #[test]
    fn catalog_icons_have_glyphs() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../vendor/a2ui/catalogs/basic/v1/catalog.json"
        );
        let catalog: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let names = catalog["components"]["Icon"]["properties"]["name"]["oneOf"][0]["enum"]
            .as_array()
            .expect("icon enum")
            .clone();
        let ctx = egui::Context::default();
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .drop_without_applying_deltas();
        let font = egui::FontId::proportional(18.0);
        assert!(
            ctx.fonts_mut(|f| f.has_glyphs(&font, "a")),
            "fonts not loaded"
        );
        let mut missing = Vec::new();
        for name in names.iter().filter_map(Value::as_str) {
            match glyph(name) {
                Some(g) if ctx.fonts_mut(|f| f.has_glyphs(&font, g)) => {}
                other => missing.push(format!("{name}={other:?}")),
            }
        }
        assert!(missing.is_empty(), "icons without a glyph: {missing:?}");
    }
}
