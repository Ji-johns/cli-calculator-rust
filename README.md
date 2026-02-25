# CLI Calculator

A command-line calculator built with Rust that supports basic arithmetic operations.

## Features

- Addition (+)
- Subtraction (-)
- Multiplication (*)
- Division (/)
- Modulo (%)
- Power (^)
- Error handling (division by zero, invalid operators, invalid numbers)
- Comprehensive unit tests

## Usage

```bash
cargo run -- <number1> <operator> <number2>
```

### Examples

```bash
cargo run -- 15 + 7        # Output: 15 + 7 = 22
cargo run -- 100 / 4       # Output: 100 / 4 = 25
cargo run -- 2 ^ 10        # Output: 2 ^ 10 = 1024
cargo run -- 10 % 3        # Output: 10 % 3 = 1
```

## Testing

Run the test suite:

```bash
cargo test
```

## Building

### Debug build:
```bash
cargo build
```

### Release build (optimized):
```bash
cargo build --release
./target/release/cli_calculator 25 * 4
```

## Project Structure

```
cli_calculator/
├── Cargo.toml          # Project manifest
└── src/
    └── main.rs         # Main source code with calculator logic and tests
```

## Learning Resources

See the comprehensive concept explanation document for detailed information about all Rust programming concepts used in this project.
