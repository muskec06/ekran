//! Where a payload's asset URLs (Image, Video poster) may load from (D-023).
//!
//! A payload is untrusted, so loading is closed by default:
//! - `data:` URIs (base64) always load;
//! - local files load only from inside a directory the caller allowed
//!   (`--allow-dir`), after symlinks and `..` are resolved;
//! - network URLs never load (no fetching in Phase 1).

use crate::base64;
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Largest asset read or decoded from a `data:` URI, in bytes.
pub const MAX_ASSET_BYTES: u64 = 16 * 1024 * 1024;

/// Which asset sources a session may read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AssetPolicy {
    allow_dirs: Vec<PathBuf>,
}

/// Why an asset did not load.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetError {
    /// The policy does not allow this source.
    Blocked(String),
    /// The source is allowed but could not be read.
    Failed(String),
}

impl fmt::Display for AssetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Blocked(reason) => write!(f, "blocked: {reason}"),
            Self::Failed(reason) => write!(f, "failed: {reason}"),
        }
    }
}

impl AssetPolicy {
    /// Data URIs only.
    pub fn new() -> Self {
        Self::default()
    }

    /// Also allows files inside `dir` (and its subdirectories). Fails when
    /// `dir` is not an existing directory.
    pub fn allow_dir(mut self, dir: impl AsRef<Path>) -> Result<Self, String> {
        let dir = dir.as_ref();
        let canonical = dir
            .canonicalize()
            .map_err(|e| format!("--allow-dir {}: {e}", dir.display()))?;
        if !canonical.is_dir() {
            return Err(format!("--allow-dir {}: not a directory", dir.display()));
        }
        self.allow_dirs.push(canonical);
        Ok(self)
    }

    /// The allowed directories (canonical paths).
    pub fn allowed_dirs(&self) -> &[PathBuf] {
        &self.allow_dirs
    }

    /// Reads the bytes `url` names, if the policy allows it.
    pub fn load(&self, url: &str) -> Result<Vec<u8>, AssetError> {
        let url = url.trim();
        if url.is_empty() {
            return Err(AssetError::Failed("empty URL".into()));
        }
        if let Some(rest) = strip_scheme(url, "data") {
            return data_uri(rest);
        }
        if let Some(rest) = strip_scheme(url, "file") {
            return self.file(&file_url_path(rest));
        }
        if let Some(scheme) = scheme(url) {
            return Err(AssetError::Blocked(match scheme.as_str() {
                "http" | "https" => "network access is off".to_owned(),
                other => format!("unsupported URL scheme {other:?}"),
            }));
        }
        self.file(url)
    }

    fn file(&self, path: &str) -> Result<Vec<u8>, AssetError> {
        if self.allow_dirs.is_empty() {
            return Err(AssetError::Blocked(
                "local files are off (allow a directory with --allow-dir)".into(),
            ));
        }
        let path = Path::new(path);
        let candidates: Vec<PathBuf> = if path.is_absolute() {
            vec![path.to_path_buf()]
        } else {
            self.allow_dirs.iter().map(|d| d.join(path)).collect()
        };
        for candidate in candidates {
            let Ok(canonical) = candidate.canonicalize() else {
                continue;
            };
            if !self.allow_dirs.iter().any(|d| canonical.starts_with(d)) {
                return Err(AssetError::Blocked(
                    "path is outside the allowed directories".into(),
                ));
            }
            return read_limited(&canonical);
        }
        Err(AssetError::Failed("file not found".into()))
    }
}

/// The lower-case scheme of `url`, if it has one. One-letter schemes are
/// Windows drive letters (`C:\...`), not schemes.
fn scheme(url: &str) -> Option<String> {
    let (scheme, _) = url.split_once(':')?;
    let valid = scheme.len() > 1
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    valid.then(|| scheme.to_ascii_lowercase())
}

fn strip_scheme<'a>(url: &'a str, name: &str) -> Option<&'a str> {
    (scheme(url)? == name).then(|| &url[name.len() + 1..])
}

/// `//host/path` or `///path` → a local path (percent-decoded); a leading
/// `/` before a Windows drive letter is dropped.
fn file_url_path(rest: &str) -> String {
    let path = rest.strip_prefix("//").unwrap_or(rest);
    let path = match path.find('/') {
        Some(0) | None => path,
        Some(i) if path[..i].eq_ignore_ascii_case("localhost") => &path[i..],
        Some(_) => path, // a remote host: becomes a path that will not exist
    };
    let path = percent_decode(path);
    let bytes = path.as_bytes();
    if bytes.len() > 2 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
        path[1..].to_owned()
    } else {
        path
    }
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(value) = u8::from_str_radix(hex, 16) {
                out.push(value);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `data:[<mime>][;base64],<data>` (after `data:`).
fn data_uri(rest: &str) -> Result<Vec<u8>, AssetError> {
    let (meta, payload) = rest
        .split_once(',')
        .ok_or_else(|| AssetError::Failed("data URI without a comma".into()))?;
    if payload.len() as u64 > MAX_ASSET_BYTES / 3 * 4 + 4 {
        return Err(AssetError::Failed("data URI is larger than 16 MiB".into()));
    }
    if meta.split(';').any(|p| p.eq_ignore_ascii_case("base64")) {
        base64::decode(payload).map_err(|e| AssetError::Failed(format!("data URI: {e}")))
    } else {
        Ok(percent_decode(payload).into_bytes())
    }
}

fn read_limited(path: &Path) -> Result<Vec<u8>, AssetError> {
    let file = std::fs::File::open(path).map_err(|e| AssetError::Failed(e.to_string()))?;
    let mut bytes = Vec::new();
    file.take(MAX_ASSET_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| AssetError::Failed(e.to_string()))?;
    if bytes.len() as u64 > MAX_ASSET_BYTES {
        return Err(AssetError::Failed("file is larger than 16 MiB".into()));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ekran-assets-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn data_uri_always_loads() {
        let policy = AssetPolicy::new();
        assert_eq!(policy.load("data:image/png;base64,Zm9v").unwrap(), b"foo");
        assert_eq!(policy.load("DATA:text/plain,a%20b").unwrap(), b"a b");
        assert!(matches!(
            policy.load("data:nocomma"),
            Err(AssetError::Failed(_))
        ));
    }

    #[test]
    fn network_is_blocked() {
        let policy = AssetPolicy::new();
        for url in [
            "https://example.com/a.png",
            "http://127.0.0.1/a.png",
            "ftp://x/y",
        ] {
            assert!(
                matches!(policy.load(url), Err(AssetError::Blocked(_))),
                "{url}"
            );
        }
    }

    #[test]
    fn files_need_an_allowed_dir() {
        let dir = temp_dir("files");
        std::fs::write(dir.join("a.png"), b"png").unwrap();
        let path = dir.join("a.png");
        let blocked = AssetPolicy::new().load(path.to_str().unwrap());
        assert!(matches!(blocked, Err(AssetError::Blocked(_))));

        let policy = AssetPolicy::new().allow_dir(&dir).unwrap();
        assert_eq!(policy.load(path.to_str().unwrap()).unwrap(), b"png");
        assert_eq!(policy.load("a.png").unwrap(), b"png");
        assert!(matches!(
            policy.load("missing.png"),
            Err(AssetError::Failed(_))
        ));
    }

    #[test]
    fn escaping_the_allowed_dir_is_blocked() {
        let outer = temp_dir("outer");
        let inner = outer.join("inner");
        std::fs::create_dir_all(&inner).unwrap();
        std::fs::write(outer.join("secret.txt"), b"secret").unwrap();
        let policy = AssetPolicy::new().allow_dir(&inner).unwrap();
        let secret = outer.join("secret.txt");
        assert!(matches!(
            policy.load("../secret.txt"),
            Err(AssetError::Blocked(_))
        ));
        assert!(matches!(
            policy.load(secret.to_str().unwrap()),
            Err(AssetError::Blocked(_))
        ));
        #[cfg(unix)]
        {
            let link = inner.join("link.txt");
            let _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(&secret, &link).unwrap();
            assert!(matches!(
                policy.load("link.txt"),
                Err(AssetError::Blocked(_))
            ));
        }
    }

    #[test]
    fn file_urls() {
        assert_eq!(file_url_path("///tmp/a%20b.png"), "/tmp/a b.png");
        assert_eq!(file_url_path("//localhost/tmp/a.png"), "/tmp/a.png");
        assert_eq!(file_url_path("///C:/x/a.png"), "C:/x/a.png");
        assert_eq!(scheme(r"C:\x\a.png"), None);
        assert_eq!(scheme("HTTPS://x"), Some("https".into()));
    }
}
