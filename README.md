# Rust Secret Cipher CLI

A simple Rust CLI tool that implements a **Caesar cipher** to encrypt and decrypt text. This project demonstrates building a Rust library with reusable functions and a command-line interface using [`clap`](https://crates.io/crates/clap).  

---

## Features

- Encrypt ASCII text using a Caesar cipher with a user-defined shift.
- Decrypt text encrypted with the Caesar cipher.
- Supports uppercase and lowercase letters; non-alphabetic characters are preserved.
- Handles any shift value safely (automatically normalizes large shifts).
- CLI interface with subcommands for encryption and decryption.

---

## Installation

Make sure you have [Rust](https://www.rust-lang.org/tools/install) installed. Then clone the repository:

```bash
git clone https://github.com/Lyes-Boudjabout/rust-secret-cipher-cli.git
cd rust-secret-cipher-cli
cargo build --release
```

---

## Usage

Run the CLI using Cargo:

### Encrypt text

```bash
cargo run -- encrypt --text "Hello, World!" --shift 3
```

Output:

```
Encrypted: Khoor, Zruog!
```

### Decrypt text

```bash
cargo run -- decrypt --text "Khoor, Zruog!" --shift 3
```

Output:

```
Decrypted: Hello, World!
```

---

## Project Structure

```
rust-secret-cipher-cli/
├── Cargo.toml           # Project metadata and dependencies
├── src/
│   ├── lib.rs           # Library with `encrypt` and `decrypt` functions
│   └── main.rs          # CLI entry point
└── README.md
```

* `lib.rs` contains reusable library code.
* `main.rs` implements the CLI using `clap` and calls the library functions.

---

## Development

Run tests:

```bash
cargo test
```

Add more functionality by extending `lib.rs` or enhancing the CLI in `main.rs`.

---

## Dependencies

* [clap](https://crates.io/crates/clap) – for building the CLI interface.

---

## License

This project is licensed under the MIT License.