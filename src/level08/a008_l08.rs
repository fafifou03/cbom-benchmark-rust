use crate::*;
fn dispatch(resolve: &dyn Fn() -> fn(&[u8; 32]) -> ed25519_dalek::SigningKey) {
    let selected = resolve();
    use ed25519_dalek::{Signer, Verifier};
    let k = selected(&random::<32>());
    let sig = k.sign(MESSAGE);
    k.verifying_key().verify(MESSAGE, &sig).unwrap();
    assert!(k.verifying_key().verify(CHANGED, &sig).is_err());
}
pub fn run() {
    dispatch(&|| ed25519_dalek::SigningKey::from_bytes);
}
