//! Password-based authenticated encryption.
//!
//! Format (raw bytes, before any base64):
//!   [ salt: 16 ][ nonce: 12 ][ AES-256-GCM ciphertext + 16-byte tag ]
//!
//! key = Argon2id(password, salt)  (default params: m=19456 KiB, t=2, p=1)
//!
//! AES-256-GCM is authenticated, so a wrong passphrase fails the tag check and
//! `decrypt` returns Err rather than garbage. Security rests entirely on the
//! passphrase: use something long and high-entropy.

use aes_gcm::{aead::Aead, Aes256Gcm, Key, KeyInit, Nonce};
use argon2::Argon2;

const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const TAG_LEN: usize = 16;

fn derive_key(password: &[u8], salt: &[u8]) -> Result<[u8; 32], &'static str> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(password, salt, &mut key)
        .map_err(|_| "key derivation failed")?;
    Ok(key)
}

/// Decrypt a blob produced by `encrypt`. Returns Err on a wrong passphrase or
/// tampered ciphertext (GCM tag mismatch). Wasm-safe: no RNG required.
pub fn decrypt(blob: &[u8], password: &[u8]) -> Result<Vec<u8>, &'static str> {
    if blob.len() < SALT_LEN + NONCE_LEN + TAG_LEN {
        return Err("ciphertext too short");
    }
    let (salt, rest) = blob.split_at(SALT_LEN);
    let (nonce, ct) = rest.split_at(NONCE_LEN);
    let key = derive_key(password, salt)?;
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key));
    cipher
        .decrypt(Nonce::from_slice(nonce), ct)
        .map_err(|_| "bad passphrase")
}

/// Encrypt `plaintext` under `password`. Only compiled when the `encrypt`
/// feature is enabled (macOS CLI), keeping `getrandom` out of the wasm worker.
#[cfg(feature = "encrypt")]
pub fn encrypt(plaintext: &[u8], password: &[u8]) -> Vec<u8> {
    use rand_core::{OsRng, RngCore};
    let mut salt = [0u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);
    let mut nonce = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce);

    let key = derive_key(password, &salt).expect("key derivation failed");
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key));
    let ct = cipher
        .encrypt(Nonce::from_slice(&nonce), plaintext)
        .expect("encryption failed");

    let mut out = Vec::with_capacity(SALT_LEN + NONCE_LEN + ct.len());
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&ct);
    out
}

#[cfg(all(test, feature = "encrypt"))]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let blob = encrypt(b"# secret journal\nhello", b"correct horse battery staple");
        let pt = decrypt(&blob, b"correct horse battery staple").unwrap();
        assert_eq!(pt, b"# secret journal\nhello");
        assert!(decrypt(&blob, b"wrong").is_err());
    }
}
