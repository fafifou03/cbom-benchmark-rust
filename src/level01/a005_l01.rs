use crate::*;
pub fn run() {
    use p256::ecdsa::{
        signature::{Signer, Verifier},
        Signature,
    };
    let sk = p256::ecdsa::SigningKey::random(&mut rand_core::OsRng);
    let sig: Signature = sk.sign(MESSAGE);
    sk.verifying_key().verify(MESSAGE, &sig).unwrap();
    assert!(sk.verifying_key().verify(CHANGED, &sig).is_err());
}
