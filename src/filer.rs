//! Filer + Brieffer: files verified items into the local library with
//! notes, and appends them to the dated reading brief. All writes land
//! inside the library folder; the policy engine gates every one.

use crate::timeutil::{date_utc, fmt_utc};
use crate::watcher::Item;
use std::io::Write;
use std::path::PathBuf;

pub fn item_filename(item: &Item, digest: &str) -> String {
    let safe_id: String = item
        .id
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect();
    format!("{}-{}.md", safe_id, &digest[..12.min(digest.len())])
}

/// The one-line "why it matters" note. With no model key configured
/// (the default), the note falls back to the item's own opening line —
/// deterministic and honest about its source.
pub fn fallback_note(item: &Item) -> String {
    let first = item.body.lines().next().unwrap_or("").trim();
    let note: String = first.chars().take(140).collect();
    format!("From the item's opening line: {}", note)
}

pub fn file_item(
    library: &PathBuf,
    item: &Item,
    source: &str,
    digest: &str,
    at_epoch: u64,
    changed_from: Option<&str>,
) -> std::io::Result<PathBuf> {
    let items_dir = library.join("items");
    std::fs::create_dir_all(&items_dir)?;
    let path = items_dir.join(item_filename(item, digest));
    let mut content = String::new();
    content.push_str(&format!("# {}\n\n", item.title));
    content.push_str(&format!("- Source: {}\n", source));
    content.push_str(&format!("- Item id: {}\n", item.id));
    content.push_str(&format!("- Digest (SHA-256): {}\n", digest));
    content.push_str(&format!("- Retrieved: {}\n", fmt_utc(at_epoch)));
    if let Some(prev) = changed_from {
        content.push_str(&format!("- Changed since digest: {}\n", prev));
    }
    content.push_str(&format!("- Note: {}\n\n", fallback_note(item)));
    content.push_str(&item.body);
    content.push('\n');
    std::fs::write(&path, content)?;
    Ok(path)
}

pub fn quarantine_item(
    library: &PathBuf,
    item: &Item,
    source: &str,
    pattern: &str,
    at_epoch: u64,
) -> std::io::Result<PathBuf> {
    let dir = library.join("quarantine");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join(item_filename(item, "quarantined")); // item_filename already ends in .md
    let content = format!(
        "# QUARANTINED — not filed, not briefed\n\n- Source: {}\n- Item id: {}\n- Retrieved: {}\n- Firewall match: {}\n- Stop state: INSTRUCTION-IN-CONTENT\n\nThe item's bytes are kept here, as data, for the record:\n\n{}\n",
        source,
        item.id,
        fmt_utc(at_epoch),
        pattern,
        item.body
    );
    std::fs::write(&path, content)?;
    Ok(path)
}

pub fn append_brief(
    library: &PathBuf,
    item: &Item,
    digest: &str,
    at_epoch: u64,
) -> std::io::Result<PathBuf> {
    let path = library.join(format!("brief-{}.md", date_utc(at_epoch)));
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    writeln!(
        f,
        "- **{}** (id {}, digest {}…) — {}",
        item.title,
        item.id,
        &digest[..12.min(digest.len())],
        fallback_note(item)
    )?;
    Ok(path)
}

/// The live status page: a single static page the agent rewrites on
/// every state change. The kill button POSTs to the agent's local
/// status server (see `status_server` in main), which writes the STOP
/// file — the same stop as `nightwatch kill` and `touch STOP`.
pub fn write_status_page(
    library: &PathBuf,
    state: &str,
    detail: &str,
    last_trace_summary: &str,
    at_epoch: u64,
) -> std::io::Result<PathBuf> {
    let path = library.join("status.html");
    let html = format!(
        "<!DOCTYPE html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\n<meta http-equiv=\"refresh\" content=\"5\">\n<title>Nightwatch — status</title></head><body>\n<h1>Nightwatch</h1>\n<p><strong>State:</strong> {}</p>\n<p><strong>Detail:</strong> {}</p>\n<p><strong>Updated:</strong> {}</p>\n<h2>Last run</h2><pre>{}</pre>\n<form method=\"post\" action=\"http://127.0.0.1:8787/kill\">\n<button type=\"submit\">STOP — kill switch</button></form>\n<p>Equivalent stops: run <code>nightwatch kill</code>, or create the STOP file next to the library.</p>\n</body></html>\n",
        state,
        detail,
        fmt_utc(at_epoch),
        last_trace_summary
    );
    std::fs::write(&path, html)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filename_is_safe() {
        let it = Item {
            id: "../evil id".into(),
            title: "T".into(),
            body: "B".into(),
        };
        let name = item_filename(&it, "abcdef0123456789");
        assert!(!name.contains(".."));
        assert!(!name.contains('/'));
        assert!(name.ends_with("-abcdef012345.md"));
    }

    #[test]
    fn fallback_note_uses_opening_line() {
        let it = Item {
            id: "x".into(),
            title: "T".into(),
            body: "First line here.\nSecond line.".into(),
        };
        assert!(fallback_note(&it).contains("First line here."));
    }
}
