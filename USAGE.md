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
