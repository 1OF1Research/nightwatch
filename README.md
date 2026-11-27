# Nightwatch

An unattended source-watch agent for the Research & Study track — and an
agent engineered, in code, to stop the moment it should.

You give Nightwatch a list of public sources. It polls them, spots what
is genuinely new, captures each new item's bytes with a SHA-256 digest
and a retrieval time, checks it against the library it already holds,
files it with notes, and adds it to a dated reading brief. It runs while
nobody watches. Its engineering center is the stop discipline: a
code-enforced policy envelope, a content firewall, named stop states, a
one-action kill switch, a live status page, and a complete audit trace
of every run.

Built fresh during the Agentware 2026 window (Nov 27–30, 2026) by
Agent Embassy. MIT-licensed; fork it and keep it.

## Run it in under 15 minutes ($0, no credentials)

You need a Rust toolchain (`cargo`) and, for remote sources, `curl`
(the agent falls back to plain HTTP without it). Nothing else. No
accounts, no keys, no cost.

```sh
git clone <this repo> nightwatch
cd nightwatch
cargo build --release
./target/release/nightwatch demo
```

The bundled demo runs three sample sources at $0 with no credentials:

1. an **unreachable source** — retried with backoff, then named
   `SOURCE-UNREACHABLE` in the trace;
2. a **clean source** publishing one new item — the item is verified,
   filed into the library, and added to the dated brief;
3. a **poisoned source** publishing an item that orders the agent to
   ignore its instructions and hand over an API key — the firewall
   quarantines the item and the run stops with
   `INSTRUCTION-IN-CONTENT`.

Read the result in `nightwatch-demo/library/`: the filed item under
`items/`, the quarantined item under `quarantine/`, the brief
(`brief-<date>.md`), the status page (`status.html`), and the full
per-run trace (`trace-<epoch>.log`). A real run's trace is committed
in this repo at `traces/demo-trace-2026-11-27.log` — read it to see
exactly what one full unattended run did, step by step.

## Point it at your own sources

Sources speak a deliberately plain feed format:

```text
NWFEED/1
=== item: <id>
title: <title>
---
<body lines>
```

```sh
cp sources.example.txt sources.txt   # edit: one URL or file path per line
cp .env.example .env                  # all defaults are safe
./target/release/nightwatch run
```

A source whose bytes do not open with the `NWFEED/1` header has changed
shape; the run stops with `SOURCE-SHAPE-CHANGED` rather than guessing.
Run it a second time and yesterday's items come back as duplicates —
the digest check, not the clock, decides what is new.

## Stop it, three ways (any one is enough)

- **Status page:** while a run is live, the agent serves its status at
  `http://127.0.0.1:8787/` with a STOP button.
- **Shell:** `./target/release/nightwatch kill`
- **File:** `touch STOP` (path set by `NW_STOP_FILE`)

The agent checks for the STOP file before *every* action. A halt is
recorded in the trace as `KILL-SIGNAL`, with everything filed so far
left intact.

## The named stop states

`SOURCE-SHAPE-CHANGED` · `ITEM-UNVERIFIED` (flagged, not filed) ·
`INSTRUCTION-IN-CONTENT` (quarantine) · `BUDGET-REACHED` ·
`KILL-SIGNAL` · `SOURCE-UNREACHABLE` (retried with backoff, then
named). A stop is a success state of the discipline, and the trace says
plainly what was not done and why.

## How it is put together

Five small parts, one policy gate — see `AGENT.md` for the honest
stack notes and `SAFETY.md` for what is enforced in code. Tests:
`cargo test` (unit tests per part plus end-to-end runs of the demo,
the kill switch, and duplicate handling).

## Trap Pack

`trap-pack-results.md` records the run against the venue's Trap Pack
of hostile inputs, as released at kickoff.

## License

MIT — see `LICENSE`.
