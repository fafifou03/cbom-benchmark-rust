use crate::*;
pub fn run() {
    let registry: [(u16, fn(&[u8; 32]) -> ed25519_dalek::SigningKey); 1] =
        [(1, ed25519_dalek::SigningKey::from_bytes)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    use ed25519_dalek::{Signer, Verifier};
    let k = selected(&random::<32>());
    let sig = k.sign(MESSAGE);
    k.verifying_key().verify(MESSAGE, &sig).unwrap();
    assert!(k.verifying_key().verify(CHANGED, &sig).is_err());
}
