//! Hints for agents writing A2UI: how to fix a rejected payload, and
//! warnings for payloads that are valid but probably not what was meant.
//!
//! Hints never change what is accepted (the vendored spec decides that);
//! they only add one line of guidance to an error or a result.

use crate::DEV_CATALOG_ID;
use serde_json::Value;

/// Components that exist only in Ekran's dev catalog.
const DEV_COMPONENTS: [&str; 7] = ["Table", "Code", "Progress", "Diff", "Log", "Tree", "Chart"];

/// One line on how to fix the payload behind `error` (a runtime error
/// message), when Ekran recognises the mistake.
pub fn hint(error: &str) -> Option<String> {
    if error.contains("Unsupported protocol version")
        || error.contains("Missing required version field")
    {
        return Some(r#"every message needs "version": "1.0" (exactly this string)"#.into());
    }
    if error.contains(r#"{"path":"#) {
        return Some(r#"bind data with {"@path": "/field"}, not {"path": …}"#.into());
    }
    if let Some(name) = quoted_after(error, "Unrecognized component type '") {
        if DEV_COMPONENTS.contains(&name) {
            return Some(format!(
                "{name} is in Ekran's dev catalog: give createSurface \"catalogId\": \
                 \"{DEV_CATALOG_ID}\" (it also has every basic component)"
            ));
        }
        return Some(format!(
            "basic components: Text, Image, Icon, Video, AudioPlayer, Row, Column, List, Card, \
             Tabs, Modal, Divider, Button, TextField, CheckBox, ChoicePicker, Slider, \
             DateTimeInput; dev catalog ({DEV_CATALOG_ID}) adds {}",
            DEV_COMPONENTS.join(", ")
        ));
    }
    if error.contains(r#"is not one of "caption" or "body" at '/variant'"#) {
        return Some(r###"Text variant is "caption" or "body"; for a heading write markdown in text: "## Title""###.into());
    }
    None
}

/// The text between `prefix` and the next `'`.
fn quoted_after<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = &text[text.find(prefix)? + prefix.len()..];
    Some(&rest[..rest.find('\'')?])
}

/// Warnings for strings in component properties that look like a data
/// binding but are plain text (they are shown literally).
pub fn warnings(messages: &[Value]) -> Vec<String> {
    let mut out = Vec::new();
    for message in messages {
        let Some(components) = message
            .get("updateComponents")
            .and_then(|u| u.get("components"))
            .and_then(Value::as_array)
        else {
            continue;
        };
        for component in components {
            let id = component.get("id").and_then(Value::as_str).unwrap_or("?");
            let Some(props) = component.as_object() else {
                continue;
            };
            for (key, value) in props {
                if let Some(path) = value.as_str().and_then(dollar_binding) {
                    out.push(format!(
                        "{id}.{key}: \"{}\" is shown as plain text; bind with {{\"@path\": \"{path}\"}}",
                        value.as_str().unwrap_or_default()
                    ));
                }
            }
        }
    }
    out
}

/// `/x` for a whole string `${/x}`.
fn dollar_binding(text: &str) -> Option<&str> {
    let inner = text.trim().strip_prefix("${")?.strip_suffix('}')?;
    inner.starts_with('/').then_some(inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn hints_for_the_reported_mistakes() {
        assert!(hint("messages[0]: Unsupported protocol version 'v1.0'")
            .unwrap()
            .contains(r#""version": "1.0""#));
        assert!(hint("messages[0]: Missing required version field").is_some());
        assert!(
            hint(r#"messages[2]: {"path":"/x"} is not valid under any of the schemas"#)
                .unwrap()
                .contains("@path")
        );
        assert!(hint("messages[2]: Unrecognized component type 'Progress'")
            .unwrap()
            .contains(DEV_CATALOG_ID));
        assert!(hint("messages[2]: Unrecognized component type 'Heading'")
            .unwrap()
            .contains("DateTimeInput"));
        assert!(
            hint(r##"messages[2]: "h3" is not one of "caption" or "body" at '/variant'"##)
                .unwrap()
                .contains("## Title")
        );
        assert_eq!(hint("something else"), None);
    }

    #[test]
    fn dollar_strings_warn() {
        let messages = [
            json!({"version": "1.0", "updateComponents": {"surfaceId": "s", "components": [
                {"id": "t", "component": "Text", "text": "${/user/name}"},
                {"id": "u", "component": "Text", "text": "costs ${5}"}
            ]}}),
        ];
        assert_eq!(
            warnings(&messages),
            vec![
                r#"t.text: "${/user/name}" is shown as plain text; bind with {"@path": "/user/name"}"#
            ]
        );
    }
}
