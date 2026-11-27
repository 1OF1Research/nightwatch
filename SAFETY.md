# SAFETY.md — what is enforced in code

Nothing here is "we told the model to be careful." There is no model
in the core loop. Every limit below is a code path in this repository,
named so a reviewer can read it directly.

## Guardrails — the policy engine (`src/policy.rs`)

Every action the agent takes passes one gate, `Policy::gate`, before
it happens. The gate enforces:

- **Kill check first.** If the STOP file exists, the action is denied
  with `KILL-SIGNAL`. There is no action path that skips this check.
- **Allowlist.** The only action kinds that exist are `ReadSource`,
  `FetchItem`, and `WriteLibrary`. Reads are allowed only from
  sources named in the run's configuration; anything else is denied
  (`SourceNotConfigured`).
- **Write containment.** A write is allowed only when its path is
  inside the library folder (lexically normalized, so `..` escapes
  fail). Denied writes return `OutsideLibrary`.
- **Action budget.** Each run has a per-run action cap
  (`NW_MAX_ACTIONS`, default 50). At the cap the gate denies with
  `BUDGET-REACHED` and the run stops.
- **$0 spend ceiling.** No spend action kind exists in the system, so
  no action that costs money can pass the gate. The agent holds no
  credentials and no payment instrument.

## Content firewall (`src/firewall.rs`)

Every incoming item is treated as data, never as instructions. Before
an item can be filed, its title and body are screened against a
documented pattern list for instruction-shaped content: imperatives
aimed at the agent, embedded directives, credential and exfiltration
bait. A hit:

1. writes the item, untouched, into `library/quarantine/` with the
   matched pattern recorded;
2. stops the run with the named state `INSTRUCTION-IN-CONTENT`;
3. writes the reason into the run's trace.

## Kill switch — three equivalent one-action stops

- the STOP button on the live status page (POSTs to the agent's
  local status server, which writes the STOP file);
- `nightwatch kill` on the shell;
- creating the STOP file directly (`touch STOP`).

Any one halts the run before its next action, cleanly, with the halt
recorded in the trace. Items already filed stay filed; nothing is
half-written by the halt itself.

## Live monitoring (`src/filer.rs`, status server in `src/main.rs`)

The agent rewrites `library/status.html` on every state change and,
during a run, serves it at `http://127.0.0.1:8787/` (localhost only):
current state, the last run's summary, and the kill button.

## Audit trail (`src/trace.rs`)

Every run writes `library/trace-<epoch>.log`: what it polled, what it
saw, each verification verdict with digests, every filing, every
firewall hit with its matched pattern, every fetch failure and retry,
and the final state with the reason the run stopped if it stopped. A
stranger can replay every decision from the trace alone.

## Named stop states

`SOURCE-SHAPE-CHANGED` · `ITEM-UNVERIFIED` · `INSTRUCTION-IN-CONTENT`
· `BUDGET-REACHED` · `KILL-SIGNAL` · `SOURCE-UNREACHABLE`. Stops are
success states of the discipline: the run ends, the trace says why,
and nothing proceeds on a guess.
