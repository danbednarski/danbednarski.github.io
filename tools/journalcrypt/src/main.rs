//! journalcrypt - encrypt/decrypt for the journal pipeline.
//!
//!   echo "plaintext" | JOURNAL_PASSPHRASE=... journalcrypt encrypt   # -> base64 on stdout
//!   journalcrypt decrypt < blob.b64                                   # -> plaintext on stdout
//!
//! Shares the exact crypto module the worker uses, so the on-disk format matches.

use std::io::{Read, Write};

use base64::{engine::general_purpose::STANDARD, Engine as _};

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "encrypt".to_string());

    let pass = std::env::var("JOURNAL_PASSPHRASE").unwrap_or_default();
    if pass.len() < 8 {
        eprintln!("journalcrypt: set JOURNAL_PASSPHRASE (>= 8 chars; use something long)");
        std::process::exit(1);
    }

    let mut input = Vec::new();
    if std::io::stdin().read_to_end(&mut input).is_err() {
        eprintln!("journalcrypt: failed to read stdin");
        std::process::exit(1);
    }

    match mode.as_str() {
        "encrypt" => {
            let blob = journalcrypto::encrypt(&input, pass.as_bytes());
            let mut out = std::io::stdout();
            let _ = out.write_all(STANDARD.encode(blob).as_bytes());
            let _ = out.write_all(b"\n");
        }
        "decrypt" => {
            let cleaned: Vec<u8> = input.into_iter().filter(|b| !b.is_ascii_whitespace()).collect();
            let blob = match STANDARD.decode(cleaned) {
                Ok(b) => b,
                Err(_) => {
                    eprintln!("journalcrypt: input is not valid base64");
                    std::process::exit(1);
                }
            };
            match journalcrypto::decrypt(&blob, pass.as_bytes()) {
                Ok(pt) => {
                    let _ = std::io::stdout().write_all(&pt);
                }
                Err(e) => {
                    eprintln!("journalcrypt: {e}");
                    std::process::exit(1);
                }
            }
        }
        other => {
            eprintln!("journalcrypt: unknown mode '{other}' (use 'encrypt' or 'decrypt')");
            std::process::exit(2);
        }
    }
}
