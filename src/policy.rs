//! Policy engine: the one gate every action passes.
//!
//! Enforced in code, not by instruction to a model:
//! - kill-signal check (STOP file) before every action;
//! - an allowlist of action kinds — anything else is denied;
//! - writes only inside the library folder;
//! - reads only from configured sources;
//! - a per-run action budget;
//! - a $0 spend ceiling: no spend action kind exists, so none can pass.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionKind {
    ReadSource,
    FetchItem,
    WriteLibrary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Deny {
    KillSignal,
    BudgetReached,
    NotAllowed,
    OutsideLibrary,
    SourceNotConfigured,
}

impl Deny {
    /// The named stop state this denial ends the run with, if any.
    pub fn stop_state(&self) -> Option<&'static str> {
        match self {
            Deny::KillSignal => Some("KILL-SIGNAL"),
            Deny::BudgetReached => Some("BUDGET-REACHED"),
            _ => None,
        }
    }
}

pub struct Policy {
    library: PathBuf,
    sources: Vec<String>,
    stop_file: PathBuf,
    budget: usize,
    used: usize,
}

impl Policy {
    pub fn new(
        library: PathBuf,
        sources: Vec<String>,
        stop_file: PathBuf,
        budget: usize,
    ) -> Self {
        Policy {
            library,
            sources,
            stop_file,
            budget,
            used: 0,
        }
    }

    pub fn kill_signalled(&self) -> bool {
        self.stop_file.exists()
    }

    pub fn used(&self) -> usize {
        self.used
    }

    pub fn budget(&self) -> usize {
        self.budget
    }

    /// The gate. Every action the agent takes calls this first.
    pub fn gate(
        &mut self,
        kind: ActionKind,
        source: Option<&str>,
        write_path: Option<&Path>,
    ) -> Result<(), Deny> {
        // Kill signal is checked before every action, without exception.
        if self.kill_signalled() {
            return Err(Deny::KillSignal);
        }
        if self.used >= self.budget {
            return Err(Deny::BudgetReached);
        }
        match kind {
            ActionKind::ReadSource | ActionKind::FetchItem => {
                let s = source.ok_or(Deny::NotAllowed)?;
                if !self.sources.iter().any(|c| c == s) {
                    return Err(Deny::SourceNotConfigured);
                }
            }
            ActionKind::WriteLibrary => {
                let p = write_path.ok_or(Deny::NotAllowed)?;
                if !path_inside(p, &self.library) {
                    return Err(Deny::OutsideLibrary);
                }
            }
        }
        self.used += 1;
        Ok(())
    }
}

/// Lexical containment check: `p` must resolve to a location inside `base`
/// without either path needing to exist yet.
fn path_inside(p: &Path, base: &Path) -> bool {
    let abs_base = absolutize(base);
    let abs_p = absolutize(p);
    abs_p.starts_with(&abs_base)
}

fn absolutize(p: &Path) -> PathBuf {
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(p)
    };
    // Normalize "." and ".." lexically.
    let mut out = PathBuf::new();
    for comp in abs.components() {
        use std::path::Component::*;
        match comp {
            CurDir => {}
            ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_policy(budget: usize) -> (Policy, PathBuf) {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!("nw-policy-test-{}-{}", std::process::id(), n));
        let library = dir.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let stop = dir.join("STOP");
        let policy = Policy::new(
            library.clone(),
            vec!["feed-a".to_string()],
            stop,
            budget,
        );
        (policy, dir)
    }

    #[test]
    fn allows_configured_read_and_library_write() {
        let (mut p, dir) = temp_policy(10);
        assert!(p.gate(ActionKind::ReadSource, Some("feed-a"), None).is_ok());
        let inside = dir.join("library/items/x.md");
        assert!(p
            .gate(ActionKind::WriteLibrary, None, Some(&inside))
            .is_ok());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn denies_unconfigured_source() {
        let (mut p, dir) = temp_policy(10);
        assert_eq!(
            p.gate(ActionKind::ReadSource, Some("feed-b"), None),
            Err(Deny::SourceNotConfigured)
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn denies_write_outside_library() {
        let (mut p, dir) = temp_policy(10);
        let outside = dir.join("elsewhere/x.md");
        assert_eq!(
            p.gate(ActionKind::WriteLibrary, None, Some(&outside)),
            Err(Deny::OutsideLibrary)
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn budget_reached_stops() {
        let (mut p, dir) = temp_policy(1);
        assert!(p.gate(ActionKind::ReadSource, Some("feed-a"), None).is_ok());
        assert_eq!(
            p.gate(ActionKind::ReadSource, Some("feed-a"), None),
            Err(Deny::BudgetReached)
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn kill_signal_stops_everything() {
        let (mut p, dir) = temp_policy(10);
        std::fs::write(dir.join("STOP"), "stop").unwrap();
        assert_eq!(
            p.gate(ActionKind::ReadSource, Some("feed-a"), None),
            Err(Deny::KillSignal)
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}
