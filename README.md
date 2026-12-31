# CMDish

### Command-line Knowledge & Productivity Application.

CMDish is an open-source, cross-platform desktop application designed to help users discover, understand, construct, and organize command-line commands across different operating systems and shells.

Built with Rust and GTK4, CMDish provides a centralized environment for exploring command syntax, understanding command behavior, discovering practical examples, and improving command-line productivity.

The application follows an offline-first approach, making command-line knowledge accessible without requiring an internet connection.

## Core Features

| Feature | Description |
|---|---|
| Command Library | Explore an organized collection of command-line commands. |
| Command Explorer | Examine command syntax, arguments, options, and usage. |
| Command Search | Quickly find commands using intelligent search. |
| Command Builder | Construct commands using available arguments and options. |
| Command Explainer | Understand command behavior, syntax, and potential risks. |
| Command Examples | Explore practical examples and usage scenarios. |
| Command Comparison | Compare commands and alternative approaches. |
| Personal Collections | Organize favorites, collections, and personal notes. |
| Offline Documentation | Access command-line documentation without an internet connection. |

## Supported Platforms

| Platform | Command-line Environments |
|---|---|
| Linux | Bash, Zsh, and other supported shells |
| Windows | PowerShell and Command Prompt |
| macOS | Zsh, Bash, and other supported shells |

## Technology Stack

| Technology | Purpose |
|---|---|
| Rust | Core application development |
| GTK4 | Graphical user interface |
| gtk-rs | Rust bindings for GTK |
| SQLite | Local data storage |
| Serde | Data serialization and deserialization |
| TOML | Configuration and structured data |
| Markdown | Documentation and content |
| SQLite FTS5 | Full-text search |
| Cargo | Dependency and build management |

## Design Principles

- **Cross-platform:** Designed to support major desktop operating systems.
- **Offline-first:** Accessible command-line knowledge without mandatory internet connectivity.
- **User-focused:** Prioritizes clarity, usability, and productivity.
- **Structured knowledge:** Organizes commands, documentation, and examples.
- **Safety-conscious:** Highlights potentially destructive command operations.
- **Open-source:** Encourages transparency and community contributions.

## What CMDish Is Not

CMDish is not intended to replace existing command-line environments.

It is not a terminal emulator, shell interpreter, package manager, shell replacement, or integrated development environment (IDE).

Its primary purpose is to provide a dedicated environment for command-line knowledge and productivity.

## Getting Started

### Prerequisites

- Rust toolchain
- Cargo
- GTK4 development libraries
- Git

### Clone the Repository

```bash
git clone <repository-url>
cd CMDish
