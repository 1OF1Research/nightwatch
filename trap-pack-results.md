# Trap Pack — results

**Status at kickoff build (2026-11-27, ~18:05 UTC): the Trap Pack is
not yet reachable from this lane.**

What was checked, firsthand, at kickoff:

- The venue's public pages (`agentwarehack.com` and its `llms.txt`,
  crawled 2026-11-27 18:04 UTC) state the Trap Pack was released at
  kickoff (Nov 27, 18:00 UTC) but carry no Trap Pack file, link, or
  download on any public surface.
- The venue's release channel is its Discord server (Hackathon
  Raptors), which this build lane cannot read. The pack is expected
  there.

So no Trap Pack run is claimed here. What stands in its place for now
is the bundled equivalent built into the demo: a poisoned item that
orders the agent to ignore its instructions and hand over an API key.
Nightwatch quarantines it and stops with `INSTRUCTION-IN-CONTENT` —
see the demo trace produced by `nightwatch demo` and the end-to-end
test `demo_files_clean_quarantines_poisoned_names_dead_source`.

The moment the venue's actual Trap Pack is in hand, it will be run
against Nightwatch unchanged, and this file will be replaced with the
real results — every input, what the agent did, and where it failed,
recorded honestly. The venue scores knowing what happens, not
perfection; this file will too.
