# 🚀 Quick Start Guide

Get up and running with Commit AI in 5 minutes!

## Step 1: Install Prerequisites

### Install Rust (if you don't have it)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Install Ollama (recommended LLM backend)

```bash
# Linux/Mac
curl -fsSL https://ollama.ai/install.sh | sh

# Pull a small, fast model
ollama pull qwen2.5:0.5b
```

## Step 2: Build Commit AI

```bash
# Clone and build
cd git-commit-msg
cargo build --release

# Install to PATH (optional but recommended)
cargo install --path .
```

## Step 3: Use It!

### First Time Use

```bash
# Make some changes in a git repo
cd /path/to/your/project
echo "console.log('test')" >> app.js

# Stage the changes
git add app.js

# Generate commit message (dry-run)
commit-ai --dry-run
```

### Auto-Commit

```bash
# Generate and commit in one step
commit-ai --commit
```

That's it! 🎉

## Common Commands

```bash
# Different styles
commit-ai --style conventional  # Default
commit-ai --style github
commit-ai --style jira --jira-ticket PROJ-123

# From piped diff
git diff | commit-ai

# Include reasoning
commit-ai --why

# Verbose output (see what's happening)
commit-ai -v
```

## Troubleshooting

### "No LLM backend detected"

Don't worry! The tool will still work with rule-based fallback. For better results:

```bash
# Install Ollama
curl -fsSL https://ollama.ai/install.sh | sh
ollama pull qwen2.5:0.5b

# Test it
ollama run qwen2.5:0.5b "Hello!"
```

### "No changes detected"

```bash
# Make sure you've staged changes
git add .

# Or use unstaged mode
commit-ai --diff-source unstaged
```

### Build errors

```bash
# Update Rust
rustup update

# Clean and rebuild
cargo clean
cargo build --release
```

## What's Next?

- Read the full [README.md](README.md) for all features
- Check out [examples](#examples) below
- Integrate into your workflow

## Examples

### Example 1: Basic workflow

```bash
cd my-project
vim app.js          # Make changes
git add app.js      # Stage changes
commit-ai --commit  # Generate and commit
git push            # Push to remote
```

### Example 2: Review before committing

```bash
commit-ai           # Generate message
# Review the output
commit-ai --commit  # Commit if satisfied
```

### Example 3: Pipe from diff

```bash
git diff HEAD~3 | commit-ai  # Generate message for last 3 commits worth of changes
```

### Example 4: Jira workflow

```bash
git checkout -b feature/PROJ-123-add-feature
# Make changes
git add .
commit-ai --style jira  # Auto-detects PROJ-123
```

## Tips

1. **Use verbose mode** (`-v`) when learning to see what's happening
2. **Start with dry-run** to see generated messages before committing
3. **Try different styles** to find what works for your team
4. **Alias it** for quick access: `alias cai='commit-ai'`

## Add to Your Shell Profile

```bash
# Add to ~/.bashrc or ~/.zshrc
alias cai='commit-ai'
alias caic='commit-ai --commit'
alias caid='commit-ai --dry-run'

# Then use:
caic  # Quick commit
caid  # Quick preview
```

## Next Steps

- Configure your preferred model: `export COMMIT_AI_MODEL_PATH=/path/to/model`
- Integrate with git hooks
- Try different commit styles
- Contribute improvements!

---

Need help? Check [README.md](README.md) or open an issue!
