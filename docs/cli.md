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
