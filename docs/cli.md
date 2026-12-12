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

### `stexo run`

Execute one Open Factory Spec blueprint stage: resolve the stage into a plan,
prepare a run workspace, invoke the agent harness, and write a structured
result. Phase 2 of the adapter.

```
stexo run --factory <DIR> --stage <NAME> [--repo <OWNER/NAME>] [--ref <REF>] [--workspace <DIR>] [--dry-run] [--json]
```

- `--factory <DIR>` — directory containing `factory.yaml` (default: `.`)
- `--stage <NAME>` — blueprint stage to execute
- `--repo <OWNER/NAME>` — target repository, recorded in the run result
- `--ref <REF>` — git ref (branch, tag or commit) the stage runs against
- `--workspace <DIR>` — workspace base; the run lives in `<DIR>/runs/<run-id>` (default: `<factory>/.stexo`)
- `--dry-run` — prepare the workspace and print the agent command without spawning it; the result status is `dry-run`
- `--json` — emit the run result as JSON instead of the human digest

The run workspace `<workspace>/runs/<run-id>/` holds `plan.json` (the resolved
plan), `instructions.md` (worker body plus stage prompt), `skills/` (a copy of
every skill the plan lists), and after the agent ran, `transcript.md` and
`result.json`. One JSON line per run is also appended to
`<workspace>/runs.jsonl`, ledger-style, so a fleet of runs can be read back as
a stream.

The agent command follows the plan's harness type. `claude-code` runs the
`claude` binary in print mode, with the plan's model, the run's
`instructions.md` as appended system prompt, and the run prompt as argument.
Set `STEXO_HARNESS_BIN` to point at another `claude` build. The exit code is
`0` when the run succeeds (or is a dry run), `1` on a hard error or when the
agent exits non-zero.
