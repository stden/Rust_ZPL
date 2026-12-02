# Repository Guidelines
This repository delivers a Rust CLI for converting ZPL labels to PNG. It also contains `zebrash/`, a mature third-party Go library for ZPL rendering (based on BinaryKits.Zpl).

## Project Structure & Module Organization
- `src/main.rs` hosts the `rust_zpl` CLI: argument parsing, ZPL parsing, and raster rendering.
- `src/lib.rs` contains the reusable parser with unit tests; extend the library before touching the binary.
- `examples/*.zpl` offer realistic labels for manual or automated checks.
- `resources/DejaVuSans.ttf` is the embedded font—update the include path if assets change.
- `zebrash/` is a full-featured Go ZPL rendering library (independent codebase, not directly related to Rust implementation).

## Build, Test, and Development Commands
- `cargo build` or `cargo check` for fast validation during development.
- `cargo run -- --input examples/hello_world.zpl --output /tmp/hello.png` to exercise the CLI locally.
- `cargo build --release` for shipping binaries; outputs land in `target/release/`.
- `cargo test` runs all unit tests (19 tests in `src/lib.rs`).
- `cargo test -- --show-output` for verbose test output.
- `cargo clippy -- -D warnings` and `cargo fmt` must pass before sending changes.

## Coding Style & Naming Conventions
- Defer to `rustfmt` (4-space indents); functions and modules use `snake_case`, types use `PascalCase`, constants use `SCREAMING_SNAKE_CASE`.
- Scope new functionality inside modules rather than expanding `main.rs`; expose well-documented APIs from `lib.rs` with Rust doc comments.
- Mirror existing flag names and short options when extending the CLI to maintain clap consistency.

## Testing Guidelines
- Add unit tests beside the code in `src/lib.rs` using the `#[test]` pattern (`test_*` naming).
- For CLI regressions, document manual test steps using `examples/` inputs and saved PNGs.
- Run `cargo test` (or `cargo test -- --show-output`) to verify all tests pass.
- Test round-trip conversions: parse → generate → parse for ZPL documents.

## Commit & Pull Request Guidelines
- Follow the existing log style: capitalized imperative summaries with optional scope, e.g., "Add parser guard for empty labels (#123)".
- Reference related issues in the body, list functional changes, and note any new example files or assets.
- Before requesting review, confirm `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test` all pass.
- Attach sample command outputs or generated PNG paths when the change affects rendering so reviewers can verify quickly.
