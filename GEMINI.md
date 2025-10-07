# Project Overview

This project is a ZPL (Zebra Programming Language) to PNG converter written in Rust. It is a port of an existing Go implementation located in the `zebrash` directory. The goal of the project is to migrate the functionality of the Go-based `zebrash` tool to Rust and to achieve a 99.5% similarity with the Labelary reference implementation.

The project provides a command-line interface to convert ZPL files into PNG images, supporting various ZPL commands for text, graphics, and barcodes. The main Rust application is located in the `src` directory, with the CLI entry point in `src/main.rs` and the library code in `src/lib.rs`. The `src/main.rs` file uses the `clap` crate to parse command-line arguments, reads a ZPL file, parses it using the `ZplParser`, and then uses a `Drawer` to render the label as a PNG image. The `src/lib.rs` file defines the main library for the ZPL parser and converter, including the data structures for representing ZPL commands and documents, as well as a parser for converting ZPL strings into these structures.

The `zebrash` directory contains the original Go implementation, which is a library for rendering ZPL files as raster images. It is based on other open-source projects and provides a Go API for parsing and drawing ZPL labels.

The project is well-documented, with a detailed `README.md` file, a migration plan in `plan.md`, a roadmap in `ROADMAP.md`, contribution guidelines in `AGENTS.md`, and additional documentation in the `docs` directory. It also includes a comprehensive test suite, benchmarks, and tools for comparing the output with the Labelary online ZPL viewer.

# Building and Running

## Rust Application

**Build the project:**

The project includes a `build.sh` script that wraps the `cargo` command and unsets the `RUSTFLAGS` environment variable. This is the recommended way to build the project to avoid potential issues with Link Time Optimization (LTO).

```bash
./build.sh build --release
```

The executable will be located at `target/release/rust_zpl`.

**Run the application:**

```bash
./target/release/rust_zpl <INPUT_FILE> <OUTPUT_FILE> [OPTIONS]
```

**Run tests:**

```bash
./build.sh test
```

**Run benchmarks:**

```bash
./build.sh bench
```

## Go Module (zebrash)

The `zebrash` directory contains the original Go module. To build and run this module, you would typically use the `go` command.

**Build the Go module:**

```bash
cd zebrash
go build
```

**Run Go tests:**

```bash
cd zebrash
go test ./...
```

# Development Conventions

*   **Contribution Guidelines:** The `AGENTS.md` file provides a set of guidelines for contributors to the repository. It covers project structure, build and test commands, coding style, testing guidelines, and commit/pull request guidelines.
*   **Roadmap:** The `ROADMAP.md` file outlines the plan for improving the accuracy of the ZPL to PNG conversion. It is a key document for understanding the project's current state, planned improvements, and overall direction.
*   **Migration Plan:** The `plan.md` file outlines the plan for migrating the Go implementation to Rust. It is a key document for understanding the project's architecture and the migration process.
*   **Linting:** The project uses `cargo clippy` for linting. Run `./build.sh clippy -- -D warnings` to check the code.
*   **Formatting:** The project uses `cargo fmt` for code formatting. Run `./build.sh fmt` to format the code.
*   **Testing:** The project has a comprehensive test suite in the `tests` directory. All tests can be run with `./build.sh test`.
*   **Image Comparison:** The `compare_images.sh` script can be used to compare the output of the `rust_zpl` command with the images from Labelary. This is useful for regression testing.
*   **Continuous Integration:** The project uses GitHub Actions for CI/CD. The workflows are defined in the `.github/workflows` directory.