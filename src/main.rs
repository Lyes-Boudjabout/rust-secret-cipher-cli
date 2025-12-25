// src/main.rs
use clap::{Parser, Subcommand};
use rust_secret_cipher_cli::{decrypt, encrypt}; // Import from lib.rs

#[derive(Parser)]
#[command(name = "SecretCipher")]
#[command(about = "A simple Caesar cipher CLI in Rust", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Encrypt {
        #[arg(short, long)]
        text: String,
        #[arg(short, long)]
        shift: u8,
    },
    Decrypt {
        #[arg(short, long)]
        text: String,
        #[arg(short, long)]
        shift: u8,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Encrypt { text, shift } => {
            let encrypted = encrypt(text, *shift);
            println!("Encrypted: {}", encrypted);
        }
        Commands::Decrypt { text, shift } => {
            let decrypted = decrypt(text, *shift);
            println!("Decrypted: {}", decrypted);
        }
    }
}
