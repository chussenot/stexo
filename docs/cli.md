# stexo CLI reference

Every command accepts the global `--json` flag (except `completion`, whose
stdout is a shell program and ignores it). Exit codes: `0` answered, `1` hard
error, `2` usage error from the parser.

## Commands

### `stexo hello`

Print a greeting.

```
stexo hello [--name <NAME>] [--json]
```

- `--name <NAME>` — who to greet (default: `world`)
- `--json` — emit `{"greeting": ..., "name": ...}` instead of the digest

### `stexo completion`

Generate shell completions from the command tree. stdout is the shell
program alone.

```
stexo completion <SHELL>
```

- `<SHELL>` — one of `bash`, `zsh`, `fish`, `elvish`, `powershell`

### `stexo check`

Validate a factory definition and report what stexo does with it, without
resolving a stage or launching anything. Exit code `0` when the definition is
valid for stexo, `1` otherwise.

```
stexo check --factory <DIR> [--json]
```

- `--factory <DIR>` — directory containing `factory.yaml` (default: `.`)
- `--json` — emit `{"ok": ..., "errors": [...], "unsupported": [...]}` instead of the human digest

The human digest lists each validation error and each construct present in the
tree that stexo reports but does not execute (out-of-scope resource directories
such as `automations/`, stages with `gates`, nested scopes). Nothing is silently
dropped.

### `stexo resolve`

Resolve one Open Factory Spec blueprint stage into a readable execution plan:
the worker, its merged harness/runner configuration, the instructions
(worker body plus stage prompt), skills, repositories and secrets. Phase 1
of the adapter: no agent is launched.

```
stexo resolve --factory <DIR> --stage <NAME> [--json]
```

- `--factory <DIR>` — directory containing `factory.yaml` (default: `.`)
- `--stage <NAME>` — blueprint stage to resolve
- `--json` — emit the plan as JSON instead of the human digest

Before resolving, stexo validates the factory against the spec's invariants
and fails (exit `1`) on the ones it cannot honor: an unsupported
`schemaVersion`, a missing `repositories` or `workerDefaults`, a
`workerDefaults` declaring both or neither of `model`/`harness`, reserved or
slash-containing stage names, a worker count of foremen other than exactly
one, a `runner` with no matching `runners/<name>.yaml`, `spawnableBy` declared
alongside a blueprint, an unknown key anywhere in `factory.yaml` or a worker
frontmatter (`x-` extension keys excepted), or a stage declaring `gates` or
a nested scope. Prompt files are read only inside the factory root: a
`file:` reference that escapes the root (`..`, absolute path) or crosses a
symlink is rejected.

Everything else the definition declares that stexo does not execute (the
blueprint entry point `start`, stage transitions `to`, `mcpServers`,
`networkPolicy`, and similar) is not silently dropped: each is listed in the
plan's `unsupported` field, in both the human digest and the JSON.

The plan itself is a versioned contract (`contractVersion: 1`): it records the
factory root and the sha256 of `factory.yaml`, a sha256 per instruction, and
per skill the winning source path, its precedence (`worker` over `factory`) and
its sha256.

### `stexo run`

Execute one Open Factory Spec blueprint stage: resolve the stage into a plan,
prepare a run workspace, invoke the agent harness, and write a structured
result. Phase 2 of the adapter.

```
stexo run --factory <DIR> --stage <NAME> [--repo <OWNER/NAME>] [--ref <REF>] [--workspace <DIR>] [--dry-run] [--timeout <SECS>] [--json]
```

- `--factory <DIR>` — directory containing `factory.yaml` (default: `.`)
- `--stage <NAME>` — blueprint stage to execute
- `--repo <OWNER/NAME>` — target repository, recorded in the run result
- `--ref <REF>` — git ref (branch, tag or commit) the stage runs against
- `--workspace <DIR>` — workspace base; the run lives in `<DIR>/runs/<run-id>` (default: `<factory>/.stexo`)
- `--dry-run` — prepare the workspace and print the agent command without spawning it; the result status is `dry-run`
- `--timeout <SECS>` — kill the agent after this many seconds; the run is recorded as `cancelled` with a `harness.failed` event carrying `reason: "timeout"` and a terminal `run.cancelled` event (exit code `1`). No timeout by default, and stexo never retries a run on its own
- `--json` — emit the run result as JSON instead of the human digest

The run workspace `<workspace>/runs/<run-id>/` holds `manifest.json` (run
identity plus the factory and plan sha256 digests), `plan.json` (the resolved
plan, contract version 1: every instruction and skill carries a sha256
digest, and skills record which scope won), `instructions.md` (worker body
plus stage prompt), `skills/` (a full copy of every skill directory the plan
resolved), `events.jsonl` (the append-only lifecycle ledger: run.created,
plan.resolved, workspace.prepared, harness.started, harness.stdout,
harness.completed/failed, validation.passed/failed/skipped, run.completed/failed/cancelled), and after the agent ran,
`transcript.md` and `result.json`. One JSON line per run is also appended to
`<workspace>/runs.jsonl`, ledger-style, so a fleet of runs can be read back as
a stream.

`result.json` is a versioned, serde-generated contract (`contractVersion: 1`),
never LLM-produced. Besides the run identity and outcome it carries
`factorySha256` and `planSha256`, the `events` ledger path, the `validations`
list (filled by the validations pass below), an empty `artifacts` list,
`resolvedCommit: null`, and a `provenance` object marking `repo` and `gitRef`
as `reported` (recorded verbatim from the command line) and `resolvedCommit` as
`unavailable` (stexo performs no checkout).

After the harness, stexo validates the finished workspace deterministically
and records every check in `result.json`'s `validations` and as a
`validation.passed` / `validation.failed` / `validation.skipped` event. Each
check has an explicit status; nothing ever silently passes. Today's checks:
`result-json-contract` (blocking: `result.json` parses as `contractVersion: 1`),
`plan-digest-matches-manifest` (blocking: the sha256 of the `plan.json` bytes
equals the manifest's `planSha256`), and `transcript-nonempty`
(informational, `skipped` on a dry run). A blocking failure marks the run
`failed` (exit code `1`) even when the agent itself exited `0`: broken
evidence is not a success.

A run directory is never overwritten: the run id is
`<UTC timestamp>-<stage>`, and if that directory already exists the next
attempt lands in `<run-id>-a2`, `-a3`, ... with the attempt number recorded
as `attemptId` in `result.json` and `runs.jsonl`.

The agent command follows the plan's harness type. `claude-code` runs the
`claude` binary in print mode, with the plan's model, the run's
`instructions.md` as appended system prompt, and the run prompt as argument.
A `model` without an explicit `harness.type` resolves to the default harness
(`claude-code`). Set `STEXO_HARNESS_BIN` to point at another `claude` build.
The exit code is `0` when the run succeeds (or is a dry run), `1` on a hard
error, when the agent exits non-zero, or when the run is cancelled by `--timeout`.

`--repo` and `--ref` are recorded verbatim in the result: stexo does not check
out repositories, so there is no resolved commit to report, and the result
says so by carrying only the requested values.

### `stexo show`

Read back one run's `result.json` and its `events.jsonl` ledger from the
workspace. Read-only: nothing is re-resolved or re-executed.

```
stexo show <RUN-ID> [--factory <DIR>] [--workspace <DIR>] [--json]
```

- `<RUN-ID>` — the run directory name under `<workspace>/runs/`
- `--factory <DIR>` — directory containing `factory.yaml`; the workspace base defaults to `<factory>/.stexo` (default: `.`)
- `--workspace <DIR>` — workspace base; overrides `<factory>/.stexo`
- `--json` — emit `{"result": ..., "events": [...]}` instead of the human digest

Exit code `1` when no run with that id exists under the workspace.
