# Project Stack

- **Engine**: [Bevy](https://bevyengine.org/) `0.20.1`
- **Language**: [Rust](https://www.rust-lang.org/) `2024` edition
- **Architecture**: Bevy ECS (Components, Resources, Systems, States)

# Project Map

- `src/main.rs`: Application entry point and system registration.
- `src/entities.rs`: Component and entity definitions.
- `src/systems.rs`: Core game logic and systems.
- `src/game_state.rs`: Game state management.
- `src/splash_page.rs`: UI/Splash screen logic.
- `specs/`: Specification documents following spec-driven design.

# Commands

- **Build**: `cargo build`
- **Check**: `cargo check`
- **Test**: `cargo test`
- **Format**: `cargo fmt`
- **Lint**: `cargo clippy`

# Coding Rules

- **ECS Patterns**: Adhere to standard Bevy ECS patterns for components, resources, and systems.
- **Modularity**: Keep components in `entities.rs` and systems in `systems.rs` unless complexity dictates otherwise.
- **Spec-Driven**: Implementation must strictly follow the specifications defined in `specs/`.

# Agents

This project utilizes specialized agents to perform various tasks.

## Agent Types

| Name | Role | Capabilities |
| :--- | :--- | :--- |
| `scout` | Exploratory research | `read`, `find`, `grep`, `glob`, `ast_grep`, `web_search` |
| `reviewer` | Code quality & security | `read`, `find`, `grep`, `glob`, `bash`, `lsp`, `web_search`, `ast_grep` |
| `security-reviewer` | Vulnerability discovery | `read`, `find`, `grep`, `glob`, `lsp`, `ast_grep` |
| `task` | General purpose | Full agent capabilities |
| `sonic` | Mechanical updates | Low-reasoning, strictly mechanical tasks |

## Communication

Agents communicate and are managed via the following URI protocols:

- `agent://<id>`: Accesses the output and state of a running agent.
- `proc://<id>`: Accesses the status or streams of a background process or agent.

## Instructions for Agents

1. **Verify with LSP**: Use `lsp` for all code intelligence tasks (definitions, references, etc.).
2. **Verify with Cargo**: After any modification, run `cargo check` to ensure correctness.
3. **Follow Specs**: Always consult the relevant `.md` files in `specs/` before implementing new features.
4. **Maintain Consistency**: Use existing patterns for component definition and system registration.
