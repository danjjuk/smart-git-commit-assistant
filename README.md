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
Create a `.sgca.yml` file in your project root. Example:
```yaml
default_type: feat
default_scope: core
max_summary_length: 72
```

## Usage
See [USAGE.md](USAGE.md) for detailed usage instructions.

## Contributing
Pull requests are welcome! Please open an issue first to discuss major changes.

## License
MIT
