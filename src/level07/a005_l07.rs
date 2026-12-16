use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a005_l07.txt").unwrap();
    let selected: fn(&mut rand_core::OsRng) -> p256::ecdsa::SigningKey =
        match value.trim().parse::<usize>().unwrap() {
            256 => p256::ecdsa::SigningKey::random,
            _ => panic!("Unsupported width"),
        };
    use p256::ecdsa::{
        signature::{Signer, Verifier},
        Signature,
    };
    let sk = selected(&mut rand_core::OsRng);
    let sig: Signature = sk.sign(MESSAGE);
    sk.verifying_key().verify(MESSAGE, &sig).unwrap();
    assert!(sk.verifying_key().verify(CHANGED, &sig).is_err());
}
