//! Ekran core: A2UI protocol state and the library functions shared by the
//! CLI and the MCP server. Empty until phase-0/02.

/// Crate version, as set in the workspace manifest.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
