# Usage Guide for smart-git-commit-assistant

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
Create a `.sgca.yml` file in your project root. The tool uses sensible defaults if the file is missing.

**Full Configuration Example:**
```yaml
# Default commit type to use when suggestions are generated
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

**Minimal Configuration:**
```yaml
default_type: feat
max_summary_length: 72
```

If no `.sgca.yml` is present, the tool defaults to:
- `default_type`: chore
- `max_summary_length`: 72
- `rules.enforce_scopes`: false

Path pattern lists
------------------

You can optionally add path pattern lists to `.sgca.yml` to customize how files are
classified when the assistant decides commit types (for example, to identify tests
or CI configuration changes). These lists use simple substring matching by default.

Example:

```yaml
test_paths:
   - "test"
   - "spec"

docs_paths:
   - ".md"
   - "doc/"

ci_paths:
   - ".github/workflows/"
   - "azure-pipelines"

build_paths:
   - "Cargo.toml"
   - "package.json"
```

When a pattern matches a file path, that file is considered of the corresponding
type (test/docs/ci/build) for the purposes of commit-type detection. If you want
globs or regexes instead, I can add that support.

## Usage

### Suggest a Commit Message
1. Stage your changes:
   ```sh
   git add <files>
   ```
2. Run the assistant:
   ```sh
   cargo run -- commit
   # or, if installed globally
   sgca commit
   ```
3. Copy the suggested commit message and use it in your commit.

### Lint Commit Messages
To validate your commit history:
```sh
cargo run -- lint
# or
sgca lint
```

## Contributing
Pull requests are welcome! Please open an issue first to discuss major changes.

## License
MIT
