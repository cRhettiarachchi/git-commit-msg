# 📚 Usage Examples

Real-world examples of using Commit AI in various scenarios.

## Basic Examples

### Example 1: Simple Change

```bash
# Make a change
echo "fn hello() { println!(\"Hello\"); }" >> src/main.rs

# Stage it
git add src/main.rs

# Generate commit message
commit-ai --dry-run

# Output:
# ┌────────────────────────────────────────────────────────────────────────┐
# │ Generated Commit Message                                               │
# ├────────────────────────────────────────────────────────────────────────┤
# │ feat: add hello function                                               │
# └────────────────────────────────────────────────────────────────────────┘
```

### Example 2: Multiple File Changes

```bash
# Make changes to multiple files
echo "// API endpoint" >> src/api.rs
echo "// Tests" >> src/tests.rs

# Stage all changes
git add .

# Auto-commit with verbose output
commit-ai --commit -v

# Output:
# 🚀 Commit AI - Starting...
# Using Ollama with model: qwen2.5:0.5b
# 📊 Changes: 2 files, +2 lines, -0 lines
# 🤖 Generating commit message...
# ┌────────────────────────────────────────────────────────────────────────┐
# │ Generated Commit Message                                               │
# ├────────────────────────────────────────────────────────────────────────┤
# │ feat: add api endpoint and tests                                       │
# └────────────────────────────────────────────────────────────────────────┘
# 📝 Committing changes...
# ✅ Successfully committed!
```

## Style Examples

### Conventional Commits

```bash
commit-ai --style conventional

# Examples of output:
# feat(auth): add OAuth2 authentication
# fix(api): correct response status codes
# docs(readme): update installation instructions
# refactor(core): simplify error handling
# test(api): add integration tests
# chore(deps): update dependencies
```

### GitHub Style

```bash
commit-ai --style github

# Output:
# Add user authentication system
#
# Implements JWT-based authentication to secure API endpoints.
# Users can now register, login, and access protected resources
# using bearer tokens.
```

### Jira Style

```bash
# On branch feature/PROJ-123-add-feature
commit-ai --style jira

# Output:
# PROJ-123: Implement user authentication
#
# Add OAuth2 support with JWT tokens for secure access.

# Or with explicit ticket
commit-ai --style jira --jira-ticket PROJ-456

# Output:
# PROJ-456: Fix database connection pooling
```

## Input Methods

### From Git (Auto-detect)

```bash
# Staged changes only (default)
commit-ai

# Unstaged changes
commit-ai --diff-source unstaged

# All changes
commit-ai --diff-source all
```

### From Stdin

```bash
# Pipe diff directly
git diff | commit-ai

# With specific commit
git diff HEAD~1 | commit-ai

# From specific branch
git diff main...feature-branch | commit-ai
```

### From File

```bash
# Save diff to file
git diff > changes.diff

# Generate from file
commit-ai -f changes.diff

# Useful for reviewing large diffs
git diff > /tmp/diff.txt
vim /tmp/diff.txt  # Review
commit-ai -f /tmp/diff.txt
```

## Advanced Usage

### Include Reasoning

```bash
commit-ai --why

# Output:
# feat: add caching layer
#
# Implement Redis-based caching for API responses.
#
# Why:
# These changes improve API performance by reducing
# database queries and caching frequently accessed data.
```

### Short Messages Only

```bash
commit-ai --short

# Output:
# feat: add caching layer
```

### Temperature Control

```bash
# More focused (less creative)
commit-ai --temperature 0.1

# More varied (more creative)
commit-ai --temperature 0.7

# Default (balanced)
commit-ai --temperature 0.3
```

### Custom Model Path

```bash
# Use specific model
commit-ai --model-path /path/to/custom-model.gguf

# Or set environment variable
export COMMIT_AI_MODEL_PATH=/path/to/model.gguf
commit-ai
```

## Workflow Integration

### Pre-commit Hook

```bash
# .git/hooks/prepare-commit-msg
#!/bin/bash

# Auto-generate commit message if empty
if [ -z "$2" ]; then
    commit-ai --short > "$1"
fi
```

### Git Alias

```bash
# Add to ~/.gitconfig
[alias]
    cai = !commit-ai
    caic = !commit-ai --commit
    caid = !commit-ai --dry-run
    caiv = !commit-ai --commit -v

# Usage
git cai        # Generate message
git caic       # Auto-commit
git caid       # Preview
git caiv       # Commit with verbose output
```

### Shell Aliases

```bash
# Add to ~/.bashrc or ~/.zshrc
alias cai='commit-ai'
alias caic='commit-ai --commit'
alias caid='commit-ai --dry-run'
alias caiv='commit-ai --verbose'
alias caiw='commit-ai --why'

# Usage
cai           # Basic
caic          # Auto-commit
caid          # Dry run
caiv          # Verbose
caiw          # With reasoning
```

### CI/CD Integration

```bash
# Generate commit message in CI
# .github/workflows/commit.yml

- name: Generate commit message
  run: |
    git diff HEAD~1 | commit-ai > commit-msg.txt
    cat commit-msg.txt

# Or for conventional commits validation
- name: Validate commit format
  run: |
    MSG=$(commit-ai --style conventional)
    echo "$MSG" | grep -E "^(feat|fix|docs|style|refactor|perf|test|chore)"
```

## Scenario-Based Examples

### Scenario 1: Feature Development

```bash
# Start feature
git checkout -b feature/user-auth

# Make changes
vim src/auth.rs
vim src/handlers.rs

# Stage files
git add src/auth.rs src/handlers.rs

# Generate and review
commit-ai --dry-run --why

# Commit
commit-ai --commit
```

### Scenario 2: Bug Fix

```bash
# Fix bug
vim src/api.rs

# Stage
git add src/api.rs

# Generate fix message
commit-ai --style conventional --commit

# Output: fix(api): correct null pointer dereference
```

### Scenario 3: Refactoring

```bash
# Refactor code
vim src/*.rs

# Stage all
git add .

# Generate with explanation
commit-ai --why --style github

# Output:
# Refactor authentication module
#
# Simplify authentication logic and improve error handling.
# Extract common patterns into helper functions.
#
# Why:
# These changes improve code maintainability and reduce
# duplication across authentication endpoints.
```

### Scenario 4: Documentation

```bash
# Update docs
vim README.md docs/api.md

# Stage
git add README.md docs/api.md

# Generate
commit-ai --commit

# Output: docs: update API documentation
```

### Scenario 5: Jira Integration

```bash
# On Jira ticket branch
git checkout -b feature/PROJ-123-add-feature

# Make changes
vim src/feature.rs

# Auto-detects PROJ-123 from branch
git add .
commit-ai --style jira --commit

# Output: PROJ-123: Implement new feature
```

## Troubleshooting Examples

### No Changes Detected

```bash
# Problem
commit-ai
# Error: No changes detected

# Solution 1: Stage changes
git add .
commit-ai

# Solution 2: Use unstaged
commit-ai --diff-source unstaged

# Solution 3: Use all changes
commit-ai --diff-source all
```

### Large Diffs

```bash
# For very large diffs
git diff > large-diff.txt

# Truncates automatically
commit-ai -f large-diff.txt

# Or split into smaller commits
git add src/module1/
commit-ai --commit

git add src/module2/
commit-ai --commit
```

### No LLM Backend

```bash
# Without LLM, uses rule-based fallback
commit-ai

# Output:
# ⚠️  No LLM backend detected (ollama or llm CLI).
# Using rule-based fallback. For better results, install:
#   - Ollama: https://ollama.ai/
#   - LLM CLI: pip install llm
#
# Generated: feat: update src/main.rs
```

## Tips and Tricks

### Tip 1: Preview First

Always preview before committing:

```bash
commit-ai --dry-run
# Review output
commit-ai --commit
```

### Tip 2: Use Verbose Mode

See what's happening:

```bash
commit-ai -v --commit
```

### Tip 3: Combine Flags

```bash
# All together
commit-ai --style conventional --why --verbose --commit
```

### Tip 4: Quick Iteration

```bash
# Try different styles
commit-ai --style conventional
commit-ai --style github
commit-ai --style jira --jira-ticket PROJ-123

# Pick your favorite
```

### Tip 5: Save Messages

```bash
# Save to file
commit-ai > commit-msg.txt

# Edit if needed
vim commit-msg.txt

# Use with git
git commit -F commit-msg.txt
```

---

More examples? Check the [README.md](README.md) or contribute your own!
