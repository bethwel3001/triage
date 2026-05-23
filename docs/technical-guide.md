# Triage CLI Technical Guide

## Overview

Triage CLI is a Rust command-line tool for turning local failures into safe fix proposals. It watches or reads error output, extracts stack frames, resolves local source context, optionally correlates with Sentry, asks an AI provider for a unified diff, validates the patch, and can apply, verify, and commit the result.

## Commands

```bash
./triage
triage doctor
triage analyze --file error.log
cat error.log | triage analyze
triage watch --file app.log
triage fix --file error.log
triage fix --file error.log --apply --verify
triage fix --file error.log --apply --verify --commit --yes
```

During local development, prefer the repository launcher:

```bash
./triage analyze --file error.log
./triage fix --file error.log
```

The launcher avoids global installation and falls back to Cargo when the binary has not been built yet.

## Configuration

Runtime configuration is loaded from `triage.toml`, environment variables, and `.env`.

Recommended `.env` format:

```bash
SENTRY_AUTH_TOKEN=
SENTRY_BASE_URL=https://sentry.io
OPENAI_API_KEYS=sk-primary,sk-backup
OPENAI_BASE_URL=https://api.openai.com/v1
OPENAI_MODEL=gpt-4.1-mini
GEMINI_API_KEY=
GEMINI_MODEL=gemini-1.5-flash
```

The loader also accepts bare `sk-...` lines for compatibility with early hackathon setup files. Prefer `OPENAI_API_KEYS` for maintainability.

## AI Fallback

The AI client tries providers in this order:

1. Each OpenAI key from `OPENAI_API_KEYS`.
2. `OPENAI_API_KEY`, if set.
3. Bare `sk-...` lines found in `.env`.
4. Gemini via `GEMINI_API_KEY`.

Failures are collected and reported without printing secret values. Retryable OpenAI statuses such as rate limits, server errors, and unauthorized responses move automatically to the next key.

## Sentry Integration

Sentry is optional. If `SENTRY_AUTH_TOKEN`, `sentry.org`, and `sentry.project` are configured, Triage CLI searches related issues and passes a short summary to the AI prompt. If Sentry is missing or unavailable, the workflow continues with local stack trace and source context.

For an end-to-end dashboard demo, see [Demo Runbook](demo-runbook.md). It includes steps to send a synthetic error to Sentry, generate a matching local error log, and solve it from the terminal.

## Patch Safety

Patch application follows a conservative sequence:

1. Require a unified diff.
2. Validate with `git apply --check`.
3. Print the diff for review.
4. Ask for confirmation unless `--yes` is provided.
5. Apply with `git apply`.
6. Run `verify_command` when `--verify` is provided.
7. Commit only when `--commit` or `patch.auto_commit` is enabled.

## Error Handling

User-facing errors are written in plain language and include the failing step. Recoverable integrations, such as Sentry correlation, warn and continue. File-changing operations stop on validation errors before modifying the workspace.

The `analyze` command is intentionally human-facing. It prints the likely file path, marked line, two lines before and after the frame, a short explanation, Sentry correlation status, and the next command to run.

## Development

Build:

```bash
cargo build
```

Run tests:

```bash
cargo test
```

Format:

```bash
cargo fmt
```

## Repository Layout

```text
src/main.rs              CLI entrypoint and command routing
src/config.rs            TOML, environment, and .env loading
src/watcher/log_tail.rs  File tailing for watch mode
src/parser/              Error parsing and source context resolution
src/sentry/client.rs     Sentry REST integration
src/ai/client.rs         OpenAI and Gemini fallback client
src/patcher/             Diff validation, apply, verify, and commit
src/workflow/engine.rs   End-to-end command workflows
src/ui/output.rs         Friendly terminal output helpers
```
