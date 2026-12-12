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
