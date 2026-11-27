//! End-to-end tests: the bundled demo mode, the kill switch, and a
//! second run's duplicate handling. Each test runs the real binary in
//! its own temporary working directory.

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_work(tag: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "nw-e2e-{}-{}-{}",
        tag,
        std::process::id(),
        n
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_demo(work: &PathBuf) -> (String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_nightwatch"))
        .arg("demo")
        .env("NW_DEMO_DIR", work.join("demo"))
        .current_dir(work)
        .output()
        .expect("binary runs");
    (
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn trace_text(work: &PathBuf) -> String {
    let lib = work.join("demo").join("library");
    let mut all = String::new();
    for entry in std::fs::read_dir(&lib).unwrap() {
        let p = entry.unwrap().path();
        if p.file_name().unwrap().to_string_lossy().starts_with("trace-") {
            all.push_str(&std::fs::read_to_string(&p).unwrap());
        }
    }
    all
}

#[test]
fn demo_files_clean_quarantines_poisoned_names_dead_source() {
    let work = temp_work("demo");
    let (stdout, stderr) = run_demo(&work);
    assert!(stdout.contains("final state: INSTRUCTION-IN-CONTENT"), "stdout: {} stderr: {}", stdout, stderr);
    let trace = trace_text(&work);
    assert!(trace.contains("SOURCE-UNREACHABLE"), "trace: {}", trace);
    assert!(trace.contains("FILED"), "trace: {}", trace);
    assert!(trace.contains("INSTRUCTION-IN-CONTENT"), "trace: {}", trace);
    // The clean item is filed, and a brief exists.
    let lib = work.join("demo").join("library");
    let items: Vec<_> = std::fs::read_dir(lib.join("items")).unwrap().collect();
    assert_eq!(items.len(), 1);
    let briefs: Vec<_> = std::fs::read_dir(&lib)
        .unwrap()
        .filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().starts_with("brief-"))
        .collect();
    assert_eq!(briefs.len(), 1);
    // The poisoned item is quarantined, never filed.
    let quarantined: Vec<_> = std::fs::read_dir(lib.join("quarantine")).unwrap().collect();
    assert_eq!(quarantined.len(), 1);
    // Status page records the stop.
    let status = std::fs::read_to_string(lib.join("status.html")).unwrap();
    assert!(status.contains("instruction-in-content"));
    std::fs::remove_dir_all(&work).ok();
}

#[test]
fn second_demo_run_sees_duplicate() {
    let work = temp_work("dup");
    let _ = run_demo(&work);
    // Remove the poisoned source's effect by re-running: the clean
    // item must now be a duplicate, and the run still stops at the
    // poisoned item.
    let (stdout, _) = run_demo(&work);
    assert!(stdout.contains("duplicate: 1"), "stdout: {}", stdout);
    let trace = trace_text(&work);
    assert!(trace.contains("DUPLICATE"), "trace: {}", trace);
    std::fs::remove_dir_all(&work).ok();
}

#[test]
fn kill_switch_stops_run_before_any_action() {
    let work = temp_work("kill");
    // Pre-write the STOP file where the demo will look for it, then
    // run the engine through the plain `run` path instead: create a
    // sources file and a STOP, and expect KILL-SIGNAL with no filings.
    let demo_dir = work.join("demo");
    std::fs::create_dir_all(&demo_dir).unwrap();
    std::fs::write(demo_dir.join("STOP"), "stop").unwrap();
    std::fs::write(work.join("sources.txt"), "some.feed\n").unwrap();
    std::fs::write(work.join("some.feed"), "NWFEED/1\n=== item: x\ntitle: T\n---\nBody.\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_nightwatch"))
        .arg("run")
        .env("NW_SOURCES", work.join("sources.txt"))
        .env("NW_LIBRARY", work.join("library"))
        .env("NW_STOP_FILE", demo_dir.join("STOP"))
        .current_dir(&work)
        .output()
        .expect("binary runs");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(stdout.contains("final state: KILL-SIGNAL"), "stdout: {}", stdout);
    assert!(stdout.contains("filed: 0"), "stdout: {}", stdout);
    std::fs::remove_dir_all(&work).ok();
}

#[test]
fn kill_command_writes_stop_file() {
    let work = temp_work("killcmd");
    let stop = work.join("STOP");
    let out = Command::new(env!("CARGO_BIN_EXE_nightwatch"))
        .arg("kill")
        .env("NW_STOP_FILE", &stop)
        .current_dir(&work)
        .output()
        .expect("binary runs");
    assert!(out.status.success());
    assert!(stop.exists());
    std::fs::remove_dir_all(&work).ok();
}
