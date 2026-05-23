use anyhow::{anyhow, Result};

pub fn validate_unified_diff(diff: &str) -> Result<()> {
    let trimmed = diff.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("The provider did not return a patch."));
    }
    if !(trimmed.contains("--- ") && trimmed.contains("+++ ") && trimmed.contains("@@")) {
        return Err(anyhow!(
            "The provider response did not look like a unified diff. No files were changed."
        ));
    }
    Ok(())
}
