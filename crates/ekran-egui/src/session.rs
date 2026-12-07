//! One shown payload: protocol state, drawing, and the user's outcome.
//! Shared by the window, the headless harness, the CLI and the MCP server.

use crate::{draw, DrawOutput};
use ekran_core::{A2uiRs, Runtime, RuntimeError};
use serde_json::{json, Value};

/// What the user did with a shown surface.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    /// Surface id.
    pub surface: String,
    /// The action name, when the user triggered one.
    pub action: Option<String>,
    /// The action's resolved context (`null` without an action).
    pub context: Value,
    /// The full A2UI renderer-to-agent `action` message, if any.
    pub message: Option<Value>,
    /// The user closed the window without acting.
    pub closed: bool,
    /// The timeout passed without an action.
    pub timeout: bool,
}

impl Outcome {
    fn ended(surface: &str, closed: bool, timeout: bool) -> Self {
        Self {
            surface: surface.to_owned(),
            action: None,
            context: Value::Null,
            message: None,
            closed,
            timeout,
        }
    }

    /// Closed without an action.
    pub fn closed(surface: &str) -> Self {
        Self::ended(surface, true, false)
    }

    /// Timed out without an action.
    pub fn timed_out(surface: &str) -> Self {
        Self::ended(surface, false, true)
    }

    /// The result object printed by the CLI and returned by MCP.
    pub fn to_json(&self) -> Value {
        json!({
            "surface": self.surface,
            "action": self.action,
            "context": self.context,
            "closed": self.closed,
            "timeout": self.timeout,
        })
    }

    /// CLI exit code: 0 action, 2 closed, 3 timeout.
    pub fn exit_code(&self) -> i32 {
        if self.action.is_some() {
            0
        } else if self.timeout {
            3
        } else {
            2
        }
    }
}

/// Reads a payload: an array of messages, `{"messages": [...]}` (the
/// format of the vendored examples) or a single message object.
pub fn parse_payload(text: &str) -> Result<Vec<Value>, RuntimeError> {
    let value: Value = serde_json::from_str(text).map_err(|e| RuntimeError {
        code: "INVALID_JSON".into(),
        message: e.to_string(),
    })?;
    match value {
        Value::Array(messages) => Ok(messages),
        Value::Object(ref map) if map.get("messages").is_some_and(Value::is_array) => {
            Ok(map["messages"].as_array().cloned().unwrap_or_default())
        }
        Value::Object(_) => Ok(vec![value]),
        _ => Err(RuntimeError {
            code: "INVALID_PAYLOAD".into(),
            message: "expected a message, an array of messages or {\"messages\": [...]}".into(),
        }),
    }
}

/// A payload being shown.
#[derive(Debug)]
pub struct Session {
    runtime: A2uiRs,
    surface: String,
}

impl Session {
    /// Applies `messages`; shows `surface` or the first surface created.
    pub fn new(messages: &[Value], surface: Option<&str>) -> Result<Self, RuntimeError> {
        let mut runtime = A2uiRs::new()?;
        runtime.apply_all(messages)?;
        let surface = match surface {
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
        runtime.tree(&surface)?;
        Ok(Self { runtime, surface })
    }

    /// The resolved component tree of the surface shown.
    pub fn tree(&self) -> Result<ekran_core::Node, RuntimeError> {
        self.runtime.tree(&self.surface)
    }

    /// Writes user input to absolute data-model `path` (two-way binding).
    pub fn write(&mut self, path: &str, value: Value) -> Result<(), RuntimeError> {
        self.runtime.write(&self.surface, "/", path, value)
    }

    /// Dispatches the action of an activated component; `None` when it has
    /// no event action (logged to stderr).
    pub fn activate(&mut self, activation: &crate::Activation) -> Option<Outcome> {
        match self
            .runtime
            .dispatch(&self.surface, &activation.component_id, &activation.scope)
        {
            Ok(message) => Some(Outcome {
                surface: self.surface.clone(),
                action: message["action"]["name"].as_str().map(str::to_owned),
                context: message["action"]["context"].clone(),
                message: Some(message),
                closed: false,
                timeout: false,
            }),
            Err(error) => {
                eprintln!(
                    "ekran: action of {:?} ignored: {error}",
                    activation.component_id
                );
                None
            }
        }
    }

    /// Applies more messages (live updates) to the session's runtime.
    pub fn apply(&mut self, messages: &[Value]) -> Result<(), RuntimeError> {
        self.runtime.apply_all(messages)
    }

    /// The surface shown.
    pub fn surface(&self) -> &str {
        &self.surface
    }

    /// The runtime holding the protocol state.
    pub fn runtime(&self) -> &A2uiRs {
        &self.runtime
    }

    /// Draws one frame; returns the outcome when the user triggered an
    /// action this frame.
    pub fn ui(&mut self, ui: &mut egui::Ui) -> (DrawOutput, Option<Outcome>) {
        let tree = match self.runtime.tree(&self.surface) {
            Ok(tree) => tree,
            Err(error) => {
                ui.colored_label(ui.visuals().error_fg_color, error.to_string());
                return (DrawOutput::default(), None);
            }
        };
        let mut drawn = draw(ui, &tree);
        for (path, value) in &drawn.writes {
            if let Err(error) = self.runtime.write(&self.surface, "/", path, value.clone()) {
                eprintln!("ekran: input to {path} ignored: {error}");
            }
        }
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        if enter && !drawn.multiline_focused {
            if let Some(default) = drawn.default_button.clone() {
                drawn.activations.push(default);
            }
        }
        let outcome = drawn
            .activations
            .clone()
            .iter()
            .find_map(|a| self.activate(a));
        (drawn, outcome)
    }
}
