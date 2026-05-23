# Triage CLI Pitch Deck

## Slide 1: Triage CLI

Debug to fix without leaving the terminal.

Triage CLI watches failures, gathers local and Sentry context, asks AI for a constrained patch, previews the diff, applies it safely, verifies the result, and can commit the fix.

## Slide 2: The Problem

Modern debugging is fragmented across terminals, IDEs, Sentry dashboards, AI chats, GitHub, and test runners.

That context switching slows mean time to resolution, increases mistakes, and breaks developer flow during the highest-friction part of shipping software.

## Slide 3: The Solution

Triage CLI turns the debug loop into one terminal-native workflow:

- Watch logs or test output.
- Extract stack traces and source locations.
- Pull related Sentry issues when configured.
- Generate an AI patch using local code context.
- Validate and preview the unified diff.
- Apply, verify, and optionally commit.

## Slide 4: How It Works

Flow:

```text
Log or test output
  -> error parser
  -> source context resolver
  -> Sentry correlation
  -> AI patch generation
  -> diff validation
  -> apply and verify
  -> optional git commit
```

Core stack:

- Rust for fast, reliable CLI execution.
- Tokio and reqwest for async I/O and API calls.
- Sentry REST API for observability context.
- OpenAI-compatible API with multi-key fallback.
- Gemini fallback when OpenAI is unavailable.
- Git patch validation before file changes.

## Slide 5: Live Demo Flow

1. Run a failing test or broken app.
2. Pipe the error into `triage fix`.
3. Show extracted stack frames and file snippets.
4. Show Sentry correlation when configured.
5. Show AI-generated explanation and unified diff.
6. Apply the patch with confirmation.
7. Run verification.
8. Commit the passing fix.

## Slide 6: Why It Wins

Triage CLI connects Sentry observability, AI code generation, and terminal-first developer flow in one focused product.

It is demo-friendly, immediately useful, and built around a measurable pain: reducing the time and attention lost between seeing an error and landing a verified fix.

## Presenter Hook

What if your terminal fixed bugs before you opened a browser?
