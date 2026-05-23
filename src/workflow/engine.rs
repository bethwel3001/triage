use std::{
    io::{self, Read},
    path::PathBuf,
};

use anyhow::{anyhow, Context, Result};
use dialoguer::Confirm;

use crate::{
    ai::client::AiClient,
    config::Settings,
    parser::{context::resolve_context, stacktrace::parse_error},
    patcher::apply::{apply_patch, check_patch, commit_all, run_verify},
    sentry::client::SentryClient,
    ui::output,
    watcher::log_tail::tail_file,
};

#[derive(Debug, Clone)]
pub struct Engine {
    settings: Settings,
}

#[derive(Debug, Clone)]
pub struct AnalyzeInput {
    file: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct FixOptions {
    pub apply: bool,
    pub verify: bool,
    pub commit: bool,
    pub assume_yes: bool,
}

impl AnalyzeInput {
    pub fn from_optional_file(file: Option<PathBuf>) -> Self {
        Self { file }
    }
}

impl Engine {
    pub fn new(settings: Settings) -> Self {
        Self { settings }
    }

    pub fn welcome(&self) {
        output::banner();
        println!("From error to fix without leaving your terminal.\n");
        println!("Start here:");
        println!("  ./triage doctor                    Check config, AI keys, and Sentry setup");
        println!("  ./triage analyze --file error.log  Show the failing file, line, and context");
        println!("  ./triage fix --file error.log      Preview an AI-generated patch");
        println!("  ./triage fix --file error.log --apply --verify");
        println!("                                      Apply after review and run verification");
        println!("  ./triage watch --file app.log      Watch a log file for new errors\n");
        println!("Useful no-install demo flow:");
        println!("  cargo test 2>&1 | tee error.log");
        println!("  ./triage analyze --file error.log");
        println!("  ./triage fix --file error.log\n");
        println!("Run `./triage help` or `./triage help <command>` for full options.");
    }

    pub async fn doctor(&self) -> Result<()> {
        output::section("Triage CLI Doctor");
        output::success("Configuration loaded.");
        output::info(format!("Project: {}", self.settings.file.project.name));
        output::info(format!("Project root: {}", self.settings.file.project.root));
        output::info(format!(
            "Preferred AI provider: {}",
            self.settings.file.ai.provider
        ));
        output::info(format!(
            "OpenAI keys available: {}",
            self.settings.env.openai_api_keys.len()
        ));
        if self.settings.env.gemini_api_key.is_some() {
            output::success("Gemini fallback configured.");
        } else {
            output::warn("Gemini fallback is not configured.");
        }
        if self.settings.env.sentry_auth_token.is_some() {
            output::success("Sentry token configured.");
        } else {
            output::warn("Sentry token is not configured; local-only triage will still work.");
        }
        if self.settings.file.sentry.org.is_empty() || self.settings.file.sentry.project.is_empty()
        {
            output::warn(
                "Sentry org/project are empty in triage.toml; Sentry correlation will be skipped.",
            );
        }
        Ok(())
    }

    pub async fn analyze(&self, input: AnalyzeInput) -> Result<()> {
        let raw = read_input(input)?;
        let parsed =
            parse_error(&raw).ok_or_else(|| anyhow!("No error-like content was found."))?;
        let root = PathBuf::from(&self.settings.file.project.root);
        let contexts = resolve_context(&root, &parsed.frames, 2);

        output::section("Detected Error");
        output::info(&parsed.headline);
        if let Some(kind) = &parsed.error_type {
            output::info(format!("Type: {}", kind));
        }

        output::section("Stack Frames");
        if parsed.frames.is_empty() {
            output::warn("No file:line stack frames were found in this log.");
        } else {
            for (index, frame) in parsed.frames.iter().take(10).enumerate() {
                let line = frame
                    .line
                    .map(|value| value.to_string())
                    .unwrap_or_else(|| "?".to_string());
                let column = frame
                    .column
                    .map(|value| format!(":{}", value))
                    .unwrap_or_default();
                let symbol = frame
                    .symbol
                    .as_ref()
                    .map(|value| format!(" in {}", value))
                    .unwrap_or_default();
                println!(
                    "{:>2}. {}:{}{}{}",
                    index + 1,
                    frame.file,
                    line,
                    column,
                    symbol
                );
            }
        }

        output::section("Likely Fault Location");
        if contexts.is_empty() {
            output::warn(
                "No readable source snippets were found. Check project.root in triage.toml.",
            );
        } else {
            for (index, context) in contexts.iter().take(3).enumerate() {
                if index > 0 {
                    println!();
                }
                println!("File: {}", context.absolute_path);
                if let Some(line) = context.target_line {
                    println!("Line: {}", line);
                }
                println!(
                    "Window: {}:{}-{}\n{}",
                    context.file, context.start_line, context.end_line, context.snippet
                );
            }
        }

        output::section("What This Means");
        explain_error(&parsed, contexts.is_empty());

        output::section("Sentry Correlation");
        let sentry = SentryClient::new(self.settings.clone());
        match sentry.correlate(&parsed).await {
            Ok(Some(summary)) => println!("{}", summary),
            Ok(None) => output::warn(
                "Skipped. Set sentry.org, sentry.project, and SENTRY_AUTH_TOKEN to search Sentry.",
            ),
            Err(error) => output::warn(format!("Sentry lookup failed: {}", error)),
        }

        output::section("Next Step");
        if contexts.is_empty() {
            output::info("Fix the log source path or project.root, then rerun analyze.");
        }
        output::info("Preview a patch: ./triage fix --file <log-file>");
        output::info("Apply after review: ./triage fix --file <log-file> --apply --verify");
        Ok(())
    }

    pub async fn watch(&self, file: PathBuf) -> Result<()> {
        output::info(format!("Watching {}", file.display()));
        let mut rx = tail_file(file).await?;
        let mut buffer = String::new();
        while let Some(line) = rx.recv().await {
            buffer.push_str(&line);
            if line.to_lowercase().contains("error") || line.to_lowercase().contains("panic") {
                if let Some(parsed) = parse_error(&buffer) {
                    output::section("New Error");
                    output::info(parsed.headline);
                    buffer.clear();
                }
            }
            if buffer.len() > 32_000 {
                buffer.drain(..16_000);
            }
        }
        Ok(())
    }

    pub async fn fix(&self, input: AnalyzeInput, options: FixOptions) -> Result<()> {
        let raw = read_input(input)?;
        let parsed =
            parse_error(&raw).ok_or_else(|| anyhow!("No error-like content was found."))?;
        let root = PathBuf::from(&self.settings.file.project.root);
        let contexts = resolve_context(&root, &parsed.frames, 50);

        output::section("Gathering Context");
        output::info(&parsed.headline);
        output::info(format!("Resolved {} source snippet(s).", contexts.len()));

        let sentry = SentryClient::new(self.settings.clone());
        let sentry_summary = match sentry.correlate(&parsed).await {
            Ok(summary) => summary,
            Err(error) => {
                output::warn(format!("Sentry correlation failed: {}", error));
                None
            }
        };

        output::section("Generating Fix");
        let ai = AiClient::new(self.settings.clone())?;
        let proposal = ai
            .propose_fix(&parsed, &contexts, sentry_summary.as_deref())
            .await
            .context("AI fix generation failed")?;

        output::success(format!(
            "Received proposal from {} with confidence {:.2}.",
            proposal.provider, proposal.confidence
        ));
        println!("\n{}\n", proposal.explanation);

        let Some(diff) = proposal.diff else {
            output::warn("No patch was returned. Nothing was changed.");
            return Ok(());
        };

        check_patch(&root, &diff).context("Patch validation failed")?;
        output::success("Patch validated with git apply --check.");
        println!("{}", diff);

        if !options.apply {
            output::info("Run again with --apply to apply the patch.");
            return Ok(());
        }

        if self.settings.file.patch.require_confirmation && !options.assume_yes {
            let approved = Confirm::new()
                .with_prompt("Apply this patch?")
                .default(false)
                .interact()
                .context("Could not read confirmation")?;
            if !approved {
                output::warn("Patch was not applied.");
                return Ok(());
            }
        }

        apply_patch(&root, &diff)?;
        output::success("Patch applied.");

        if options.verify {
            if let Some(command) = &self.settings.file.project.verify_command {
                run_verify(&root, command)?;
                output::success("Verification passed.");
            } else {
                output::warn("No verify_command configured in triage.toml.");
            }
        }

        let should_commit = options.commit || self.settings.file.patch.auto_commit;
        if should_commit {
            commit_all(&root, "fix: apply triage cli patch")?;
            output::success("Changes committed.");
        }

        Ok(())
    }
}

fn explain_error(parsed: &crate::parser::stacktrace::ParsedError, missing_context: bool) {
    if missing_context {
        println!(
            "The log contains an error, but Triage CLI could not read the referenced source file. That usually means the stack trace path is relative to a different project root, or the file no longer exists."
        );
        return;
    }

    let kind = parsed
        .error_type
        .as_deref()
        .unwrap_or("error reported by the log");
    println!(
        "The log points to {} and the marked source line is the first place to inspect. The two lines above and below are shown so you can see the local code path without opening the file first.",
        kind
    );
    println!(
        "Use `fix` when you want Triage CLI to gather a wider context window, include Sentry evidence when configured, and ask AI for a validated patch."
    );
}

fn read_input(input: AnalyzeInput) -> Result<String> {
    if let Some(file) = input.file {
        std::fs::read_to_string(&file)
            .with_context(|| format!("Could not read log file {}", file.display()))
    } else {
        let mut raw = String::new();
        io::stdin()
            .read_to_string(&mut raw)
            .context("Could not read stdin")?;
        Ok(raw)
    }
}
