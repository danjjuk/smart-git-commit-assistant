# Usage Guide

## Installation

### From Source

1. Clone the repository:
   ```sh
   git clone https://github.com/danjjuk/smart-git-commit-assistant.git
   cd smart-git-commit-assistant
   ```

2. Build with Cargo:
   ```sh
   cargo build --release
   ```

3. Add the binary to your PATH or install globally:
   ```sh
   cargo install --path .
   ```

   After installation, you can use `sgca` from any project directory.

## Basic Workflow

### Generate Commit Messages

### Generating commit messages, PR descriptions and changelogs

New generation commands let you create:
- Full conventional commit messages (header, body, footer)
- PR descriptions (title, summary, changes, testing notes, related issues)
- Changelog entries grouped by commit type

Example usage:

```sh
# Suggest a commit message from staged changes
sgca generate commit

# Generate a PR body from the last 5 commits
sgca generate pr --from-commits HEAD~5..HEAD

# Emit an "Unreleased" changelog section since the last tag
sgca generate changelog --since-tag v1.2.0
```

These behaviors are configurable via `.sgca.yml` using `commit_template`, `pr_template`, and `changelog_template`.

## Generate Commit Messages

1. **Stage your changes:**
   ```sh
   git add src/feature.rs tests/feature_test.rs
   ```

2. **Get commit suggestions:**
   ```sh
   sgca commit
   ```

3. **Review suggestions:**
   The tool groups changes by type and suggests appropriate commit messages.

4. **Create your commit:**
   Choose one of the suggestions or customise it further:
   ```sh
   git commit -m "feat: add authentication module"
   ```

## Commands

### `sgca commit`

Analyses staged changes and suggests conventional commit messages.

**Usage:**
```sh
sgca commit
```

**What it does:**
- Retrieves the staged Git diff
- Classifies files by change type (test, docs, build, CI, code)
- Groups changes by detected type
- Generates a commit message for each group
- Displays suggestions in priority order

**Example output with multiple file types:**
```
=== Suggested commit messages ===

--- Option 1 ---
Files: src/parser.rs, src/lexer.rs
feat: parser and lexer improvements

src/parser.rs: +89 / -34
src/lexer.rs: +56 / -12

--- Option 2 ---
Files: tests/parser_test.rs
test: add parser tests

tests/parser_test.rs: +142 / -0

--- Option 3 ---
Files: README.md
docs: update installation instructions

README.md: +15 / -8

Choose one of the above messages or customise as needed.
```

**Example output with single file type:**
```
=== Suggested commit messages ===

build: update Cargo.toml

Cargo.toml: +3 / -1
```

### `sgca lint`

Validates existing commit messages against team standards (experimental).

**Usage:**
```sh
sgca lint
```

## Configuration

### What is `.sgca.yml`?

A YAML configuration file that customises how the tool classifies files and generates messages. Place it in your project root.

### Minimal Configuration

```yaml
default_type: feat
default_scope: api
max_summary_length: 72
```

### Complete Configuration Example

```yaml
# Default commit type for ambiguous changes
default_type: chore

# Default scope (prepended to commit messages if set)
default_scope: core

# Maximum length for commit message summaries (conventional: 50–72 chars)
max_summary_length: 72

# Validation rules
rules:
  # Require all commits to include a scope
  enforce_scopes: true
  
  # List of allowed scopes (only checked if enforce_scopes is true)
  allowed_scopes:
    - core
    - api
    - ui
    - docs
    - tests
    - ci
    - build
```

### File Classification Patterns

Customise how files are classified by type. This determines which commit message suggestion is offered.

```yaml
# Files matching these patterns suggest a "test" commit
test_paths:
  - "test"
  - "spec"
  - "_test.rs"
  - ".test.js"
  - "tests/"

# Files matching these patterns suggest a "docs" commit
docs_paths:
  - ".md"
  - ".rst"
  - ".txt"
  - "doc/"
  - "docs/"
  - "README"

# Files matching these patterns suggest a "ci" commit
ci_paths:
  - ".github/workflows/"
  - ".gitlab-ci"
  - "Jenkinsfile"
  - ".circleci"
  - "travis"
  - ".drone"
  - "azure-pipelines"

# Files matching these patterns suggest a "build" commit
build_paths:
  - "Cargo.toml"
  - "Cargo.lock"
  - "package.json"
  - "package-lock.json"
  - "Makefile"
  - "CMakeLists.txt"
  - "build.gradle"
  - "pom.xml"
```

**Pattern Matching Details:**
- Uses simple **substring matching** (case-sensitive)
- A file matches if the pattern appears anywhere in the path
- Example: pattern `test` matches `src/test/helpers.rs`, `tests/unit_test.rs`, `testing/index.ts`
- These lists are optional; if omitted, built-in heuristics are used as fallback

### Default Settings

If no `.sgca.yml` exists, these defaults are used:

```yaml
default_type: chore
default_scope: null
max_summary_length: 72
rules:
  enforce_scopes: false
  allowed_scopes: null

# Default path patterns
test_paths:
  - test
  - spec
  - _test.rs

docs_paths:
  - .md
  - .txt
  - doc/
  - README

ci_paths:
  - .github/workflows/
  - .gitlab-ci
  - Jenkinsfile
  - .circleci
  - travis
  - .drone
  - azure-pipelines

build_paths:
  - Cargo.toml
  - package.json
  - Makefile
  - pom.xml
  - setup.py
```

## Commit Types

The tool recognises 10 conventional commit types:

| Type | Use When | Example |
|------|----------|---------|
| **feat** | Adding a new feature | "feat: add user authentication" |
| **fix** | Fixing a bug or issue | "fix: resolve null pointer exception" |
| **docs** | Documentation changes only | "docs: update API reference" |
| **style** | Code style/formatting changes | "style: reformat code to match linter" |
| **refactor** | Code refactoring (no functional change) | "refactor: simplify payment logic" |
| **perf** | Performance improvements | "perf: optimise database queries" |
| **test** | Adding or updating tests | "test: add integration tests" |
| **ci** | CI/CD configuration changes | "ci: add GitHub Actions workflow" |
| **build** | Build system or dependency changes | "build: upgrade to Rust 1.75" |
| **chore** | Other changes (cleanup, updates) | "chore: update dependencies" |

## Usage Patterns

### Scenario 1: Single Change Type

You're fixing a bug in core logic:

```sh
git add src/core/parser.rs
sgca commit
```

Output:
```
fix: core/parser.rs

src/core/parser.rs: +18 / -5
```

You can now commit:
```sh
git commit -m "fix: resolve parsing error on empty input"
```

### Scenario 2: Multiple Change Types

You're adding a feature, test, and updating documentation:

```sh
git add src/feature.rs tests/feature_test.rs docs/api.md
sgca commit
```

Output:
```
=== Suggested commit messages ===

--- Option 1 ---
Files: src/feature.rs
feat: feature.rs

src/feature.rs: +156 / -0

--- Option 2 ---
Files: tests/feature_test.rs
test: feature_test.rs

tests/feature_test.rs: +89 / -0

--- Option 3 ---
Files: docs/api.md
docs: api.md

docs/api.md: +42 / -5

Choose one of the above messages or customise as needed.
```

You might group these into a single feat commit:
```sh
git commit -m "feat: add new feature with tests and documentation"
```

Or create separate commits:
```sh
git commit -m "feat: add new feature"
git reset HEAD tests/feature_test.rs docs/api.md
git commit -m "test: add feature tests"
git add docs/api.md
git commit -m "docs: update API documentation"
```

### Scenario 3: Build or CI Changes

You're updating dependencies and adding a GitHub Actions workflow:

```sh
git add Cargo.toml .github/workflows/ci.yml
sgca commit
```

Output:
```
=== Suggested commit messages ===

--- Option 1 ---
Files: .github/workflows/ci.yml
ci: ci.yml

.github/workflows/ci.yml: +48 / -0

--- Option 2 ---
Files: Cargo.toml
build: Cargo.toml

Cargo.toml: +5 / -3

Choose one of the above messages or customise as needed.
```

You can create a single combined commit:
```sh
git commit -m "ci: add GitHub Actions workflow and update dependencies"
```

## Troubleshooting

### "No staged changes"

Make sure you've staged your changes:
```sh
git add <files>
git status  # verify changes are staged (green)
sgca commit
```

### Tool Always Suggests the Same Type

If suggestions seem incorrect, check your `.sgca.yml` file:
- Verify path patterns match your project structure
- Consider adding custom patterns for your file types
- Example: if tests aren't detected as "test" type, add their path pattern to `test_paths`

### Message Seems Too Generic

The tool generates messages based on file types and content analysis. To get better suggestions:
1. Stage files of the same type together
2. Use custom scope settings in `.sgca.yml`
3. Adjust `default_type` to match your project conventions

### Scope Not Being Applied

If you expect a scope in the message but don't see one:
1. Check that `default_scope` is set in `.sgca.yml`
2. Verify syntax is correct (no extra spaces or colons)
3. Example correct format:
   ```yaml
   default_scope: api  # ✓ Correct
   default_scope: "api"  # Also correct
   # default_scope: : api  # ✗ Wrong — extra colon
   ```

### Configuration Not Being Read

The tool looks for `.sgca.yml` in your current working directory or project root. Ensure:
1. File is named exactly `.sgca.yml` (not `.sgca.yaml` or `sgca.yml`)
2. File is in the directory where you run the command
3. YAML syntax is valid (use a YAML validator if unsure)

## Tips & Best Practices

### 1. Stage Logically Related Changes

Group commits by logical unit, not by file type:
```sh
# Good: All changes for one feature
git add src/auth/login.rs src/auth/verify.rs

# Less ideal: Splitting a single feature across commits
git add src/auth/login.rs
sgca commit
git add src/auth/verify.rs
sgca commit
```

### 2. Use Scopes for Clarity

Set `default_scope` in `.sgca.yml` to add context:
```yaml
default_scope: auth
```

Result: `feat(auth): add login functionality`

### 3. Review Before Committing

Always review the suggested message:
```sh
sgca commit              # Review suggestion
git commit -m "YOUR_MESSAGE"  # Use or customise it
```

### 4. Customise for Your Project

Tailor path patterns to your project structure:
```sh
# Your tests are in "spec/" not "tests/"
test_paths:
  - spec

# Your docs are in "content/docs/" not "docs/"
docs_paths:
  - content/docs
```

### 5. Keep Commits Atomic

One feature = one commit (with test and doc updates):
```sh
git add src/feature.rs tests/feature_test.rs
sgca commit
git commit -m "feat: add feature [tested, documented]"
```

## Examples with Expected Output

### Example 1: Bug Fix
**Staged:** `src/utils/date.rs` (fixed date parsing bug)

```sh
$ sgca commit
fix: date.rs

src/utils/date.rs: +12 / -8
```

### Example 2: Feature with Tests
**Staged:** `src/auth.rs`, `tests/auth_test.rs`

```sh
$ sgca commit
=== Suggested commit messages ===

--- Option 1 ---
Files: src/auth.rs
feat: auth.rs

src/auth.rs: +234 / -0

--- Option 2 ---
Files: tests/auth_test.rs
test: auth_test.rs

tests/auth_test.rs: +156 / -0

Choose one of the above messages or customise as needed.
```

### Example 3: Documentation Update
**Staged:** `README.md`, `docs/api.md`

```sh
$ sgca commit
docs: api.md

README.md: +18 / -5
docs/api.md: +42 / -10
```

## Advanced Configuration

### Project-Specific Scopes

Enforce your project's scope standards:

```yaml
default_scope: null
rules:
  enforce_scopes: true
  allowed_scopes:
    - api
    - auth
    - database
    - ui
    - tests
    - docs
```

When `enforce_scopes: true`, the tool will validate that commits follow your approved scopes.

### Very Strict Message Length

For projects with strict conventions:

```yaml
max_summary_length: 50  # Restrict to 50 characters
```

Commit messages will be validated against this limit.

## Getting Help

- Check the [README.md](README.md) for architectural details
- Review `.sgca.yml` examples in this guide
- Open an issue on GitHub for bugs or feature requests
- Examine your Git staging area with `git status` before running the tool
