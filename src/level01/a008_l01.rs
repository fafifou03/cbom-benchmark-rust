use crate::*;
pub fn run() {
    use ed25519_dalek::{Signer, Verifier};
    let k = ed25519_dalek::SigningKey::from_bytes(&random::<32>());
    let sig = k.sign(MESSAGE);
    k.verifying_key().verify(MESSAGE, &sig).unwrap();
    assert!(k.verifying_key().verify(CHANGED, &sig).is_err());
}
