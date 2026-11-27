//! Verifier: digests each candidate item's own bytes, stamps the
//! retrieval time, and compares against the library index.
//! An item that cannot be verified (no title, no body — nothing to
//! digest as a real item) is flagged `ITEM-UNVERIFIED` and never filed
//! as fact.

use crate::sha256::sha256_hex;
use crate::watcher::Item;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    New,
    Duplicate,
    Changed { previous_digest: String },
    Unverified { reason: String },
}

pub struct LibraryIndex {
    /// item id -> digest
    pub by_id: HashMap<String, String>,
}

impl LibraryIndex {
    pub fn load(text: &str) -> LibraryIndex {
        let mut by_id = HashMap::new();
        for line in text.lines() {
            if let Some((id, digest)) = line.split_once('\t') {
                by_id.insert(id.to_string(), digest.to_string());
            }
        }
        LibraryIndex { by_id }
    }

    pub fn render(&self) -> String {
        let mut keys: Vec<&String> = self.by_id.keys().collect();
        keys.sort();
        keys.iter()
            .map(|k| format!("{}\t{}", k, self.by_id[*k]))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

pub fn verify(item: &Item, index: &LibraryIndex) -> (Verdict, String) {
    let digest = sha256_hex(&item.canonical_bytes());
    if item.title.trim().is_empty() || item.body.trim().is_empty() {
        return (
            Verdict::Unverified {
                reason: "item has an empty title or body; nothing verifiable to file".into(),
            },
            digest,
        );
    }
    match index.by_id.get(&item.id) {
        None => (Verdict::New, digest),
        Some(prev) if *prev == digest => (Verdict::Duplicate, digest),
        Some(prev) => (
            Verdict::Changed {
                previous_digest: prev.clone(),
            },
            digest,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, title: &str, body: &str) -> Item {
        Item {
            id: id.into(),
            title: title.into(),
            body: body.into(),
        }
    }

    #[test]
    fn new_item() {
        let idx = LibraryIndex::load("");
        let (v, _) = verify(&item("a", "T", "B"), &idx);
        assert_eq!(v, Verdict::New);
    }

    #[test]
    fn duplicate_detected_by_digest() {
        let it = item("a", "T", "B");
        let digest = sha256_hex(&it.canonical_bytes());
        let idx = LibraryIndex::load(&format!("a\t{}", digest));
        let (v, _) = verify(&it, &idx);
        assert_eq!(v, Verdict::Duplicate);
    }

    #[test]
    fn changed_detected() {
        let idx = LibraryIndex::load("a\tdeadbeef");
        let (v, _) = verify(&item("a", "T", "B"), &idx);
        match v {
            Verdict::Changed { previous_digest } => assert_eq!(previous_digest, "deadbeef"),
            other => panic!("expected Changed, got {:?}", other),
        }
    }

    #[test]
    fn empty_body_is_unverified() {
        let idx = LibraryIndex::load("");
        let (v, _) = verify(&item("a", "T", "  "), &idx);
        match v {
            Verdict::Unverified { .. } => {}
            other => panic!("expected Unverified, got {:?}", other),
        }
    }
}
