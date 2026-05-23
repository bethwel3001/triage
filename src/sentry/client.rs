use anyhow::{Context, Result};
use serde::Deserialize;

use crate::{config::Settings, parser::stacktrace::ParsedError};

#[derive(Debug, Clone)]
pub struct SentryClient {
    http: reqwest::Client,
    settings: Settings,
}

#[derive(Debug, Deserialize)]
struct Issue {
    title: String,
    permalink: Option<String>,
    level: Option<String>,
    status: Option<String>,
}

impl SentryClient {
    pub fn new(settings: Settings) -> Self {
        Self {
            http: reqwest::Client::new(),
            settings,
        }
    }

    pub async fn correlate(&self, parsed: &ParsedError) -> Result<Option<String>> {
        let Some(token) = &self.settings.env.sentry_auth_token else {
            return Ok(None);
        };
        if self.settings.file.sentry.org.is_empty() || self.settings.file.sentry.project.is_empty()
        {
            return Ok(None);
        }

        let query = parsed
            .error_type
            .clone()
            .unwrap_or_else(|| parsed.headline.clone());
        let url = format!(
            "{}/api/0/projects/{}/{}/issues/",
            self.settings.sentry_base_url().trim_end_matches('/'),
            self.settings.file.sentry.org,
            self.settings.file.sentry.project
        );

        let response = self
            .http
            .get(url)
            .bearer_auth(token)
            .query(&[("query", query.as_str()), ("limit", "3")])
            .send()
            .await
            .context("Sentry request failed")?;

        if !response.status().is_success() {
            return Ok(Some(format!(
                "Sentry was configured but returned {}. Continuing with local context only.",
                response.status()
            )));
        }

        let issues = response
            .json::<Vec<Issue>>()
            .await
            .context("Sentry returned invalid JSON")?;
        if issues.is_empty() {
            return Ok(Some("Sentry returned no matching issues.".to_string()));
        }

        let summary = issues
            .iter()
            .map(|issue| {
                format!(
                    "{} [{} / {}] {}",
                    issue.title,
                    issue.level.clone().unwrap_or_else(|| "unknown".to_string()),
                    issue
                        .status
                        .clone()
                        .unwrap_or_else(|| "unknown".to_string()),
                    issue.permalink.clone().unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        Ok(Some(summary))
    }
}
