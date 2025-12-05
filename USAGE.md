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
Create a `.sgca.yml` file in your project root. Example:
```yaml
default_type: feat
default_scope: core
max_summary_length: 72
```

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
