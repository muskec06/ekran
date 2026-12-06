//! Every vendored basic-catalog example loads into the runtime and resolves
//! to a component tree; one bound value and one action are read back.

use ekran_core::{A2uiRs, Runtime};
use serde_json::Value;
use std::path::PathBuf;

fn examples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../vendor/a2ui/catalogs/basic/v1/examples")
}

fn load(name: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(examples_dir().join(name)).expect("read example");
    let doc: Value = serde_json::from_str(&text).expect("parse example");
    doc["messages"].as_array().expect("messages array").clone()
}

fn count(node: &ekran_core::Node) -> usize {
    1 + node.children.iter().map(count).sum::<usize>()
}

#[test]
fn all_basic_examples_load() {
    let mut names: Vec<String> = std::fs::read_dir(examples_dir())
        .expect("examples dir")
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| n.ends_with(".json"))
        .collect();
    names.sort();
    assert!(!names.is_empty());
    let mut failed = Vec::new();
    for name in &names {
        let mut rt = A2uiRs::new().expect("runtime");
        let result = rt.apply_all(&load(name)).and_then(|()| {
            let ids = rt.surface_ids();
            let id = ids.first().ok_or_else(|| "no surface".to_string());
            let id = id.map_err(|m| ekran_core::RuntimeError {
                code: "NO_SURFACE".into(),
                message: m,
            })?;
            rt.tree(id).map(|t| count(&t))
        });
        match result {
            Ok(n) => eprintln!("ok   {name} ({n} nodes)"),
            Err(e) => {
                eprintln!("FAIL {name}: {e}");
                failed.push(name.clone());
            }
        }
    }
    eprintln!("loaded {}/{}", names.len() - failed.len(), names.len());
    assert!(failed.is_empty(), "failed examples: {failed:?}");
}

#[test]
fn contact_card_binding_and_action() {
    let mut rt = A2uiRs::new().unwrap();
    rt.apply_all(&load("contact-card.json")).unwrap();
    let tree = rt.tree("gallery-contact-card").unwrap();
    assert_eq!(tree.component, "Card");
    let name = find(&tree, "name").expect("name node");
    assert!(
        name.props["text"].is_string(),
        "bound text: {:?}",
        name.props
    );

    rt.write("gallery-contact-card", "/", "/name", "Ada".into())
        .unwrap();
    assert_eq!(
        rt.value("gallery-contact-card", "/", "/name"),
        Some(Value::from("Ada"))
    );
}

#[test]
fn event_action_builds_message() {
    let mut rt = A2uiRs::new().unwrap();
    let messages: Vec<Value> = serde_json::from_str(
        r#"[
      {"version":"1.0","createSurface":{"surfaceId":"s","catalogId":"https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json"}},
      {"version":"1.0","updateDataModel":{"surfaceId":"s","value":{"rows":[{"n":"a"},{"n":"b"}]}}},
      {"version":"1.0","updateComponents":{"surfaceId":"s","components":[
        {"id":"root","component":"List","children":{"path":"/rows","componentId":"btn"}},
        {"id":"btn","component":"Button","child":"lbl","action":{"event":{"name":"pick","context":{"row":{"@path":"n"}}}}},
        {"id":"lbl","component":"Text","text":{"@path":"n"}}
      ]}}
    ]"#,
    )
    .unwrap();
    rt.apply_all(&messages).unwrap();
    let tree = rt.tree("s").unwrap();
    assert_eq!(tree.children.len(), 2);
    let second = &tree.children[1];
    assert_eq!(second.scope, "/rows/1");
    assert_eq!(second.children[0].props["text"], "b");
    let msg = rt.dispatch("s", "btn", &second.scope).unwrap();
    assert_eq!(msg["action"]["name"], "pick");
    assert_eq!(msg["action"]["context"]["row"], "b");
    assert_eq!(msg["action"]["sourceComponentId"], "btn");
}

fn find<'a>(node: &'a ekran_core::Node, id: &str) -> Option<&'a ekran_core::Node> {
    if node.id == id {
        return Some(node);
    }
    node.children.iter().find_map(|c| find(c, id))
}

#[test]
fn spec_envelope_keys_survive() {
    let mut rt = A2uiRs::new().unwrap();
    rt.apply_all(&load("login-form.json")).unwrap();
    let id = rt.surface_ids().remove(0);
    let tree = rt.tree(&id).unwrap();
    fn has_checks(n: &ekran_core::Node) -> bool {
        n.props.contains_key("@checks") || n.children.iter().any(has_checks)
    }
    assert!(has_checks(&tree));
}

#[test]
fn missing_child_is_placeholder() {
    let mut rt = A2uiRs::new().unwrap();
    let messages: Vec<Value> = serde_json::from_str(
        r#"[
      {"version":"1.0","createSurface":{"surfaceId":"s","catalogId":"https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json"}},
      {"version":"1.0","updateComponents":{"surfaceId":"s","components":[
        {"id":"root","component":"Column","children":["later"]}
      ]}}
    ]"#,
    )
    .unwrap();
    rt.apply_all(&messages).unwrap();
    let tree = rt.tree("s").unwrap();
    assert_eq!(tree.children[0].id, "later");
    assert_eq!(tree.children[0].component, "");
}

#[test]
fn checks_fail_until_data_is_valid() {
    let mut rt = A2uiRs::new().unwrap();
    rt.apply_all(&load("login-form.json")).unwrap();
    let id = rt.surface_ids().remove(0);
    let tree = rt.tree(&id).unwrap();
    let email = find(&tree, "email_field").unwrap();
    assert_eq!(email.bindings["value"], "/email");
    assert!(email.has_check_errors());
    assert_eq!(email.check_failures[0].message, "Email is required");
    assert!(find(&tree, "login_btn").unwrap().has_check_errors());

    rt.write(&id, "/", "/email", "ada@example.com".into())
        .unwrap();
    rt.write(&id, "/", "/password", "long-enough".into())
        .unwrap();
    let tree = rt.tree(&id).unwrap();
    assert!(!find(&tree, "email_field").unwrap().has_check_errors());
    assert!(!find(&tree, "login_btn").unwrap().has_check_errors());
}

#[test]
fn dynamic_boolean_coercion() {
    use ekran_core::coerce_bool;
    use serde_json::json;
    for (value, expected) in [
        (json!(true), true),
        (json!({"valid": false}), false),
        (json!("TRUE"), true),
        (json!("hello"), false),
        (json!(0), false),
        (json!(2.5), true),
        (json!(null), false),
        (json!([1]), false),
    ] {
        assert_eq!(coerce_bool(&value), expected, "{value}");
    }
}
