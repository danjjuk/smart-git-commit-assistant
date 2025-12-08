# smart-git-commit-assistant
A privacy-first, local AI tool that generates perfect commit messages and enforces team standards.

## Features
- Generates high-quality commit messages based on staged changes
- Enforces team commit message standards
- Runs entirely locally for privacy

## Getting Started

### Prerequisites
- Rust (https://rustup.rs/)
- Git

### Installation
1. Clone this repository:
   ```sh
   git clone https://github.com/your-org/smart-git-commit-assistant.git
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

### Configuration
Create a `.sgca.yml` file in your project root. The tool will use sensible defaults if the file is missing.

**Example `.sgca.yml`:**
```yaml
# Default commit type to use
default_type: feat

# Default scope for commits (optional)
default_scope: core

# Maximum summary length for commit messages
max_summary_length: 72

# Commit message validation rules
rules:
  # Enforce scope usage in commits
  enforce_scopes: false
  
  # Allowed scopes for commits (optional)
  allowed_scopes:
    - core
    - ui
    - api
    - docs
```

**Default Configuration** (used if `.sgca.yml` is not present):
```yaml
default_type: chore
default_scope: null
max_summary_length: 72
rules:
  enforce_scopes: false
  allowed_scopes: null
```

Note: The assistant also supports configurable path pattern lists used to classify files
when determining commit types (tests, docs, CI, or build changes). Patterns use simple
substring matching by default. Example keys you can add to `.sgca.yml`:

```yaml
# Path pattern lists (substring matching)
test_paths:
   - "test"
   - "spec"
   - "_test.rs"
   - ".test.rs"

docs_paths:
   - ".md"
   - ".txt"
   - "doc/"
   - "README"

ci_paths:
   - ".github/workflows/"
   - ".gitlab-ci"
   - "Jenkinsfile"
   - ".circleci"
   - "travis"
   - ".drone"
   - "azure-pipelines"
   - ".azure-pipelines/"

build_paths:
   - "Cargo.toml"
   - "package.json"
   - "Makefile"
   - "build.gradle"
   - "pom.xml"
   - "setup.py"
   - ".lock"
```

These lists are optional — the tool will fall back to built-in heuristics when keys
are omitted. If you need glob or regex matching instead of substring checks, let me
know and I can add support for that.
## Usage
See [USAGE.md](USAGE.md) for detailed usage instructions.

## Contributing
Pull requests are welcome! Please open an issue first to discuss major changes.

## License
MIT
