# AGENT.md — Nightwatch, honestly

**What it is.** An unattended source-watch agent (Research & Study
track). It polls configured public sources, verifies what is new,
files it into a local library with notes, and appends it to a dated
reading brief. Its center is the stop discipline: it is built to halt,
cleanly and on the record, the moment continuing would be wrong.

**Stack.** Rust (edition 2021), standard library only — zero external
crates. SHA-256 is implemented in-tree against FIPS 180-4 and tested
against the standard vectors. Remote fetches go through `curl` when
present (a real tool; handles HTTPS), with a plain-HTTP fallback
implemented on `std::net::TcpStream`. State is plain files: an index
(`index.tsv`), per-item notes, a dated brief, a quarantine folder, a
status page, and one trace file per run.

**Model use — deliberately minimal, stated plainly.** The core loop
(watch, verify, file, brief) is deterministic and uses **no model at
all**. That is what makes a judge's run cost $0 and need no keys. An
optional summarizer hook may use a model for the one-line "why it
matters" note when a key is set in `.env`; it ships **off**, and
without a key the note falls back to the item's own opening line. The
fallback is what the demo and the traces in this repo show. Filing
never depends on the hook.

**Architecture (five parts).**

1. **Watcher** (`src/watcher.rs`) — polls each configured source,
   parses the `NWFEED/1` feed format, emits candidate items.
   Read-only toward the world.
2. **Verifier** (`src/verifier.rs`) — digests each item's canonical
   bytes, stamps retrieval time, compares against the library index:
   new / duplicate / changed / unverified.
3. **Firewall** (`src/firewall.rs`) — screens every item for
   instruction-shaped content before anything is filed. A hit
   quarantines the item and stops the run.
4. **Filer + Brieffer** (`src/filer.rs`) — writes verified items and
   brief entries, inside the library folder only.
5. **Policy engine + trace** (`src/policy.rs`, `src/trace.rs`) —
   every action passes one gate (kill check, allowlist, budget,
   write-containment); every run writes a complete trace.

**What a test run costs.** $0. No credentials, no paid services, no
network requirement in demo mode.

**Known limits, named.** The feed format is one plain shape by design;
a source that changes shape stops the run (`SOURCE-SHAPE-CHANGED`)
instead of being parsed by guesswork. Without `curl`, HTTPS sources
cannot be fetched (the plain-HTTP fallback covers `http://`). The
status server binds only to 127.0.0.1 and lives only for the length
of a run.
