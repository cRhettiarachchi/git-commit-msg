use anyhow::{Context, Result};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::io::Write;

pub struct LLMConfig {
    pub model_path: Option<PathBuf>,
    pub temperature: f32,
    pub max_tokens: usize,
}

pub struct LLMEngine {
    config: LLMConfig,
    backend: LLMBackend,
}

#[derive(Debug, Clone)]
enum LLMBackend {
    Ollama(String),  // model name
    LLMCli(String),  // model name
    Manual,          // User provides their own solution
}

impl LLMEngine {
    pub fn new(config: LLMConfig) -> Result<Self> {
        let backend = Self::detect_backend(&config)?;

        Ok(Self { config, backend })
    }

    /// Detect which LLM backend is available
    fn detect_backend(config: &LLMConfig) -> Result<LLMBackend> {
        // Check if user specified a model path (manual mode)
        if config.model_path.is_some() {
            return Ok(LLMBackend::Manual);
        }

        // Try ollama first
        if Command::new("ollama")
            .arg("list")
            .output()
            .is_ok()
        {
            // Default to a small, fast model
            return Ok(LLMBackend::Ollama("qwen2.5:0.5b".to_string()));
        }

        // Try llm CLI
        if Command::new("llm")
            .arg("models")
            .output()
            .is_ok()
        {
            return Ok(LLMBackend::LLMCli("gpt-4".to_string()));
        }

        // Fallback to manual mode with helpful message
        Ok(LLMBackend::Manual)
    }

    /// Generate commit message from diff
    pub fn generate(&self, system_prompt: &str, diff: &str) -> Result<String> {
        match &self.backend {
            LLMBackend::Ollama(model) => self.generate_with_ollama(model, system_prompt, diff),
            LLMBackend::LLMCli(model) => self.generate_with_llm_cli(model, system_prompt, diff),
            LLMBackend::Manual => self.generate_manual(system_prompt, diff),
        }
    }

    fn generate_with_ollama(&self, model: &str, system_prompt: &str, diff: &str) -> Result<String> {
        let prompt = format!(
            "{}\n\nDiff:\n```\n{}\n```\n\nCommit message:",
            system_prompt,
            diff
        );

        let mut child = Command::new("ollama")
            .args(["run", model])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("Failed to spawn ollama. Is it installed?")?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(prompt.as_bytes())
                .context("Failed to write to ollama stdin")?;
        }

        let output = child
            .wait_with_output()
            .context("Failed to wait for ollama")?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Ollama failed: {}", error);
        }

        let response = String::from_utf8(output.stdout)
            .context("Invalid UTF-8 in ollama output")?;

        Ok(response.trim().to_string())
    }

    fn generate_with_llm_cli(&self, model: &str, system_prompt: &str, diff: &str) -> Result<String> {
        let prompt = format!(
            "{}\n\nDiff:\n```\n{}\n```\n\nCommit message:",
            system_prompt,
            diff
        );

        let mut child = Command::new("llm")
            .args([
                "-m",
                model,
                "-s",
                system_prompt,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .context("Failed to spawn llm. Is it installed?")?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(prompt.as_bytes())
                .context("Failed to write to llm stdin")?;
        }

        let output = child
            .wait_with_output()
            .context("Failed to wait for llm")?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("LLM CLI failed: {}", error);
        }

        let response = String::from_utf8(output.stdout)
            .context("Invalid UTF-8 in llm output")?;

        Ok(response.trim().to_string())
    }

    fn generate_manual(&self, _system_prompt: &str, diff: &str) -> Result<String> {
        // Provide a simple rule-based fallback
        eprintln!("⚠️  No LLM backend detected (ollama or llm CLI).");
        eprintln!("Using rule-based fallback. For better results, install:");
        eprintln!("  - Ollama: https://ollama.ai/");
        eprintln!("  - LLM CLI: pip install llm");
        eprintln!();

        // Simple heuristic-based commit message
        let message = self.generate_heuristic_message(diff)?;
        Ok(message)
    }

    /// Generate a simple commit message using heuristics
    fn generate_heuristic_message(&self, diff: &str) -> Result<String> {
        let lines: Vec<&str> = diff.lines().collect();

        let added_lines: usize = lines.iter().filter(|l| l.starts_with('+')).count();
        let removed_lines: usize = lines.iter().filter(|l| l.starts_with('-')).count();

        // Extract file names
        let mut files = Vec::new();
        for line in &lines {
            if line.starts_with("diff --git") {
                if let Some(file) = line.split_whitespace().last() {
                    if let Some(filename) = file.strip_prefix("b/") {
                        files.push(filename);
                    } else {
                        files.push(file);
                    }
                }
            }
        }

        // Determine commit type based on changes
        let commit_type = if added_lines > removed_lines * 2 {
            "feat"
        } else if removed_lines > added_lines {
            "refactor"
        } else if files.iter().any(|f| f.contains("test")) {
            "test"
        } else if files.iter().any(|f| f.ends_with(".md")) {
            "docs"
        } else {
            "chore"
        };

        // Generate message
        let file_summary = if files.len() == 1 {
            files[0].to_string()
        } else if files.len() <= 3 {
            files.join(", ")
        } else {
            format!("{} files", files.len())
        };

        let message = format!(
            "{}: update {}",
            commit_type,
            file_summary
        );

        Ok(message)
    }

    pub fn get_backend_info(&self) -> String {
        match &self.backend {
            LLMBackend::Ollama(model) => format!("Using Ollama with model: {}", model),
            LLMBackend::LLMCli(model) => format!("Using LLM CLI with model: {}", model),
            LLMBackend::Manual => "Using rule-based fallback (no LLM backend detected)".to_string(),
        }
    }
}

/// Check if any LLM backend is available
pub fn check_llm_available() -> bool {
    Command::new("ollama")
        .arg("list")
        .output()
        .is_ok()
        || Command::new("llm")
            .arg("models")
            .output()
            .is_ok()
}

pub fn print_llm_setup_help() {
    eprintln!("🤖 No LLM backend detected!");
    eprintln!();
    eprintln!("To get the best results, install one of the following:");
    eprintln!();
    eprintln!("1. Ollama (Recommended for beginners):");
    eprintln!("   curl -fsSL https://ollama.ai/install.sh | sh");
    eprintln!("   ollama pull qwen2.5:0.5b  # Small, fast model");
    eprintln!();
    eprintln!("2. LLM CLI (Python-based):");
    eprintln!("   pip install llm");
    eprintln!("   llm install llm-gpt4all");
    eprintln!();
    eprintln!("The tool will use a simple rule-based fallback until then.");
    eprintln!();
}
