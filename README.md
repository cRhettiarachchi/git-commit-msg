# 🤖 Commit Summarizer AI (Offline)

AI-powered commit message generator that uses **local, offline LLM models** to create intelligent commit messages from your git diffs. Zero network calls, complete privacy guaranteed.

## ✨ Features

- 🔒 **100% Offline** - No data leaves your machine
- 🎨 **Multiple Commit Styles** - Conventional Commits, GitHub, or Jira formats
- ⚡ **Fast & Lightweight** - Uses small local LLM models (1B-3B parameters)
- 🔄 **Flexible Input** - From git, stdin, or file
- 🎯 **Smart Detection** - Auto-detects repo context and Jira tickets
- 🛠️ **Easy Integration** - Works with any git workflow

## 🚀 Quick Start

### Prerequisites

1. **Rust** (for building):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Git** (should already be installed):
   ```bash
   git --version
   ```

3. **LLM Backend** (choose one):

   **Option A: Ollama** (Recommended - Easiest)
   ```bash
   # Install Ollama
   curl -fsSL https://ollama.ai/install.sh | sh

   # Pull a small, fast model
   ollama pull qwen2.5:0.5b
   ```

   **Option B: LLM CLI** (Python-based)
   ```bash
   pip install llm
   llm install llm-gpt4all
   ```

   **Option C: Rule-based fallback** (No LLM needed)
   - The tool works without an LLM backend using simple heuristics

### Installation

```bash
# Clone the repository
git clone <repository-url>
cd git-commit-msg

# Build the project
cargo build --release

# Install to your PATH
cargo install --path .

# Or use directly
./target/release/commit-ai --help
```

## 📖 Usage

### Basic Usage

```bash
# Generate commit message from staged changes
git add .
commit-ai

# Auto-commit with generated message
commit-ai --commit

# Use specific style
commit-ai --style conventional
commit-ai --style github
commit-ai --style jira --jira-ticket PROJ-123
```

### Input Methods

```bash
# 1. Auto-detect from git (default)
commit-ai

# 2. From stdin
git diff | commit-ai

# 3. From file
git diff > changes.diff
commit-ai -f changes.diff

# 4. Choose diff source
commit-ai --diff-source staged      # Only staged changes
commit-ai --diff-source unstaged    # Only unstaged changes
commit-ai --diff-source all         # All changes
```

### Advanced Options

```bash
# Include reasoning
commit-ai --why

# Short title only
commit-ai --short

# Preview without committing
commit-ai --dry-run

# Verbose output
commit-ai -v

# Custom model path (for future use)
commit-ai --model-path /path/to/model.gguf

# Control generation
commit-ai --temperature 0.3 --max-length 500
```

## 🎨 Commit Styles

### Conventional Commits

```
feat(auth): add OAuth2 login support

Implements JWT-based authentication for secure API access.
```

### GitHub Style

```
Add user authentication system

Implements JWT-based authentication to secure API endpoints.
Users can now register, login, and access protected resources.
```

### Jira Style

```
PROJ-123: Implement user authentication

Add OAuth2 support with JWT tokens for secure access.
```

## 📋 Examples

### Example 1: Basic workflow

```bash
# Make some changes
echo "console.log('hello')" >> app.js

# Stage changes
git add app.js

# Generate and commit
commit-ai --commit
```

### Example 2: Review before committing

```bash
# Generate message
commit-ai --dry-run

# If satisfied, commit
commit-ai --commit
```

### Example 3: Jira integration

```bash
# On branch feature/PROJ-123-add-auth
commit-ai --style jira
# Automatically detects PROJ-123 from branch name
```

### Example 4: CI/CD integration

```bash
# In your CI script
git diff HEAD~1 | commit-ai -f - --style conventional
```

## 🏗️ Project Structure

```
commit-ai/
├── src/
│   ├── main.rs           # Main application logic
│   ├── cli/              # CLI argument parsing
│   │   └── mod.rs
│   ├── git/              # Git operations
│   │   └── mod.rs
│   ├── llm/              # LLM backend integration
│   │   └── mod.rs
│   ├── styles/           # Commit message formatters
│   │   └── mod.rs
│   └── utils/            # Utility functions
│       └── mod.rs
├── Cargo.toml            # Rust dependencies
└── README.md             # This file
```

## 🔧 Configuration

### Environment Variables

```bash
# Set default model path
export COMMIT_AI_MODEL_PATH=/path/to/model.gguf

# Then use
commit-ai
```

## 🧪 Development

### Build

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run tests
cargo test

# Check for errors
cargo check
```

### Run directly

```bash
# Without installing
cargo run -- --help
cargo run -- --dry-run
```

## 🐛 Troubleshooting

### "No changes detected"

```bash
# Make sure you've staged changes
git add .

# Or use unstaged changes
commit-ai --diff-source unstaged
```

### "Git not found"

```bash
# Install git
# Ubuntu/Debian
sudo apt install git

# macOS
brew install git

# Windows
# Download from https://git-scm.com/
```

### "No LLM backend detected"

```bash
# Install Ollama (recommended)
curl -fsSL https://ollama.ai/install.sh | sh
ollama pull qwen2.5:0.5b

# Or install LLM CLI
pip install llm
```

### Compilation errors

```bash
# Update Rust
rustup update

# Clean and rebuild
cargo clean
cargo build --release
```

## 🎯 Roadmap

- [ ] Native GGUF model loading (no external dependencies)
- [ ] Model quantization selector
- [ ] Custom commit templates
- [ ] IDE plugins (Neovim, VSCode)
- [ ] Diff chunk explanations
- [ ] Auto-detect commit type from file changes
- [ ] Interactive mode for refining messages
- [ ] Config file support (~/.config/commit-ai/config.toml)

## 📊 Performance

- **Small diffs** (< 100 lines): < 1 second
- **Medium diffs** (100-500 lines): 1-2 seconds
- **Large diffs** (500+ lines): 2-3 seconds

*Times with Ollama using qwen2.5:0.5b on modern hardware*

## 🔐 Privacy & Security

- ✅ **No network calls** - Guaranteed offline operation
- ✅ **No telemetry** - No data collection
- ✅ **Local processing** - All LLM inference happens on your machine
- ✅ **No logging** - Diffs are not saved (unless debug mode enabled)

## 🤝 Contributing

Contributions are welcome! Here's how:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing`)
3. Make your changes
4. Run tests (`cargo test`)
5. Commit (`commit-ai --commit` 😉)
6. Push and create a PR

## 📝 License

MIT License - See LICENSE file for details

## 🙏 Acknowledgments

- Built with Rust 🦀
- Powered by local LLM models
- Inspired by GitHub Copilot but 100% offline

## 📞 Support

- 🐛 Report bugs: [GitHub Issues]
- 💬 Discussions: [GitHub Discussions]
- 📧 Email: [your-email]

---

**Made with ❤️ for developers who value privacy**
