# Contributing to Vibrain Commander

Thank you for your interest in contributing to **Vibrain Commander**!

## Development Setup

1. Follow [doc/01-setup-windows.md](doc/01-setup-windows.md) to install Rust (`stable-x86_64-pc-windows-msvc`) and Visual Studio C++ Build Tools.
2. Fork and clone the repository.
3. Run tests to verify your setup:
   ```powershell
   cargo test
   ```

## Guidelines

- Keep `cargo test` passing with **0 warnings** (`cargo clippy` clean where possible).
- Keep filesystem / SFTP logic decoupled from `egui` rendering (see [doc/03-architecture.md](doc/03-architecture.md)) so core operations remain unit-testable.
- Update relevant documentation in `doc/` when adding new features or keybindings.
- Open a clear Pull Request describing what changed and how it was tested.
