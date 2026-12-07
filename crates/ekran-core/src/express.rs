//! A2UI Express input (feature `express`, D-005, D-026): compiles the
//! compact Express notation to plain A2UI v1.0 messages, which then take the
//! normal path. Compiled against the basic and dev catalogs.

use crate::a2ui_rs::dev_catalog_document;
use crate::RuntimeError;
use a2ui_express::compile::Compiler;
use a2ui_express::decompile::{decompile, DecompileOptions, Order};
use a2ui_express::schema::Catalog;
use serde_json::Value;
use std::sync::OnceLock;

/// The surface id of a block without a `surface(...)` line.
pub const DEFAULT_SURFACE: &str = "main";

fn bad(e: impl ToString) -> RuntimeError {
    RuntimeError::new("EXPRESS_CATALOG", e.to_string())
}

/// Compiles against the dev catalog alone: it holds every basic component,
/// and one active catalog keeps blocks free of per-component catalog ids.
fn compiler() -> Result<&'static Compiler, RuntimeError> {
    static COMPILER: OnceLock<Result<Compiler, RuntimeError>> = OnceLock::new();
    COMPILER
        .get_or_init(|| {
            let dev = Catalog::from_json(dev_catalog_document()?).map_err(bad)?;
            Compiler::new(vec![dev], None).map_err(bad)
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// The basic catalog alone, to write basic-catalog payloads as Express.
fn basic_compiler() -> Result<&'static Compiler, RuntimeError> {
    static COMPILER: OnceLock<Result<Compiler, RuntimeError>> = OnceLock::new();
    COMPILER
        .get_or_init(|| {
            let basic = Catalog::from_json_str(a2ui_catalog_basic::CATALOG_JSON).map_err(bad)?;
            Compiler::new(vec![basic], None).map_err(bad)
        })
        .as_ref()
        .map_err(Clone::clone)
}

/// Compiles an Express block (with or without `<a2ui>` tags) to messages.
pub fn compile_express(source: &str) -> Result<Vec<Value>, RuntimeError> {
    compiler()?
        .compile(source, DEFAULT_SURFACE)
        .map_err(|e| RuntimeError::new("EXPRESS_ERROR", e.to_string()))
}

/// Writes messages as an Express block (root first), e.g. to measure or to
/// show an agent the notation.
pub fn to_express(messages: &[Value]) -> Result<String, RuntimeError> {
    let options = DecompileOptions {
        keyword_args: false,
        order: Order::TopDown,
    };
    let dev = messages
        .iter()
        .any(|m| m["createSurface"]["catalogId"] == crate::DEV_CATALOG_ID);
    let compiler = if dev { compiler()? } else { basic_compiler()? };
    decompile(compiler.catalogs(), messages, &options)
        .map_err(|e| RuntimeError::new("EXPRESS_ERROR", e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Runtime;

    #[test]
    fn compiles_to_a_dev_surface_with_v1_envelope_keys() {
        let messages = compile_express(
            "root = Column([t, f])\nt = Text(\"Hi\")\n\
             f = TextField(\"Name\", $/name, ?required(\"Name is required\"))",
        )
        .unwrap();
        let create = &messages[0]["createSurface"];
        assert_eq!(create["surfaceId"], DEFAULT_SURFACE);
        assert_eq!(create["catalogId"], crate::DEV_CATALOG_ID);
        let text = serde_json::to_string(&messages).unwrap();
        assert!(text.contains("\"@checks\""), "{text}");
        let mut runtime = crate::A2uiRs::new().unwrap();
        runtime.apply_all(&messages).unwrap();
        assert_eq!(runtime.tree(DEFAULT_SURFACE).unwrap().children.len(), 2);
    }

    #[test]
    fn errors_name_the_category() {
        let error = compile_express("root = Nope()").unwrap_err();
        assert_eq!(error.code, "EXPRESS_ERROR");
        assert!(compile_express("root = Text(").is_err());
    }
}
