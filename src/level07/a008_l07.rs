use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a008_l07.txt").unwrap();
    let selected: fn(&[u8; 32]) -> ed25519_dalek::SigningKey =
        match value.trim().parse::<usize>().unwrap() {
            256 => ed25519_dalek::SigningKey::from_bytes,
            _ => panic!("Unsupported width"),
        };
    use ed25519_dalek::{Signer, Verifier};
    let k = selected(&random::<32>());
    let sig = k.sign(MESSAGE);
    k.verifying_key().verify(MESSAGE, &sig).unwrap();
    assert!(k.verifying_key().verify(CHANGED, &sig).is_err());
}
