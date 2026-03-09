# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

fake-log - A Rust CLI tool that continuously prints various types of logs to make it look like you're working.

## Commands

```bash
# Build the project
cargo build

# Run the project
cargo run

# Run in release mode
cargo run --release

# Check for errors (faster than build)
cargo check

# Run tests
cargo test
```

## Architecture

The project has the following structure:

- `src/main.rs` - Entry point with CLI argument parsing using clap
- `src/logs/mod.rs` - Log types enum and LogGenerator trait
- `src/logs/nginx.rs` - Nginx access log generator
- `src/logs/pip.rs` - pip install log generator
- `src/logs/npm.rs` - npm install log generator
- `src/logs/docker.rs` - Docker pull log generator

## CLI Options

- `-V, --version` - Show version
- `-h, --help` - Show help
- `-L, --list` - Show available log types
- `--log-type <TYPE>` - Choose log type (default: nginx)

## Supported Log Types

- nginx - Nginx access logs
- pip - pip install logs
- npm - npm install logs
- docker - Docker pull logs
