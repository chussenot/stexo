# stexo

stexo is a small Rust CLI: an execution adapter for
[Open Factory Spec](https://github.com/warpdotdev/open-factory-spec) stages.
It takes one factory stage, resolves its worker configuration, prepares an
execution workspace, invokes an agent, and returns a structured result that
[recount](https://github.com/chussenot/recount) can read back. It does not pilot
the whole factory; it executes one unit of work.

This repository is scaffolded with the same harness as
[pact](https://github.com/chussenot/pact) and recount: mise for the toolchain
and the companion tools, cocogitto for conventional commits and releases, mbx
(mr boxington) as the cargo build cache, and GitHub Actions for CI and
per-platform release binaries.

## Tools

`mise install` in this repository installs:

| tool | source | version |
|---|---|---|
| rust | mise registry | latest |
| pact | `github:chussenot/pact` release tarball | 0.24.0 |
| recount | `github:chussenot/recount` release tarball | 0.9.0 |
| mbx (mr-boxington) | mise registry | 1.28.0 |
| cocogitto (cog) | crates.io via mise | 7.0.0 |

`pact` coordinates coding agents working on this repo (leases, messages, merge
mutex, audit); `recount` joins pact's ledger to agent transcripts. Both install
as prebuilt binaries from their GitHub releases, so no Rust toolchain is needed
for them.

## Build and test

```bash
mise install        # the tools above plus rust
mise run build      # cargo build (through mbx)
mise run test       # cargo test
mise run check      # the full CI gate locally: fmt, clippy, test, line length, docs
```

## CLI

See [docs/cli.md](docs/cli.md). Quick look:

```bash
stexo check --factory .                                 # validate the factory, report unsupported constructs
stexo resolve --factory . --stage implement            # OFS phase 1: plan, no agent
stexo run --factory . --stage implement --dry-run      # OFS phase 2: workspace + agent command
stexo show <run-id> --factory .                        # read back a run's result + event ledger
stexo hello --name stexo
stexo completion bash > "$HOME/.local/share/bash-completion/completions/stexo"
```

## Evidence

Every run leaves a recount-readable workspace and an append-only event
ledger; `result.json` is a versioned contract, never LLM-produced. See
[docs/evidence.md](docs/evidence.md).

## Cutting a release

Commits are conventional; `cog check` enforces it on pull requests. To release:

```bash
cog bump --auto   # or --patch / --minor / --major
git push origin main --tags
```

The tag push triggers `.github/workflows/release.yml`, which checks the tag,
builds one tarball per target, smoke-tests each binary, writes `SHA256SUMS`,
attests build provenance and creates the GitHub release. Before the first
tag, commit the `Cargo.lock` that a local `mise run build` generates: the
release builds `--locked` and the integrity job checks the lockfile against the
tag.

Prebuilt binaries, once a release exists, install with:

```bash
mise use -g github:chussenot/stexo@latest
```
