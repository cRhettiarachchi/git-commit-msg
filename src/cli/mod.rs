use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Clone, ValueEnum)]
pub enum CommitStyle {
    /// Conventional Commits format (feat: add X)
    Conventional,
    /// GitHub style (short title + body)
    Github,
    /// Jira style (PROJ-123: Summary)
    Jira,
}

#[derive(Debug, Clone, ValueEnum)]
pub enum DiffSource {
    /// Only staged changes
    Staged,
    /// Only unstaged changes
    Unstaged,
    /// All changes (staged + unstaged)
    All,
}

#[derive(Parser, Debug)]
#[command(
    name = "commit-ai",
    version,
    about = "AI-powered commit message generator using offline LLM",
    long_about = "Generate intelligent commit messages from git diffs using a local, offline LLM.\n\
                  No network calls, complete privacy guaranteed.\n\n\
                  Examples:\n  \
                  git diff | commit-ai\n  \
                  commit-ai --style conventional\n  \
                  commit-ai --commit --why\n  \
                  commit-ai -f diff.txt --style jira"
)]
pub struct Cli {
    /// Commit message style
    #[arg(short, long, value_enum, default_value = "conventional")]
    pub style: CommitStyle,

    /// Path to the LLM model file (GGUF format)
    #[arg(short, long, env = "COMMIT_AI_MODEL_PATH")]
    pub model_path: Option<PathBuf>,

    /// Source of the diff to analyze
    #[arg(short = 'd', long, value_enum, default_value = "staged")]
    pub diff_source: DiffSource,

    /// Maximum length of generated commit message
    #[arg(long, default_value = "500")]
    pub max_length: usize,

    /// Include reasoning/explanation in commit body
    #[arg(long)]
    pub why: bool,

    /// Generate only the commit title (short mode)
    #[arg(long)]
    pub short: bool,

    /// Preview without committing
    #[arg(long)]
    pub dry_run: bool,

    /// Automatically commit with the generated message
    #[arg(long)]
    pub commit: bool,

    /// Read diff from a file instead of stdin or git
    #[arg(short = 'f', long, value_name = "FILE")]
    pub file: Option<PathBuf>,

    /// Enable verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Temperature for LLM generation (0.0-1.0)
    #[arg(long, default_value = "0.3")]
    pub temperature: f32,

    /// Jira ticket ID (for Jira style)
    #[arg(long, value_name = "TICKET")]
    pub jira_ticket: Option<String>,
}

impl Cli {
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.commit && self.dry_run {
            anyhow::bail!("Cannot use --commit and --dry-run together");
        }

        if self.temperature < 0.0 || self.temperature > 1.0 {
            anyhow::bail!("Temperature must be between 0.0 and 1.0");
        }

        if matches!(self.style, CommitStyle::Jira) && self.jira_ticket.is_none() && !self.dry_run {
            eprintln!("Warning: Using Jira style without --jira-ticket. Will auto-detect from branch name.");
        }

        Ok(())
    }
}
