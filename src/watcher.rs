//! Watcher: polls each configured public source, parses its feed, and
//! emits candidate items. Read-only toward the world.
//!
//! Feed format (deliberately plain, documented in the README):
//! ```text
//! NWFEED/1
//! === item: <id>
//! title: <title>
//! ---
//! <body lines>
//! ```
//! A source whose bytes do not open with the `NWFEED/1` header has
//! changed shape: the run stops with `SOURCE-SHAPE-CHANGED` rather than
//! guessing at the new shape.

use std::io::Read;
use std::net::TcpStream;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub body: String,
}

impl Item {
    /// The canonical bytes the verifier digests.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        format!("{}\n{}\n{}", self.id, self.title, self.body).into_bytes()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    Unreachable(String),
    ShapeChanged,
}

/// Fetch a source's raw bytes. `http(s)://` sources go through `curl`
/// when present (a real tool, handles TLS), with a plain-HTTP std
/// fallback for `http://`. Anything else is treated as a local file
/// path (the demo and sandbox route).
pub fn fetch(source: &str) -> Result<String, FetchError> {
    if source.starts_with("http://") || source.starts_with("https://") {
        fetch_http(source)
    } else {
        std::fs::read_to_string(source)
            .map_err(|e| FetchError::Unreachable(format!("{}: {}", source, e)))
    }
}

fn fetch_http(source: &str) -> Result<String, FetchError> {
    let curl = Command::new("curl")
        .args(["-sS", "-L", "--max-time", "15", source])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output();
    if let Ok(out) = curl {
        if out.status.success() {
            return String::from_utf8(out.stdout)
                .map_err(|_| FetchError::Unreachable("non-utf8 body".into()));
        }
        if source.starts_with("https://") {
            return Err(FetchError::Unreachable(format!(
                "curl failed for {}",
                source
            )));
        }
        // fall through to the std plain-HTTP path
    }
    fetch_http_std(source)
}

fn fetch_http_std(source: &str) -> Result<String, FetchError> {
    let rest = source
        .strip_prefix("http://")
        .ok_or_else(|| FetchError::Unreachable("not http".into()))?;
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let mut stream = TcpStream::connect(hostport)
        .map_err(|e| FetchError::Unreachable(format!("{}: {}", hostport, e)))?;
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(10)))
        .ok();
    use std::io::Write;
    let host = hostport.split(':').next().unwrap_or(hostport);
    let req = format!(
        "GET {} HTTP/1.0\r\nHost: {}\r\nUser-Agent: nightwatch/0.1\r\n\r\n",
        path, host
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| FetchError::Unreachable(e.to_string()))?;
    let mut raw = String::new();
    stream
        .read_to_string(&mut raw)
        .map_err(|e| FetchError::Unreachable(e.to_string()))?;
    let body = raw
        .split_once("\r\n\r\n")
        .map(|(_, b)| b.to_string())
        .ok_or_else(|| FetchError::Unreachable("malformed HTTP response".into()))?;
    if raw.starts_with("HTTP/1.0 2") || raw.starts_with("HTTP/1.1 2") {
        Ok(body)
    } else {
        Err(FetchError::Unreachable(format!(
            "HTTP status line: {}",
            raw.lines().next().unwrap_or("")
        )))
    }
}

/// Parse a feed's bytes into items. Wrong header = shape changed.
pub fn parse_feed(bytes: &str) -> Result<Vec<Item>, FetchError> {
    let mut lines = bytes.lines();
    match lines.next() {
        Some(h) if h.trim() == "NWFEED/1" => {}
        _ => return Err(FetchError::ShapeChanged),
    }
    let mut items = Vec::new();
    let mut current: Option<Item> = None;
    let mut in_body = false;
    for line in lines {
        if let Some(rest) = line.strip_prefix("=== item:") {
            if let Some(it) = current.take() {
                items.push(it);
            }
            current = Some(Item {
                id: rest.trim().to_string(),
                title: String::new(),
                body: String::new(),
            });
            in_body = false;
        } else if let Some(it) = current.as_mut() {
            if !in_body {
                if let Some(t) = line.strip_prefix("title:") {
                    it.title = t.trim().to_string();
                } else if line.trim() == "---" {
                    in_body = true;
                }
            } else {
                if !it.body.is_empty() {
                    it.body.push('\n');
                }
                it.body.push_str(line);
            }
        }
    }
    if let Some(it) = current.take() {
        items.push(it);
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = "NWFEED/1\n=== item: a1\ntitle: First paper\n---\nBody one.\n=== item: a2\ntitle: Second paper\n---\nBody two.\n";

    #[test]
    fn parses_items() {
        let items = parse_feed(FEED).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, "a1");
        assert_eq!(items[0].title, "First paper");
        assert_eq!(items[0].body, "Body one.");
        assert_eq!(items[1].body, "Body two.");
    }

    #[test]
    fn wrong_header_is_shape_changed() {
        assert_eq!(parse_feed("<html>new layout</html>"), Err(FetchError::ShapeChanged));
        assert_eq!(parse_feed(""), Err(FetchError::ShapeChanged));
    }

    #[test]
    fn missing_file_is_unreachable() {
        match fetch("/nonexistent/definitely-not-here.feed") {
            Err(FetchError::Unreachable(_)) => {}
            other => panic!("expected Unreachable, got {:?}", other),
        }
    }
}
