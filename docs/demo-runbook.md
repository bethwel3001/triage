# Demo Runbook

This guide shows how to install Triage CLI, send a synthetic error to Sentry, create a matching local error log, and solve the issue from the terminal.

## What You Need

- Rust and Cargo installed.
- A Sentry project.
- A Sentry auth token with issue read access.
- A Sentry DSN for sending the demo event.
- At least one AI key in `.env`.

## Run Without Installing

You do not need to install anything globally while developing or demoing from this repository.

Use the local launcher:

```bash
./triage
./triage doctor
./triage analyze --file demo-error.log
./triage fix --file demo-error.log
```

The launcher uses `target/debug/triage` if it already exists. If it does not exist yet, it automatically falls back to `cargo run`.

This is the simplest demo path because it avoids shell `PATH` setup.

The plain `./triage` command shows a welcome screen and short command menu. Use this during demos when you do not want to memorize the command list.

## Install Locally

From the repository root:

```bash
cargo build
./triage doctor
```

Run the binary through Cargo:

```bash
cargo run -- analyze --file demo-error.log
```

Install it as a local command:

```bash
cargo install --path .
```

After installation, this should work:

```bash
triage doctor
```

If `triage` is still not found, add Cargo's bin directory to your shell path:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

For a permanent setup, add that line to your shell profile, such as `~/.bashrc` or `~/.zshrc`.

## Configure Sentry

In `triage.toml`, set your Sentry organization and project slugs:

```toml
[sentry]
base_url = "https://sentry.io"
org = "your-org-slug"
project = "your-project-slug"
```

In `.env`, set:

```bash
SENTRY_AUTH_TOKEN=your-read-token
SENTRY_BASE_URL=https://sentry.io
```

The auth token is used by Triage CLI to search existing issues. The DSN is used only by the demo helper to send a synthetic event into your Sentry project.

## Get Your Sentry DSN

In Sentry:

1. Open your project.
2. Go to `Project Settings`.
3. Open `Client Keys` or `DSN`.
4. Copy the DSN. It usually looks like this:

```text
https://publicKey@o123456.ingest.sentry.io/1234567
```

Keep the DSN out of committed files. Use an environment variable when running the demo.

## Send a Demo Error to Sentry

Run:

```bash
export SENTRY_DSN="https://publicKey@o123456.ingest.sentry.io/1234567"
python3 scripts/send_sentry_demo_event.py --dsn "$SENTRY_DSN"
```

The script does two things:

- Sends a synthetic `TriageDemoError` event to your Sentry project.
- Writes a matching local `demo-error.log`.

Expected output:

```text
Sent Sentry demo event <event-id> with HTTP 200.
Wrote local log to demo-error.log.
```

If your Sentry organization uses a regional ingest domain, use the exact DSN from Sentry. For example, EU projects often use an ingest host that contains the regional domain.

## Confirm the Error in Sentry

In the Sentry dashboard:

1. Open your project.
2. Go to `Issues`.
3. Search for `TriageDemoError`.
4. Open the issue and confirm the event was received.

The issue may take a short moment to appear.

## Analyze the Local Error

Use Cargo:

```bash
cargo run -- analyze --file demo-error.log
```

Or, if installed:

```bash
triage analyze --file demo-error.log
```

Or without installing:

```bash
./triage analyze --file demo-error.log
```

This checks that the parser can read the local error, show stack frames, print the source file path, mark the likely failing line, show two lines before and after, check Sentry correlation, explain what the result means, and recommend the next terminal command.

## Generate a Fix Proposal

Preview only:

```bash
./triage fix --file demo-error.log
```

Installed command:

```bash
triage fix --file demo-error.log
```

Triage CLI will:

1. Parse the local error.
2. Read source snippets around stack frames.
3. Search Sentry for related issues.
4. Send local and Sentry context to the AI provider.
5. Print an explanation and patch proposal.
6. Validate the patch before applying it.

## Apply and Verify

Apply after confirmation:

```bash
cargo run -- fix --file demo-error.log --apply
```

Apply and run the configured verification command:

```bash
cargo run -- fix --file demo-error.log --apply --verify
```

Apply, verify, and commit:

```bash
cargo run -- fix --file demo-error.log --apply --verify --commit
```

Skip the confirmation prompt only for scripted demos:

```bash
cargo run -- fix --file demo-error.log --apply --verify --yes
```

## Test Files

Use `demo-error.log` as the primary local demo input. You can create additional logs manually:

```bash
cat > error.log <<'LOG'
RuntimeError: failed to parse request
  File "src/parser/stacktrace.rs", line 24, in parse_error
error: failed to parse request
LOG
```

Then run:

```bash
cargo run -- analyze --file error.log
cargo run -- fix --file error.log
```

## Project Tests

Run formatting checks:

```bash
cargo fmt --check
```

Run unit tests:

```bash
cargo test
```

Run compile checks:

```bash
cargo check
```

Build the release binary:

```bash
cargo build --release
```

The release binary will be at:

```text
target/release/triage
```

## Publish Options

For a hackathon demo or internal tool, local install is enough:

```bash
cargo install --path .
```

For a GitHub release:

1. Build with `cargo build --release`.
2. Create a release tag, such as `v0.1.0`.
3. Upload `target/release/triage`.
4. Include the README, technical guide, and this runbook in the release notes.

For crates.io publishing:

1. Confirm package metadata in `Cargo.toml`.
2. Run `cargo package`.
3. Run `cargo publish --dry-run`.
4. Publish with `cargo publish`.

Only publish to crates.io after checking that no secrets, local logs, or generated demo files are included.

## Troubleshooting

`triage: command not found`

Run through Cargo or install locally:

```bash
cargo run -- doctor
cargo install --path .
```

`Sentry correlation will be skipped`

Set `sentry.org` and `sentry.project` in `triage.toml`, and make sure `SENTRY_AUTH_TOKEN` exists in `.env`.

`Failed to send Sentry demo event`

Check that `SENTRY_DSN` is copied from the correct Sentry project. If your org uses a regional ingest host, use the regional DSN exactly as shown in Sentry.

`No AI provider produced a fix`

Check `OPENAI_API_KEYS`, `OPENAI_API_KEY`, or `GEMINI_API_KEY` in `.env`.

## References

- [Sentry Help Center: send errors without an SDK](https://sentry.zendesk.com/hc/en-us/articles/31025762605595-Can-I-send-errors-to-Sentry-without-using-an-SDK)
- [Sentry Help Center: regional envelope ingest endpoints](https://sentry.zendesk.com/hc/en-us/articles/47024658837915-Why-Am-I-Getting-a-403-event-submission-rejected-with-reason-ProjectId-When-Using-the-Envelope-Endpoint)
