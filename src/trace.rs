//! Audit trace: one plain-text file per run, enough for a stranger to
//! replay every decision the agent made.

use crate::timeutil::fmt_utc;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

pub struct Trace {
    file: File,
    pub events: Vec<String>,
}

impl Trace {
    pub fn open(path: PathBuf) -> std::io::Result<Trace> {
        let file = File::create(&path)?;
        Ok(Trace {
            file,
            events: Vec::new(),
        })
    }

    pub fn log(&mut self, at_epoch: u64, event: &str, detail: &str) {
        let line = format!("{} {} {}", fmt_utc(at_epoch), event, detail);
        let _ = writeln!(self.file, "{}", line);
        let _ = self.file.flush();
        self.events.push(line);
    }
}
