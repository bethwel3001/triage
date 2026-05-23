use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

use anyhow::{anyhow, Context, Result};

use crate::patcher::diff::validate_unified_diff;

pub fn check_patch(root: &Path, diff: &str) -> Result<()> {
    validate_unified_diff(diff)?;
    run_git_apply(root, diff, true)
}

pub fn apply_patch(root: &Path, diff: &str) -> Result<()> {
    validate_unified_diff(diff)?;
    run_git_apply(root, diff, false)
}

pub fn run_verify(root: &Path, command: &str) -> Result<()> {
    let status = Command::new("sh")
        .arg("-c")
        .arg(command)
        .current_dir(root)
        .status()
        .with_context(|| format!("Could not run verify command `{}`", command))?;
    if !status.success() {
        return Err(anyhow!("Verify command failed with status {}", status));
    }
    Ok(())
}

pub fn commit_all(root: &Path, message: &str) -> Result<()> {
    let add = Command::new("git")
        .args(["add", "-A"])
        .current_dir(root)
        .status()
        .context("Could not stage changes with git")?;
    if !add.success() {
        return Err(anyhow!("git add failed with status {}", add));
    }

    let commit = Command::new("git")
        .args(["commit", "-m", message])
        .current_dir(root)
        .status()
        .context("Could not create git commit")?;
    if !commit.success() {
        return Err(anyhow!("git commit failed with status {}", commit));
    }

    Ok(())
}

fn run_git_apply(root: &Path, diff: &str, check_only: bool) -> Result<()> {
    let mut command = Command::new("git");
    command.arg("apply");
    if check_only {
        command.arg("--check");
    }
    let mut child = command
        .current_dir(root)
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Could not start git apply")?;

    child
        .stdin
        .as_mut()
        .context("Could not open git apply stdin")?
        .write_all(diff.as_bytes())
        .context("Could not send patch to git apply")?;

    let output = child
        .wait_with_output()
        .context("Could not read git apply result")?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!("git apply failed: {}", stderr.trim()));
    }
    Ok(())
}
