use std::{collections::HashMap, fs, path::Path};

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct SettingsFile {
    #[serde(default)]
    pub project: ProjectConfig,
    #[serde(default)]
    pub sentry: SentryConfig,
    #[serde(default)]
    pub ai: AiConfig,
    #[serde(default)]
    pub patch: PatchConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProjectConfig {
    #[serde(default = "default_project_name")]
    pub name: String,
    #[serde(default = "default_root")]
    pub root: String,
    #[serde(default)]
    pub verify_command: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SentryConfig {
    #[serde(default = "default_sentry_base_url")]
    pub base_url: String,
    #[serde(default)]
    pub org: String,
    #[serde(default)]
    pub project: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AiConfig {
    #[serde(default = "default_ai_provider")]
    pub provider: String,
    #[serde(default = "default_openai_base_url")]
    pub openai_base_url: String,
    #[serde(default = "default_openai_model")]
    pub openai_model: String,
    #[serde(default = "default_gemini_model")]
    pub gemini_model: String,
    #[serde(default = "default_temperature")]
    pub temperature: f32,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PatchConfig {
    #[serde(default = "default_true")]
    pub require_confirmation: bool,
    #[serde(default)]
    pub auto_commit: bool,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub file: SettingsFile,
    pub env: EnvConfig,
}

#[derive(Debug, Clone, Default)]
pub struct EnvConfig {
    pub sentry_auth_token: Option<String>,
    pub sentry_base_url: Option<String>,
    pub openai_api_keys: Vec<String>,
    pub openai_base_url: Option<String>,
    pub openai_model: Option<String>,
    pub gemini_api_key: Option<String>,
    pub gemini_model: Option<String>,
}

impl Settings {
    pub fn load(config_path: &Path) -> Result<Self> {
        let file = if config_path.exists() {
            let raw = fs::read_to_string(config_path)
                .with_context(|| format!("Could not read config file {}", config_path.display()))?;
            toml::from_str::<SettingsFile>(&raw)
                .with_context(|| format!("Could not parse {}", config_path.display()))?
        } else {
            SettingsFile::default()
        };

        let env = EnvConfig::load(Path::new(".env"))?;
        Ok(Self { file, env })
    }

    pub fn sentry_base_url(&self) -> String {
        self.env
            .sentry_base_url
            .clone()
            .unwrap_or_else(|| self.file.sentry.base_url.clone())
    }

    pub fn openai_base_url(&self) -> String {
        self.env
            .openai_base_url
            .clone()
            .unwrap_or_else(|| self.file.ai.openai_base_url.clone())
    }

    pub fn openai_model(&self) -> String {
        self.env
            .openai_model
            .clone()
            .unwrap_or_else(|| self.file.ai.openai_model.clone())
    }

    pub fn gemini_model(&self) -> String {
        self.env
            .gemini_model
            .clone()
            .unwrap_or_else(|| self.file.ai.gemini_model.clone())
    }
}

impl EnvConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let mut values: HashMap<String, String> = std::env::vars().collect();
        let mut loose_openai_keys = Vec::new();

        if path.exists() {
            let raw = fs::read_to_string(path)
                .with_context(|| format!("Could not read {}", path.display()))?;
            for line in raw.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }

                if let Some((key, value)) = trimmed.split_once('=') {
                    values.insert(key.trim().to_string(), strip_quotes(value.trim()));
                    continue;
                }

                if trimmed.starts_with("sk-") {
                    loose_openai_keys.push(trimmed.to_string());
                }
            }
        }

        let mut openai_api_keys = split_keys(values.get("OPENAI_API_KEYS"));
        if let Some(single) = values
            .get("OPENAI_API_KEY")
            .filter(|key| !key.trim().is_empty())
        {
            openai_api_keys.push(single.trim().to_string());
        }
        openai_api_keys.extend(loose_openai_keys);
        openai_api_keys.sort();
        openai_api_keys.dedup();

        Ok(Self {
            sentry_auth_token: values
                .get("SENTRY_AUTH_TOKEN")
                .filter(|v| !v.is_empty())
                .cloned(),
            sentry_base_url: values
                .get("SENTRY_BASE_URL")
                .filter(|v| !v.is_empty())
                .cloned(),
            openai_api_keys,
            openai_base_url: values
                .get("OPENAI_BASE_URL")
                .filter(|v| !v.is_empty())
                .cloned(),
            openai_model: values
                .get("OPENAI_MODEL")
                .filter(|v| !v.is_empty())
                .cloned(),
            gemini_api_key: values
                .get("GEMINI_API_KEY")
                .filter(|v| !v.is_empty())
                .cloned(),
            gemini_model: values
                .get("GEMINI_MODEL")
                .filter(|v| !v.is_empty())
                .cloned(),
        })
    }
}

impl Default for SettingsFile {
    fn default() -> Self {
        Self {
            project: ProjectConfig::default(),
            sentry: SentryConfig::default(),
            ai: AiConfig::default(),
            patch: PatchConfig::default(),
        }
    }
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: default_project_name(),
            root: default_root(),
            verify_command: None,
        }
    }
}

impl Default for SentryConfig {
    fn default() -> Self {
        Self {
            base_url: default_sentry_base_url(),
            org: String::new(),
            project: String::new(),
        }
    }
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            provider: default_ai_provider(),
            openai_base_url: default_openai_base_url(),
            openai_model: default_openai_model(),
            gemini_model: default_gemini_model(),
            temperature: default_temperature(),
            timeout_seconds: default_timeout(),
        }
    }
}

impl Default for PatchConfig {
    fn default() -> Self {
        Self {
            require_confirmation: true,
            auto_commit: false,
        }
    }
}

fn split_keys(value: Option<&String>) -> Vec<String> {
    value
        .map(|keys| {
            keys.split(',')
                .map(str::trim)
                .filter(|key| !key.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn strip_quotes(value: &str) -> String {
    value
        .trim_matches('"')
        .trim_matches('\'')
        .trim()
        .to_string()
}

fn default_project_name() -> String {
    "triage-cli".to_string()
}

fn default_root() -> String {
    ".".to_string()
}

fn default_sentry_base_url() -> String {
    "https://sentry.io".to_string()
}

fn default_ai_provider() -> String {
    "openai".to_string()
}

fn default_openai_base_url() -> String {
    "https://api.openai.com/v1".to_string()
}

fn default_openai_model() -> String {
    "gpt-4.1-mini".to_string()
}

fn default_gemini_model() -> String {
    "gemini-1.5-flash".to_string()
}

fn default_temperature() -> f32 {
    0.1
}

fn default_timeout() -> u64 {
    60
}

fn default_true() -> bool {
    true
}
