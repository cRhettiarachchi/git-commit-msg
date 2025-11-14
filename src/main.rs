mod cli;
mod git;
mod llm;
mod styles;
mod utils;

use anyhow::{Context, Result};
use clap::Parser;
use colored::Colorize;

use cli::{Cli, DiffSource};
use git::GitRepo;
use llm::{LLMConfig, LLMEngine};
use styles::StyleFormatter;
use utils::{is_stdin_piped, print_box, print_diff_stats, read_from_file, read_from_stdin, truncate_diff};

fn main() {
    if let Err(e) = run() {
        eprintln!("{} {}", "Error:".red().bold(), e);
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args = Cli::parse();

    // Validate arguments
    args.validate()?;

    // Print verbose info
    if args.verbose {
        println!("{}", "🚀 Commit AI - Starting...".cyan().bold());
    }

    // Check if git is installed
    GitRepo::check_git_installed()
        .context("Git is required but not found. Please install git first.")?;

    // Get the diff based on input source
    let diff = get_diff(&args)?;

    if diff.trim().is_empty() {
        anyhow::bail!(
            "No changes detected. Please make some changes or stage them with 'git add' first."
        );
    }

    // Print diff stats if verbose
    if args.verbose {
        print_diff_stats(&diff);
    }

    // Truncate diff if too long
    let truncated_diff = truncate_diff(&diff, 8000);

    // Initialize LLM
    let llm_config = LLMConfig {
        model_path: args.model_path.clone(),
        temperature: args.temperature,
        max_tokens: args.max_length,
    };

    let llm = LLMEngine::new(llm_config)
        .context("Failed to initialize LLM engine")?;

    if args.verbose {
        println!("{}", llm.get_backend_info().cyan());
    }

    // Get Jira ticket if needed
    let jira_ticket = if let Some(ticket) = &args.jira_ticket {
        Some(ticket.clone())
    } else if matches!(args.style, cli::CommitStyle::Jira) {
        // Try to extract from branch name
        if let Ok(repo) = GitRepo::detect() {
            repo.extract_jira_ticket()?
        } else {
            None
        }
    } else {
        None
    };

    // Create style formatter
    let formatter = StyleFormatter::new(args.style.clone(), jira_ticket);

    // Generate commit message
    println!("{}", "🤖 Generating commit message...".cyan());

    let system_prompt = formatter.get_system_prompt();
    let llm_response = llm
        .generate(&system_prompt, &truncated_diff)
        .context("Failed to generate commit message")?;

    // Parse response
    let commit_msg = formatter.parse_response(&llm_response, args.why);

    // Validate message
    if let Err(e) = formatter.validate(&commit_msg) {
        eprintln!("{} {}", "Warning:".yellow(), e);
    }

    // Format the message
    let formatted_message = commit_msg.format(args.short);

    // Display the result
    print_box(
        "Generated Commit Message",
        &formatted_message,
        colored::Color::Green,
    );

    // Handle commit or dry-run
    if args.commit {
        println!();
        println!("{}", "📝 Committing changes...".cyan());

        let repo = GitRepo::detect()
            .context("Not in a git repository")?;

        repo.commit(&formatted_message)
            .context("Failed to commit changes")?;

        println!("{}", "✅ Successfully committed!".green().bold());
    } else if args.dry_run {
        println!();
        println!("{}", "🔍 Dry run mode - no changes made".yellow());
        println!("To commit, run: git commit -m \"{}\"", formatted_message.lines().next().unwrap_or(""));
    } else {
        println!();
        println!("{}", "💡 To commit with this message, run:".cyan());
        println!("   commit-ai --commit");
        println!();
        println!("{}", "   Or copy and use with git:".cyan());
        println!("   git commit -m \"{}\"", formatted_message.lines().next().unwrap_or(""));
    }

    Ok(())
}

fn get_diff(args: &Cli) -> Result<String> {
    // Priority: file > stdin > git
    if let Some(file_path) = &args.file {
        if args.verbose {
            println!("{} {}", "📄 Reading diff from file:".cyan(), file_path.display());
        }
        return read_from_file(file_path);
    }

    if is_stdin_piped() {
        if args.verbose {
            println!("{}", "📥 Reading diff from stdin...".cyan());
        }
        return read_from_stdin();
    }

    // Auto-detect from git
    let repo = GitRepo::detect()
        .context("Not in a git repository. Use --file or pipe diff via stdin.")?;

    if args.verbose {
        println!("{}", "🔍 Auto-detecting changes from git...".cyan());
    }

    match args.diff_source {
        DiffSource::Staged => {
            let diff = repo.get_staged_diff()?;
            if diff.trim().is_empty() {
                anyhow::bail!(
                    "No staged changes found. Stage changes with 'git add' or use --diff-source unstaged"
                );
            }
            Ok(diff)
        }
        DiffSource::Unstaged => {
            let diff = repo.get_unstaged_diff()?;
            if diff.trim().is_empty() {
                anyhow::bail!(
                    "No unstaged changes found. Make some changes or use --diff-source staged"
                );
            }
            Ok(diff)
        }
        DiffSource::All => repo.get_all_diff(),
    }
}
