use anyhow::{Context, Result};
use std::path::PathBuf;
use std::process::Command;

pub struct GitRepo {
    pub root: PathBuf,
}

impl GitRepo {
    /// Detect if we're in a git repository and return the root path
    pub fn detect() -> Result<Self> {
        let output = Command::new("git")
            .args(["rev-parse", "--show-toplevel"])
            .output()
            .context("Failed to execute git. Is git installed?")?;

        if !output.status.success() {
            anyhow::bail!(
                "Not in a git repository: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        let root = String::from_utf8(output.stdout)
            .context("Invalid UTF-8 in git output")?
            .trim()
            .to_string();

        Ok(Self {
            root: PathBuf::from(root),
        })
    }

    /// Check if git is installed
    pub fn check_git_installed() -> Result<()> {
        Command::new("git")
            .arg("--version")
            .output()
            .context("Git is not installed or not in PATH")?;
        Ok(())
    }

    /// Get staged changes (git diff --cached)
    pub fn get_staged_diff(&self) -> Result<String> {
        let output = Command::new("git")
            .args(["diff", "--cached", "--no-color"])
            .current_dir(&self.root)
            .output()
            .context("Failed to get staged diff")?;

        if !output.status.success() {
            anyhow::bail!(
                "Git diff failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(String::from_utf8(output.stdout)?)
    }

    /// Get unstaged changes (git diff)
    pub fn get_unstaged_diff(&self) -> Result<String> {
        let output = Command::new("git")
            .args(["diff", "--no-color"])
            .current_dir(&self.root)
            .output()
            .context("Failed to get unstaged diff")?;

        if !output.status.success() {
            anyhow::bail!(
                "Git diff failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(String::from_utf8(output.stdout)?)
    }

    /// Get all changes (staged + unstaged)
    pub fn get_all_diff(&self) -> Result<String> {
        let staged = self.get_staged_diff()?;
        let unstaged = self.get_unstaged_diff()?;

        if staged.is_empty() && unstaged.is_empty() {
            anyhow::bail!("No changes detected. Stage some changes first with 'git add'.");
        }

        Ok(format!("{}\n{}", staged, unstaged))
    }

    /// Get current branch name
    pub fn get_current_branch(&self) -> Result<String> {
        let output = Command::new("git")
            .args(["rev-parse", "--abbrev-ref", "HEAD"])
            .current_dir(&self.root)
            .output()
            .context("Failed to get current branch")?;

        if !output.status.success() {
            anyhow::bail!(
                "Failed to get branch name: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }

    /// Extract Jira ticket from branch name (e.g., feature/PROJ-123-description -> PROJ-123)
    pub fn extract_jira_ticket(&self) -> Result<Option<String>> {
        let branch = self.get_current_branch()?;

        // Common patterns: PROJ-123, ABC-456, etc.
        let re = regex::Regex::new(r"([A-Z]+-\d+)").unwrap();

        if let Some(captures) = re.captures(&branch) {
            if let Some(ticket) = captures.get(1) {
                return Ok(Some(ticket.as_str().to_string()));
            }
        }

        Ok(None)
    }

    /// Commit with the given message
    pub fn commit(&self, message: &str) -> Result<()> {
        let output = Command::new("git")
            .args(["commit", "-m", message])
            .current_dir(&self.root)
            .output()
            .context("Failed to execute git commit")?;

        if !output.status.success() {
            anyhow::bail!(
                "Git commit failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        println!("{}", String::from_utf8_lossy(&output.stdout));
        Ok(())
    }

    /// Get list of changed files
    pub fn get_changed_files(&self, staged_only: bool) -> Result<Vec<String>> {
        let args = if staged_only {
            vec!["diff", "--cached", "--name-only"]
        } else {
            vec!["diff", "--name-only"]
        };

        let output = Command::new("git")
            .args(&args)
            .current_dir(&self.root)
            .output()
            .context("Failed to get changed files")?;

        if !output.status.success() {
            anyhow::bail!(
                "Git diff failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        let files: Vec<String> = String::from_utf8(output.stdout)?
            .lines()
            .map(|s| s.to_string())
            .filter(|s| !s.is_empty())
            .collect();

        Ok(files)
    }

    /// Get recent commit messages for style reference
    pub fn get_recent_commits(&self, count: usize) -> Result<Vec<String>> {
        let output = Command::new("git")
            .args(["log", &format!("-{}", count), "--pretty=format:%s"])
            .current_dir(&self.root)
            .output()
            .context("Failed to get recent commits")?;

        if !output.status.success() {
            return Ok(Vec::new());
        }

        let commits: Vec<String> = String::from_utf8(output.stdout)?
            .lines()
            .map(|s| s.to_string())
            .filter(|s| !s.is_empty())
            .collect();

        Ok(commits)
    }
}

/// Clean up diff by removing unnecessary whitespace changes
pub fn clean_diff(diff: &str) -> String {
    diff.lines()
        .filter(|line| {
            // Keep headers and substantial changes
            line.starts_with("diff ")
                || line.starts_with("index ")
                || line.starts_with("--- ")
                || line.starts_with("+++ ")
                || line.starts_with("@@ ")
                || (line.starts_with('+') && line.trim().len() > 1)
                || (line.starts_with('-') && line.trim().len() > 1)
        })
        .collect::<Vec<_>>()
        .join("\n")
}
