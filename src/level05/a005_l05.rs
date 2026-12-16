use crate::*;
fn apply(selected: fn(&mut rand_core::OsRng) -> p256::ecdsa::SigningKey) {
    use p256::ecdsa::{
        signature::{Signer, Verifier},
        Signature,
    };
    let sk = selected(&mut rand_core::OsRng);
    let sig: Signature = sk.sign(MESSAGE);
    sk.verifying_key().verify(MESSAGE, &sig).unwrap();
    assert!(sk.verifying_key().verify(CHANGED, &sig).is_err());
}
pub fn run() {
    apply(p256::ecdsa::SigningKey::random);
}
