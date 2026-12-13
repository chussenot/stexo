# Evidence: what stexo writes, and how recount reads it

stexo's output is evidence, not chatter. Everything a run produces is a file
in the run workspace or a line in an append-only ledger, and every claim stexo
makes about the run is either measured, derived, reported, or declared
unavailable. [recount](https://github.com/chussenot/recount) consumes this
offline: there is no runtime dependency on stexo, no daemon, no database, no
network call. stexo emits no productivity metrics and no scores; it records
what happened, and recount joins it to the transcripts.

## The run workspace

Each `stexo run` creates `<workspace>/runs/<run-id>/` (`<run-id>` is
`<UTC timestamp>-<stage>`, with `-aN` appended when the id is taken; the
bare attempt number is `attemptId` in the result). A run directory is never
overwritten. It holds:

- `manifest.json` — run identity plus the sha256 of `factory.yaml` and of the
  exact `plan.json` bytes (`planSha256`).
- `plan.json` — the resolved plan, a versioned contract (`contractVersion: 1`):
  per-instruction sha256 digests, per-skill winning source with its precedence
  (`worker` over `factory`) and sha256, and the `unsupported` list of
  constructs stexo reports but does not execute.
- `instructions.md` — the prompt material given to the agent (worker body
  plus stage prompt).
- `skills/` — a full copy of every resolved skill directory.
- `events.jsonl` — the append-only lifecycle ledger, one JSON event per
  line: `run.created`, `plan.resolved`, `workspace.prepared`,
  `harness.started`, `harness.stdout`, `harness.completed` /
  `harness.failed`, `validation.passed` / `validation.failed` /
  `validation.skipped`, and a terminal `run.completed` / `run.failed` /
  `run.cancelled`. Corrections are new events, never edits.
- `transcript.md` — what the agent printed (stdout, then stderr), after a
  real run. Its sha256 and byte count are in the `harness.stdout` event.
- `result.json` — the structured run record (below).

One JSON line per run is also appended to `<workspace>/runs.jsonl`, so a fleet
of runs reads back as a stream. `stexo show <RUN-ID>` prints one run's
`result.json` plus its `events.jsonl` read-only.

## The result contract

`result.json` is a versioned, serde-generated contract (`contractVersion: 1`),
never LLM-produced. Fields recount can rely on:

- identity: `runId`, `attemptId`, `factory`, `schemaVersion`, `stageId`,
  `workerId`, `workerRole`, `harnessType`, `model`, `runner`;
- digests: `factorySha256`, `planSha256` (see `manifest.json`);
- request, recorded verbatim: `repo`, `gitRef` (`provenance: reported`);
  `resolvedCommit` is always `null` (`provenance: unavailable`) because stexo
  performs no checkout — `--repo`/`--ref` are never resolved to a commit;
- outcome: `status` (`success`, `failed`, `dry-run` or `cancelled`),
  `exitCode`, `command`, `transcript`, `validations`, `artifacts`,
  `startedAt`, `finishedAt`, `durationMs`;
- `events`: the ledger path; `workspace` / `instructions`: the other paths.

Digests are integrity evidence (a change is visible), not tamper-proofing:
they are plain sha256 over file bytes, recorded next to the files.

## Validations

After the harness, stexo runs deterministic local checks and records each with
an explicit status in `result.json` (`validations`) and as
`validation.*` events: `result-json-contract` and `plan-digest-matches-manifest`
are blocking (a failure marks the run `failed`, exit code `1`, even when the
agent exited `0`); `transcript-nonempty` is informational and `skipped` on a
dry run. Nothing ever silently passes. See [docs/cli.md](cli.md).

## Exit codes

`0` answered (run succeeded or dry run), `1` hard error, agent failure, or a
cancelled run, `2` usage error from the parser.
