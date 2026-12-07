//! Ekran core: A2UI protocol state and the library functions shared by the
//! CLI and the MCP server.
//!
//! Protocol state sits behind the [`Runtime`] trait so the implementation can
//! be swapped (D-003). The current one, [`A2uiRs`], wraps the `a2ui-runtime`
//! crate with the A2UI v1.0 basic catalog.

mod a2ui_rs;
pub mod assets;
pub mod base64;
#[cfg(feature = "express")]
pub mod express;
pub mod hints;
mod runtime;
mod time;

pub use a2ui_rs::{coerce_bool, dev_catalog_document, A2uiRs, DEV_CATALOG_ID, DEV_CATALOG_JSON};
pub use assets::{AssetError, AssetPolicy};
pub use runtime::{CheckFailure, Node, Runtime, RuntimeError};

/// Crate version, as set in the workspace manifest.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
