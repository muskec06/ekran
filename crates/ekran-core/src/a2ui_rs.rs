//! [`Runtime`] backed by the `a2ui-runtime` crate (oku-theory/a2ui-rs) and
//! its embedded A2UI v1.0 basic catalog.

use crate::runtime::{CheckFailure, Node, Runtime, RuntimeError};
use a2ui_runtime::{
    resolve_path, AgentMessage, Catalog, CatalogSet, Derivation, DeriveEntry, Evaluator,
    FunctionRegistry, MessageLimits, MessageProcessor, Pointer, Scope, Surface, ValidationRules,
};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

/// The Ekran dev catalog's additions (catalogs/dev/v1/catalog.json).
pub const DEV_CATALOG_JSON: &str = include_str!("../../../catalogs/dev/v1/catalog.json");

/// The dev catalog's `catalogId`.
pub const DEV_CATALOG_ID: &str = "https://github.com/muskec06/ekran/catalogs/dev/v1/catalog.json";

/// The dev catalog: every basic-catalog component plus the additions in
/// [`DEV_CATALOG_JSON`] (D-025).
fn dev_catalog(basic: &Catalog) -> Result<Catalog, RuntimeError> {
    let bad = |m: String| RuntimeError::new("DEV_CATALOG", m);
    let doc: Value = serde_json::from_str(DEV_CATALOG_JSON).map_err(|e| bad(e.to_string()))?;
    if doc["catalogId"] != DEV_CATALOG_ID {
        return Err(bad("catalogId does not match DEV_CATALOG_ID".into()));
    }
    let added = doc["components"]
        .as_object()
        .ok_or_else(|| bad("no components".into()))?;
    let basic_doc = basic.to_json();
    let mut entries: Vec<DeriveEntry> = basic_doc["components"]
        .as_object()
        .map(|c| {
            c.keys()
                .filter(|k| !added.contains_key(*k))
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
        .into_iter()
        .map(DeriveEntry::Keep)
        .collect();
    entries.extend(
        added
            .iter()
            .map(|(name, schema)| DeriveEntry::Define(name.clone(), schema.clone())),
    );
    let mut derivation = Derivation::new(DEV_CATALOG_ID).components(entries);
    if let Some(text) = doc["instructions"].as_str() {
        derivation = derivation.instructions(text);
    }
    basic.derive(&derivation).map_err(err)
}

/// The full dev catalog document (basic components plus the additions), as
/// other tools such as the Express compiler read it.
pub fn dev_catalog_document() -> Result<Value, RuntimeError> {
    let basic = Catalog::parse(a2ui_catalog_basic::CATALOG_JSON, None, None).map_err(err)?;
    Ok(dev_catalog(&basic)?.to_json())
}

/// Deepest component nesting [`A2uiRs::tree`] resolves.
const MAX_TREE_DEPTH: usize = 64;

/// Properties kept as sent instead of evaluated.
const STRUCTURAL: [&str; 6] = ["id", "component", "child", "children", "action", "@checks"];

/// Component envelope keys that upstream A2UI renamed with an `@` prefix
/// (a2ui-project/a2ui#4044, 2026-11-11) after `a2ui-runtime` 0.4.0 was
/// published: (spec name, name 0.4.0 accepts). Messages are translated on
/// the way in and [`Node`] props back on the way out.
const ENVELOPE_KEYS: [(&str, &str); 4] = [
    ("@checks", "checks"),
    ("@accessibility", "accessibility"),
    ("@catalogId", "catalogId"),
    ("@metadata", "metadata"),
];

/// Renames spec envelope keys in a message's components to 0.4.0 names.
fn to_runtime_keys(message: &Value) -> Value {
    let mut message = message.clone();
    for body in ["createSurface", "updateComponents"] {
        let Some(components) = message
            .get_mut(body)
            .and_then(|b| b.get_mut("components"))
            .and_then(Value::as_array_mut)
        else {
            continue;
        };
        for component in components.iter_mut().filter_map(Value::as_object_mut) {
            for (spec, old) in ENVELOPE_KEYS {
                if !component.contains_key(old) {
                    if let Some(value) = component.remove(spec) {
                        component.insert(old.to_owned(), value);
                    }
                }
            }
        }
    }
    message
}

/// The spec name of a component key read back from the runtime.
fn spec_key(key: &str) -> &str {
    ENVELOPE_KEYS
        .iter()
        .find(|(_, old)| *old == key)
        .map_or(key, |(spec, _)| spec)
}

/// Protocol state from `a2ui-runtime`, with the basic and dev catalogs loaded.
#[derive(Debug)]
pub struct A2uiRs {
    processor: MessageProcessor,
    limits: MessageLimits,
    surfaces: BTreeSet<String>,
}

fn err(error: a2ui_runtime::Error) -> RuntimeError {
    RuntimeError::new(error.code().as_str(), error.to_string())
}

impl A2uiRs {
    /// A runtime with the basic catalog, the dev catalog and their functions
    /// (en-US locale, `openUrl` does nothing).
    pub fn new() -> Result<Self, RuntimeError> {
        let mut catalogs = CatalogSet::new();
        let basic = Catalog::parse(a2ui_catalog_basic::CATALOG_JSON, None, None).map_err(err)?;
        let dev = dev_catalog(&basic)?;
        let mut functions = FunctionRegistry::new();
        a2ui_catalog_basic::functions(&mut functions, Default::default()).map_err(err)?;
        // The dev catalog keeps the basic functions; bind the same code.
        let names: Vec<String> = dev.to_json()["functions"]
            .as_object()
            .map(|f| f.keys().cloned().collect())
            .unwrap_or_default();
        for name in names {
            if let Some(code) = functions.implementation(basic.id(), &name).cloned() {
                functions
                    .register(&dev, &name, move |args, context| code(args, context))
                    .map_err(err)?;
            }
        }
        catalogs.insert(dev).map_err(err)?;
        catalogs.insert(basic).map_err(err)?;
        Ok(Self {
            // Progressive rendering: components may arrive before their
            // parent or children (spec: "handle missing references
            // gracefully by rendering placeholders").
            processor: MessageProcessor::new(catalogs)
                .with_functions(functions)
                .with_rules(
                    ValidationRules::strict()
                        .allow_orphan_components(true)
                        .allow_dangling_references(true)
                        .allow_missing_root(true),
                ),
            limits: MessageLimits::default(),
            surfaces: BTreeSet::new(),
        })
    }

    fn surface(&self, id: &str) -> Result<&Surface, RuntimeError> {
        self.processor
            .surface(id)
            .ok_or_else(|| RuntimeError::new("SURFACE_NOT_FOUND", format!("no surface {id:?}")))
    }

    fn evaluate(&self, surface: &Surface, scope: &Pointer, value: &Value, user: bool) -> Value {
        let mut s = Scope::new(surface.id(), surface.catalog_id(), surface.data_model())
            .with_user_activation(user);
        if let Some(index) = template_index(scope) {
            s = s.in_template(scope.clone(), index);
        }
        Evaluator::new(self.processor.catalogs(), self.processor.functions())
            .evaluate(value, &s)
            .value
    }

    fn node(
        &self,
        surface: &Surface,
        id: &str,
        scope: &Pointer,
        stack: &mut Vec<String>,
    ) -> Result<Node, RuntimeError> {
        if stack.len() >= MAX_TREE_DEPTH || stack.iter().any(|s| s == id) {
            return Err(RuntimeError::new(
                "TREE_CYCLE",
                format!("component {id:?} nests itself or too deep"),
            ));
        }
        let Some(raw) = surface.unescaped_component(id) else {
            // Not arrived yet: an empty placeholder the renderer can draw.
            return Ok(Node {
                id: id.to_owned(),
                component: String::new(),
                props: Map::new(),
                scope: scope.to_string(),
                children: Vec::new(),
                bindings: BTreeMap::new(),
                check_failures: Vec::new(),
            });
        };
        stack.push(id.to_owned());
        let mut props = Map::new();
        let mut bindings = BTreeMap::new();
        for (key, value) in &raw {
            let key = spec_key(key);
            if let Some(path) = value.get("@path").and_then(Value::as_str) {
                if let Ok(at) = resolve_path(path, scope) {
                    bindings.insert(key.to_owned(), at.to_string());
                }
            }
            let kept = if STRUCTURAL.contains(&key) {
                value.clone()
            } else {
                self.evaluate(surface, scope, value, false)
            };
            props.insert(key.to_owned(), kept);
        }
        let mut children = Vec::new();
        if let Some(Value::String(child)) = raw.get("child") {
            children.push(self.node(surface, child, scope, stack)?);
        }
        // Tabs and Modal name their children in other properties.
        if let Some(Value::Array(tabs)) = raw.get("tabs") {
            for child in tabs.iter().filter_map(|t| t.get("child")?.as_str()) {
                children.push(self.node(surface, child, scope, stack)?);
            }
        }
        for key in ["trigger", "content"] {
            if let Some(Value::String(child)) = raw.get(key) {
                children.push(self.node(surface, child, scope, stack)?);
            }
        }
        match raw.get("children") {
            Some(Value::Array(ids)) => {
                for child in ids.iter().filter_map(Value::as_str) {
                    children.push(self.node(surface, child, scope, stack)?);
                }
            }
            Some(Value::Object(template)) => {
                let (Some(path), Some(child)) = (
                    template.get("path").and_then(Value::as_str),
                    template.get("componentId").and_then(Value::as_str),
                ) else {
                    return Err(RuntimeError::new("BAD_TEMPLATE", format!("in {id:?}")));
                };
                let base = resolve_path(path, scope).map_err(err)?;
                let count = match surface.data_model().get(&base) {
                    Some(Value::Array(items)) => items.len(),
                    _ => 0,
                };
                for index in 0..count {
                    let item = base.join(&Pointer::parse(&format!("/{index}")).map_err(err)?);
                    children.push(self.node(surface, child, &item, stack)?);
                }
            }
            _ => {}
        }
        stack.pop();
        let check_failures = match raw.get("checks") {
            Some(Value::Array(rules)) => self.failed_checks(surface, scope, rules),
            _ => Vec::new(),
        };
        Ok(Node {
            id: id.to_owned(),
            component: raw
                .get("component")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            props,
            scope: scope.to_string(),
            children,
            bindings,
            check_failures,
        })
    }

    /// Evaluates `@checks` rules; returns the failing ones.
    fn failed_checks(
        &self,
        surface: &Surface,
        scope: &Pointer,
        rules: &[Value],
    ) -> Vec<CheckFailure> {
        let mut failures = Vec::new();
        for rule in rules {
            let fallback = rule.get("message").and_then(Value::as_str);
            let result = self.evaluate(surface, scope, &rule["condition"], false);
            let (valid, message, severity) = match &result {
                Value::Object(r) if r.get("valid").is_some_and(Value::is_boolean) => (
                    r["valid"].as_bool().unwrap_or(false),
                    r.get("message").and_then(Value::as_str).or(fallback),
                    r.get("severity").and_then(Value::as_str),
                ),
                other => (coerce_bool(other), fallback, None),
            };
            if !valid {
                failures.push(CheckFailure {
                    message: message.unwrap_or("Invalid value").to_owned(),
                    severity: severity.unwrap_or("error").to_owned(),
                });
            }
        }
        failures
    }
}

/// The spec's "any value → boolean" coercion for `DynamicBoolean`.
pub fn coerce_bool(value: &Value) -> bool {
    match value {
        Value::Bool(b) => *b,
        Value::Object(r) if r.get("valid").is_some_and(Value::is_boolean) => {
            r["valid"].as_bool().unwrap_or(false)
        }
        Value::String(s) => s.eq_ignore_ascii_case("true"),
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        _ => false,
    }
}

/// The item index when `scope` points into a list (last segment numeric).
fn template_index(scope: &Pointer) -> Option<usize> {
    let text = scope.to_string();
    text.rsplit('/').next()?.parse().ok()
}

fn pointer(text: &str) -> Result<Pointer, RuntimeError> {
    Pointer::parse(text).map_err(err)
}

impl Runtime for A2uiRs {
    fn apply(&mut self, message: &Value) -> Result<(), RuntimeError> {
        let message = to_runtime_keys(message);
        let message = AgentMessage::from_json(&message, &self.limits).map_err(err)?;
        self.processor.handle(&message).map_err(err)?;
        // The processor looks surfaces up by id but does not list them.
        match &message {
            AgentMessage::CreateSurface(create) => {
                self.surfaces.insert(create.surface_id.clone());
            }
            AgentMessage::DeleteSurface(delete) => {
                self.surfaces.remove(&delete.surface_id);
            }
            _ => {}
        }
        Ok(())
    }

    fn surface_ids(&self) -> Vec<String> {
        self.surfaces.iter().cloned().collect()
    }

    fn tree(&self, surface_id: &str) -> Result<Node, RuntimeError> {
        let surface = self.surface(surface_id)?;
        self.node(surface, "root", &Pointer::root(), &mut Vec::new())
    }

    fn value(&self, surface_id: &str, scope: &str, path: &str) -> Option<Value> {
        let surface = self.processor.surface(surface_id)?;
        let at = resolve_path(path, &Pointer::parse(scope).ok()?).ok()?;
        surface.data_model().get(&at).cloned()
    }

    fn write(
        &mut self,
        surface_id: &str,
        scope: &str,
        path: &str,
        value: Value,
    ) -> Result<(), RuntimeError> {
        let at = resolve_path(path, &pointer(scope)?).map_err(err)?;
        self.apply(&json!({
            "version": "1.0",
            "updateDataModel": { "surfaceId": surface_id, "path": at.to_string(), "value": value }
        }))
    }

    fn dispatch(
        &self,
        surface_id: &str,
        component_id: &str,
        scope: &str,
    ) -> Result<Value, RuntimeError> {
        let surface = self.surface(surface_id)?;
        let scope = pointer(scope)?;
        let component = surface.unescaped_component(component_id).ok_or_else(|| {
            RuntimeError::new(
                "COMPONENT_NOT_FOUND",
                format!("no component {component_id:?}"),
            )
        })?;
        let Some(event) = component
            .get("action")
            .and_then(|a| a.get("event"))
            .and_then(Value::as_object)
        else {
            return Err(RuntimeError::new(
                "NO_EVENT_ACTION",
                format!("component {component_id:?} has no event action"),
            ));
        };
        let context = event.get("context").cloned().unwrap_or_else(|| json!({}));
        let mut action = Map::new();
        action.insert(
            "name".into(),
            event.get("name").cloned().unwrap_or_else(|| json!("")),
        );
        if let Some(message) = event.get("userMessage") {
            action.insert(
                "userMessage".into(),
                self.evaluate(surface, &scope, message, true),
            );
        }
        action.insert("surfaceId".into(), json!(surface_id));
        action.insert("sourceComponentId".into(), json!(component_id));
        action.insert("timestamp".into(), json!(crate::time::now_rfc3339()));
        action.insert(
            "context".into(),
            self.evaluate(surface, &scope, &context, true),
        );
        Ok(json!({ "version": "1.0", "action": action }))
    }
}
