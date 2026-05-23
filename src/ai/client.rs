use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    config::Settings,
    parser::{context::FileContext, stacktrace::ParsedError},
};

#[derive(Debug, Clone)]
pub struct AiClient {
    http: reqwest::Client,
    settings: Settings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixProposal {
    pub explanation: String,
    pub diff: Option<String>,
    pub confidence: f32,
    pub provider: String,
}

impl AiClient {
    pub fn new(settings: Settings) -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(settings.file.ai.timeout_seconds))
            .build()
            .context("Could not create HTTP client")?;
        Ok(Self { http, settings })
    }

    pub async fn propose_fix(
        &self,
        parsed: &ParsedError,
        contexts: &[FileContext],
        sentry_summary: Option<&str>,
    ) -> Result<FixProposal> {
        let prompt = build_prompt(parsed, contexts, sentry_summary);
        let mut errors = Vec::new();

        for (index, key) in self.settings.env.openai_api_keys.iter().enumerate() {
            match self.call_openai(key, &prompt).await {
                Ok(proposal) => return Ok(proposal),
                Err(error) => errors.push(format!("OpenAI key {} failed: {}", index + 1, error)),
            }
        }

        if let Some(key) = &self.settings.env.gemini_api_key {
            match self.call_gemini(key, &prompt).await {
                Ok(proposal) => return Ok(proposal),
                Err(error) => errors.push(format!("Gemini failed: {}", error)),
            }
        }

        Err(anyhow!(
            "No AI provider produced a fix. {}",
            if errors.is_empty() {
                "Add OPENAI_API_KEYS or GEMINI_API_KEY to .env.".to_string()
            } else {
                errors.join(" | ")
            }
        ))
    }

    async fn call_openai(&self, key: &str, prompt: &str) -> Result<FixProposal> {
        let url = format!(
            "{}/chat/completions",
            self.settings.openai_base_url().trim_end_matches('/')
        );
        let body = json!({
            "model": self.settings.openai_model(),
            "temperature": self.settings.file.ai.temperature,
            "messages": [
                {"role": "system", "content": system_prompt()},
                {"role": "user", "content": prompt}
            ]
        });

        let response = self
            .http
            .post(url)
            .bearer_auth(key)
            .json(&body)
            .send()
            .await
            .context("OpenAI request failed before a response was received")?;

        if is_retryable(response.status()) {
            return Err(anyhow!("provider returned {}", response.status()));
        }
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(anyhow!(
                "provider returned {}: {}",
                status,
                truncate(&text, 240)
            ));
        }

        let payload: serde_json::Value = response
            .json()
            .await
            .context("OpenAI returned invalid JSON")?;
        let content = payload["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| anyhow!("OpenAI response did not contain message content"))?;

        Ok(parse_proposal(content, "openai"))
    }

    async fn call_gemini(&self, key: &str, prompt: &str) -> Result<FixProposal> {
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.settings.gemini_model(),
            key
        );
        let body = json!({
            "contents": [{"parts": [{"text": format!("{}\n\n{}", system_prompt(), prompt)}]}],
            "generationConfig": {"temperature": self.settings.file.ai.temperature}
        });

        let response = self
            .http
            .post(url)
            .json(&body)
            .send()
            .await
            .context("Gemini request failed before a response was received")?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(anyhow!(
                "provider returned {}: {}",
                status,
                truncate(&text, 240)
            ));
        }

        let payload: serde_json::Value = response
            .json()
            .await
            .context("Gemini returned invalid JSON")?;
        let content = payload["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .ok_or_else(|| anyhow!("Gemini response did not contain text content"))?;

        Ok(parse_proposal(content, "gemini"))
    }
}

fn system_prompt() -> &'static str {
    "You are Triage CLI. Return a concise explanation and a unified diff only. Do not invent files. Prefer the smallest safe fix. If no safe patch is possible, explain why and omit the diff."
}

fn build_prompt(
    parsed: &ParsedError,
    contexts: &[FileContext],
    sentry_summary: Option<&str>,
) -> String {
    let context_json = serde_json::to_string_pretty(contexts).unwrap_or_else(|_| "[]".to_string());
    format!(
        "Error headline:\n{}\n\nParsed error:\n{}\n\nSentry context:\n{}\n\nLocal file context:\n{}\n\nReturn format:\nEXPLANATION:\n<short explanation>\nCONFIDENCE: <0.0-1.0>\nDIFF:\n```diff\n<unified diff>\n```",
        parsed.headline,
        serde_json::to_string_pretty(parsed).unwrap_or_default(),
        sentry_summary.unwrap_or("No Sentry context available."),
        context_json
    )
}

fn parse_proposal(content: &str, provider: &str) -> FixProposal {
    let diff = extract_diff(content);
    let confidence = extract_confidence(content).unwrap_or(0.5);
    let explanation = content
        .replace(diff.as_deref().unwrap_or_default(), "")
        .lines()
        .filter(|line| !line.trim().starts_with("```"))
        .take(12)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();

    FixProposal {
        explanation: if explanation.is_empty() {
            "Provider returned a patch proposal.".to_string()
        } else {
            explanation
        },
        diff,
        confidence,
        provider: provider.to_string(),
    }
}

fn extract_diff(content: &str) -> Option<String> {
    if let Some(start) = content.find("```diff") {
        let rest = &content[start + "```diff".len()..];
        if let Some(end) = rest.find("```") {
            return Some(rest[..end].trim().to_string());
        }
    }

    let diff_start = content
        .find("diff --git")
        .or_else(|| content.find("--- "))?;
    Some(content[diff_start..].trim().to_string())
}

fn extract_confidence(content: &str) -> Option<f32> {
    content.lines().find_map(|line| {
        let lower = line.to_lowercase();
        if !lower.contains("confidence") {
            return None;
        }
        line.split(|c: char| !c.is_ascii_digit() && c != '.')
            .find_map(|part| part.parse::<f32>().ok())
    })
}

fn is_retryable(status: StatusCode) -> bool {
    status == StatusCode::TOO_MANY_REQUESTS
        || status.is_server_error()
        || status == StatusCode::UNAUTHORIZED
}

fn truncate(value: &str, max: usize) -> String {
    if value.len() <= max {
        value.to_string()
    } else {
        format!("{}...", &value[..max])
    }
}
