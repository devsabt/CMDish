# Contributing to CMDish

Thank you for your interest in contributing to CMDish.

CMDish is an open-source project, and contributions from the community help improve its functionality, documentation, reliability, and overall user experience.

We welcome contributions of all kinds, including code improvements, bug fixes, documentation, testing, and feature suggestions.

## Ways to Contribute

You can contribute to CMDish in several ways:

- **Bug Reports:** Identify and report unexpected behavior or application issues.
- **Feature Requests:** Suggest new functionality or improvements.
- **Code Contributions:** Implement features, fix bugs, or improve existing code.
- **Documentation:** Improve explanations, examples, and technical documentation.
- **Testing:** Help identify compatibility issues and verify application behavior.
- **Code Review:** Review proposed changes and provide constructive feedback.

## Before Contributing

Before starting work:

1. Check existing issues and pull requests to avoid duplicate work.
2. Review the project documentation.
3. For significant changes, open an issue to discuss the proposed approach.
4. Make sure your proposed contribution aligns with CMDish's goals and design principles.

## Development Environment

CMDish is developed using Rust and GTK4.

The development environment generally requires:

- Rust toolchain
- Cargo
- GTK4 development libraries
- Git

Clone the repository:

```bash
git clone https://github.com/devsabt/CMDish.git
cd CMDish
```

Build the application:

```bash
cargo build
```

Run the application:

```bash
cargo run
```

Run the test suite:

```bash
cargo test
```

## Contribution Guidelines

### Code Quality

- Follow established Rust conventions and idiomatic practices.
- Write clear, maintainable, and understandable code.
- Keep changes focused and avoid unnecessary modifications.
- Prefer appropriate abstractions over unnecessary complexity.
- Handle errors explicitly and avoid silently ignoring failures.
- Consider cross-platform compatibility when introducing changes.
- Avoid introducing unnecessary dependencies.

### Documentation

- Update documentation when changing existing functionality.
- Provide clear explanations for new features.
- Include practical examples where appropriate.
- Keep documentation consistent with actual application behavior.

### Testing

- Add or update tests when introducing new functionality.
- Verify that existing tests continue to pass.
- Test relevant edge cases.
- Consider platform-specific behavior when applicable.

## Submitting Changes

### 1. Fork the Repository

Create a fork of the CMDish repository on GitHub.

### 2. Create a Branch

Use a descriptive branch name:

```bash
git checkout -b feature/command-search
```

Examples:

```text
feature/command-builder
fix/search-filter
docs/installation-guide
refactor/command-library
```

### 3. Make Your Changes

Implement your contribution while following the project's development guidelines.

### 4. Test Your Changes

Run:

```bash
cargo fmt --check
cargo clippy
cargo test
```

Resolve relevant formatting, linting, and testing issues before submitting your changes.

### 5. Commit Your Changes

Use clear and descriptive commit messages.

Examples:

```text
feat: add command comparison
fix: resolve search filtering issue
docs: improve installation instructions
refactor: simplify command parsing
```

### 6. Open a Pull Request

Submit a pull request against the main development branch.

Your pull request should include:

- A clear description of the changes.
- The motivation behind the contribution.
- Related issue references, if applicable.
- Testing information.
- Screenshots for relevant graphical interface changes.

## Pull Request Guidelines

- Keep pull requests focused and reasonably sized.
- Avoid combining unrelated changes.
- Explain any breaking changes.
- Respond constructively to review feedback.
- Update your contribution when requested.
- Ensure that submitted code does not introduce unrelated regressions.

## Reporting Issues

When reporting a bug, include:

- A clear description of the problem.
- Steps to reproduce the issue.
- Expected behavior.
- Actual behavior.
- Operating system and relevant environment details.
- Error messages or screenshots, when available.

For feature requests, explain the proposed functionality and the problem it addresses.

## Community Standards

All contributors are expected to maintain a respectful and constructive environment.

Please review [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

## License

By submitting a contribution to CMDish, you agree that your contributions will be distributed under the project's MIT License.

You retain the copyright to your contributions.

## Questions

For general questions or assistance, see [SUPPORT.md](SUPPORT.md).

Thank you for helping improve CMDish!
