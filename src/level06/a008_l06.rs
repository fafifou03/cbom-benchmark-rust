use crate::*;
#[path = "a008_l06_source.rs"]
mod source;
pub fn run() {
    use ed25519_dalek::{Signer, Verifier};
    let k = source::select()(&random::<32>());
    let sig = k.sign(MESSAGE);
    k.verifying_key().verify(MESSAGE, &sig).unwrap();
    assert!(k.verifying_key().verify(CHANGED, &sig).is_err());
}
