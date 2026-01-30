# smart-git-commit-assistant

A privacy-first, local tool that generates perfect commit messages based on your staged Git changes and enforces team standards. Built in Rust for speed and reliability.

## Features

- **Intelligent commit message generation** — Analyses your staged changes and suggests appropriate conventional commit messages
- **Multiple suggestions per commit** — Groups files by change type (feat, fix, test, docs, CI, build, etc.) and provides separate suggestions for each
- **Configurable patterns** — Customise file classification via `.sgca.yml` to match your project structure
- **Conventional commits** — Supports Angular/Commitizen commit conventions (feat, fix, docs, style, refactor, perf, test, chore, CI, build)
- **Privacy-first** — Runs entirely locally with no external API calls or data transmission
- **Team standards** — Enforce commit scope rules and message length limits across your team

## Why smart-git-commit-assistant?

- **Faster commits** — Get intelligent suggestions rather than writing messages from scratch
- **Consistent style** — Ensure all commits follow conventional commit format automatically
- **Team alignment** — Customise rules per project so everyone follows the same standards
- **No cloud dependency** — All processing happens locally; your code never leaves your machine

## Quick Start

### Generating commit messages, PR descriptions and changelogs

You can generate full commit messages, PR descriptions, or changelog entries from your changes or commit history. Example commands (future features):

```sh
# Suggest a full commit message from staged changes
sgca generate commit

# Generate a PR description (title + body) based on a set of commits or a diff
sgca generate pr --from-commits HEAD~5..HEAD

# Generate an "Unreleased" changelog section from commits since the last tag
sgca generate changelog --since-tag v1.2.0
```

Templates for these outputs can be customised in `.sgca.yml` using `commit_template`, `pr_template` and `changelog_template`.

## Quick Start

### Prerequisites
- Rust 1.70+ (https://rustup.rs/)
- Git 2.0+

### Installation

1. Clone the repository:
   ```sh
   git clone https://github.com/danjjuk/smart-git-commit-assistant.git
   cd smart-git-commit-assistant
   ```

2. Build the project:
   ```sh
   cargo build --release
   ```

3. (Optional) Install globally:
   ```sh
   cargo install --path .
   ```

### Basic Usage

1. Stage your changes:
   ```sh
   git add src/feature.rs tests/feature_test.rs
   ```

2. Get commit message suggestions:
   ```sh
   sgca commit
   ```

3. Review the suggestions and choose the one that best fits your changes

## Configuration

Create a `.sgca.yml` file in your project root to customise behaviour. If the file is missing, sensible defaults are used.

### Full Configuration Example

```yaml
# Default commit type to use when suggestions are ambiguous
default_type: feat

# Default scope for commits (optional)
default_scope: core

# Maximum summary length for commit messages (conventional: 50-72 characters)
max_summary_length: 72

# Commit message validation rules
rules:
  # Enforce that all commits must include a scope
  enforce_scopes: true
  
  # List of allowed scopes (only checked if enforce_scopes is true)
  allowed_scopes:
    - core
    - ui
    - api
    - docs
    - tests
    - ci
```

### Default Configuration

If `.sgca.yml` is absent, these defaults are used:

```yaml
default_type: chore
default_scope: null
max_summary_length: 72
rules:
  enforce_scopes: false
  allowed_scopes: null
```

### Customising File Classification

The tool automatically classifies files to suggest appropriate commit types. You can customise these patterns in `.sgca.yml`:

```yaml
# Files matching these patterns will be classified as test files
test_paths:
  - "test"
  - "spec"
  - "_test.rs"
  - ".test.rs"
  - "integration_tests/"

# Files matching these patterns will be classified as documentation
docs_paths:
  - ".md"
  - ".txt"
  - "doc/"
  - "README"
  - "CHANGELOG"

# Files matching these patterns will be classified as CI/CD configuration
ci_paths:
  - ".github/workflows/"
  - ".gitlab-ci"
  - "Jenkinsfile"
  - ".circleci"
  - "travis"
  - ".drone"
  - "azure-pipelines"
  - ".azure-pipelines/"

# Files matching these patterns will be classified as build configuration
build_paths:
  - "Cargo.toml"
  - "Cargo.lock"
  - "package.json"
  - "Makefile"
  - "build.gradle"
  - "pom.xml"
  - "setup.py"
```

**Note:** Pattern matching uses simple substring matching (case-sensitive). These lists are optional — if omitted, the tool falls back to built-in heuristics.

## Commit Type Detection

The tool detects changes and suggests the appropriate commit type:

| Type | Description | Example |
|------|-------------|---------|
| **feat** | New feature | Added user authentication API |
| **fix** | Bug fix | Fixed memory leak in parser |
| **docs** | Documentation only | Updated README with setup instructions |
| **style** | Formatting/whitespace | Reformatted code to follow style guide |
| **refactor** | Code refactoring | Extracted common logic into helper function |
| **perf** | Performance improvement | Optimised search algorithm |
| **test** | Test additions/changes | Added unit tests for edge cases |
| **ci** | CI/CD configuration | Added GitHub Actions workflow |
| **build** | Build system changes | Upgraded dependencies in Cargo.toml |
| **chore** | Other changes | Updated .gitignore |

## Examples

### Example 1: Mixed Changes

Stage changes in feature code, tests, and documentation:
```sh
git add src/auth.rs tests/auth_test.rs README.md
sgca commit
```

Output:
```
=== Suggested commit messages ===

--- Option 1 ---
Files: README.md
docs: README.md

README.md: +15 / -3

--- Option 2 ---
Files: tests/auth_test.rs
test: auth_test.rs

tests/auth_test.rs: +42 / -0

--- Option 3 ---
Files: src/auth.rs
feat: auth.rs

src/auth.rs: +128 / -15

Choose one of the above messages or customise as needed.
```

### Example 2: Single File Change

Stage a dependency update:
```sh
git add Cargo.toml
sgca commit
```

Output:
```
=== Suggested commit messages ===

build: Cargo.toml

Cargo.toml: +2 / -1
```

## Architecture

### Key Components

- **`diff_parser`** — Parses Git diffs and detects change types based on file patterns and content analysis
- **`classifier`** — Trait-based file classification system (supports custom implementations)
- **`config`** — Loads and manages `.sgca.yml` configuration with sensible defaults
- **`commit`** — Orchestrates the suggestion generation and output formatting

### Design Principles

The codebase follows SOLID principles:
- **Single Responsibility** — Each module has a clear, focused purpose
- **Open/Closed** — The `FileClassifier` trait allows new classification strategies without modifying core logic
- **Liskov Substitution** — Any classifier implementation can replace another
- **Interface Segregation** — Focused trait interfaces with minimal methods
- **Dependency Inversion** — Dependencies are injected, not hardcoded

## Contributing

We welcome contributions! Please:

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/your-feature`)
3. Make your changes and add tests
4. Commit using conventional commits (`sgca commit` helps!)
5. Push to your branch
6. Open a pull request

Please ensure:
- All tests pass (`cargo test`)
- Code compiles without warnings (`cargo build --release`)
- Documentation is updated if needed
- UK English spelling is used in comments and docs

## Roadmap

- [ ] Support for glob and regex patterns in file classification
- [ ] Integration with Git hooks (pre-commit automation)
- [ ] Machine learning model for smarter commit type detection
- [ ] Multi-language support for commit message generation
- [ ] Web UI for commit message review and editing
- [ ] Linting of existing commit history against team standards

## License

MIT — See LICENSE file for details

## Support

For issues, feature requests, or questions:
- Open an issue on GitHub
- Check existing documentation in [USAGE.md](USAGE.md)

## Acknowledgements

Built with:
- [Rust](https://www.rust-lang.org/)
- [Clap](https://docs.rs/clap/) — Command-line argument parsing
- [Serde](https://serde.rs/) — Serialisation framework
- [Anyhow](https://docs.rs/anyhow/) — Error handling
