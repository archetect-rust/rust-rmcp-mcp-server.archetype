# xtask - Build Automation

This crate provides build automation commands for {{ project-name }}.

## Usage

```bash
# Install the server binary
cargo xtask install

# Build release binary
cargo xtask build

# Build with all features
cargo xtask build --full

# Run tests
cargo xtask test

# Run only unit tests
cargo xtask test --unit

# Run only integration tests
cargo xtask test --integration

# Run the server
cargo xtask run -- stdio

# Check code
cargo xtask check

# Run clippy lints
cargo xtask clippy

# Format code
cargo xtask fmt

# Check formatting only
cargo xtask fmt --check
```

## Available Commands

| Command   | Description                          |
|-----------|--------------------------------------|
| `install` | Install the binary to ~/.cargo/bin   |
| `run`     | Run the server with arguments        |
| `test`    | Run tests (unit, integration, or both) |
| `build`   | Build release binary                 |
| `check`   | Check code without building          |
| `clippy`  | Run clippy lints                     |
| `fmt`     | Format code                          |

## Adding New Commands

To add a new xtask command:

1. Add a new variant to the `Commands` enum in `src/main.rs`
2. Implement the command handler in the `match` block
3. Document the command in this README
