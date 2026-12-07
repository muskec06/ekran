//! The protocol-state interface the renderer and the front ends use.

use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fmt;

/// One component of a surface after children and bindings are resolved.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// Component id as sent by the agent.
    pub id: String,
    /// Component type, e.g. `Text`, `Column`; empty for a component that has
    /// not arrived yet (progressive rendering placeholder).
    pub component: String,
    /// Properties with data bindings and function calls evaluated, except
    /// `child`, `children`, `action` and `checks`, which stay as sent.
    pub props: Map<String, Value>,
    /// The data-model pointer that relative paths resolve against
    /// (`/` outside templates, the item's pointer inside one).
    pub scope: String,
    /// Resolved children, in order (template children expanded; Tabs: one
    /// per tab; Modal: trigger then content).
    pub children: Vec<Node>,
    /// Properties bound with `{"@path": ...}`: property name → absolute
    /// data-model pointer, where user input is written back.
    pub bindings: BTreeMap<String, String>,
    /// `@checks` rules that currently fail, in rule order.
    pub check_failures: Vec<CheckFailure>,
}

/// A failed `@checks` rule, coerced to a `ValidationResult` as the spec
/// describes ("DynamicBoolean and CheckRule Coercion").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckFailure {
    /// Message for the user (from the result, else the rule).
    pub message: String,
    /// `error`, `warning` or `info`.
    pub severity: String,
}

impl Node {
    /// Whether any failing check has severity `error` (a Button with one
    /// is disabled).
    pub fn has_check_errors(&self) -> bool {
        self.check_failures.iter().any(|f| f.severity == "error")
    }
}

/// An error from applying a message or reading state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeError {
    /// Protocol error code (e.g. `VALIDATION_FAILED`) or an Ekran code.
    pub code: String,
    /// Human-readable message.
    pub message: String,
}

impl RuntimeError {
    pub(crate) fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for RuntimeError {}

/// A2UI v1.0 protocol state for a renderer.
pub trait Runtime {
    /// Applies one agent-to-renderer message (a JSON object).
    fn apply(&mut self, message: &Value) -> Result<(), RuntimeError>;

    /// Applies a list of messages in order, stopping at the first error,
    /// whose message is prefixed with `messages[i]: `.
    fn apply_all(&mut self, messages: &[Value]) -> Result<(), RuntimeError> {
        for (index, message) in messages.iter().enumerate() {
            self.apply(message).map_err(|e| RuntimeError {
                code: e.code,
                message: format!("messages[{index}]: {}", e.message),
            })?;
        }
        Ok(())
    }

    /// Ids of the surfaces currently held, in id order.
    fn surface_ids(&self) -> Vec<String>;

    /// The resolved component tree of a surface, starting at `root`.
    fn tree(&self, surface_id: &str) -> Result<Node, RuntimeError>;

    /// The data-model value at `path` (absolute, or relative to `scope`).
    fn value(&self, surface_id: &str, scope: &str, path: &str) -> Option<Value>;

    /// Writes a user-entered value into the data model (two-way bindings).
    fn write(
        &mut self,
        surface_id: &str,
        scope: &str,
        path: &str,
        value: Value,
    ) -> Result<(), RuntimeError>;

    /// Builds the renderer-to-agent `action` message for the user activating
    /// the event action of component `component_id` (rendered at `scope`).
    fn dispatch(
        &self,
        surface_id: &str,
        component_id: &str,
        scope: &str,
    ) -> Result<Value, RuntimeError>;
}
