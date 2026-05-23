# Triage CLI

From error to fix without leaving your terminal.

Triage CLI is a Rust-powered terminal orchestrator for the local debug loop. It reads or watches logs, extracts stack traces, gathers nearby source context, optionally correlates with Sentry, asks an AI provider for a constrained patch, validates the diff, and can apply, verify, and commit the result.

## Why It Exists

Developers lose time jumping between terminals, editors, Sentry dashboards, AI chat tabs, GitHub, and test runners. Triage CLI keeps the loop terminal-native so failures can move from detection to verified fix with less context switching.

## Core Features

- Real-time log watching.
- Stack trace and source location extraction.
- Source snippets around failing lines.
- Optional Sentry issue correlation.
- OpenAI-compatible patch generation.
- Multi-key OpenAI fallback for rate limits and provider failures.
- Optional Gemini fallback.
- Unified diff validation before changing files.
- Confirmation before patch application.
- Optional verification command.
- Optional git commit after successful apply.

## Quick Start

```bash
cargo build
./triage
./triage doctor
./triage analyze --file error.log
./triage fix --file error.log
./triage fix --file error.log --apply --verify
```

The compiled binary is named `triage`:

```bash
cargo build --release
./target/release/triage doctor
```

You do not need to install the command globally during development. The repository includes a local `./triage` launcher that runs the built binary when available and falls back to Cargo when needed.

Running `./triage` with no command opens a welcome screen with the most useful commands, so users do not need to memorize the workflow.

## Configuration

Copy `.env.example` to `.env` and fill in your providers:

```bash
SENTRY_AUTH_TOKEN=
SENTRY_BASE_URL=https://sentry.io
SENTRY_ORG=
SENTRY_PROJECT=
OPENAI_API_KEYS=sk-primary,sk-backup
OPENAI_BASE_URL=https://api.openai.com/v1
OPENAI_MODEL=gpt-4.1-mini
GEMINI_API_KEY=
GEMINI_MODEL=gemini-1.5-flash
```

Project behavior lives in `triage.toml`:

```toml
[project]
root = "."
verify_command = "cargo test"

[sentry]
base_url = "https://sentry.io"
org = ""
project = ""

[patch]
require_confirmation = true
auto_commit = false
```

## AI Fallback Behavior

Triage CLI tries AI credentials in this order:

1. Keys in `OPENAI_API_KEYS`, comma-separated.
2. `OPENAI_API_KEY`, if present.
3. Bare `sk-...` lines in `.env`, for compatibility with early setup files.
4. Gemini through `GEMINI_API_KEY`.

Provider failures are summarized without printing secrets. Rate limits, server errors, and unauthorized OpenAI responses automatically move to the next configured key.

## Commands

```bash
triage doctor
triage analyze --file error.log
cat error.log | triage analyze
triage watch --file app.log
triage fix --file error.log
triage fix --file error.log --apply --verify
triage fix --file error.log --apply --verify --commit --yes
```

## Safety Model

Triage CLI does not apply AI output directly. It requires a unified diff, validates the diff with `git apply --check`, prints the patch, and asks for confirmation unless `--yes` is provided. Verification and commits are opt-in.

## Documentation

- [Technical Guide](docs/technical-guide.md)
- [Demo Runbook](docs/demo-runbook.md)
- [Pitch Deck](docs/pitch-deck.md)

## Development

```bash
cargo fmt
cargo test
cargo build
```

## Suggested Demo

1. Prepare a small repository with one failing test.
2. Run the test and save output to `error.log`.
3. Run `./triage analyze --file error.log` to see the failing file, marked line, and two-line context window.
4. Run `./triage fix --file error.log`.
5. Review the explanation and patch.
6. Run `./triage fix --file error.log --apply --verify`.
7. Show the passing verification and optional git commit.
