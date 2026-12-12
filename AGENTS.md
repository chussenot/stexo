# AGENTS.md

Agents working in this repository coordinate through
[pact](https://github.com/chussenot/pact): lease a path before editing it, take
the merge mutex before merging, and leave `pact log` / `pact msg` as the record.
Run `pact init` once to write the managed protocol block into this file; keep
the block intact and edit around it.

`recount` reads this repo's `.pact/events.jsonl` to answer audit findings with
the agent's own transcript (`recount friction --repo .`).

The toolchain and tasks come from mise (`mise install`, `mise run check`); the
release from cocogitto (`cog bump`). See README.md.
