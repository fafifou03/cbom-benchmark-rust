use crate::*;
#[path = "a005_l06_source.rs"]
mod source;
pub fn run() {
    use p256::ecdsa::{
        signature::{Signer, Verifier},
        Signature,
    };
    let sk = source::select()(&mut rand_core::OsRng);
    let sig: Signature = sk.sign(MESSAGE);
    sk.verifying_key().verify(MESSAGE, &sig).unwrap();
    assert!(sk.verifying_key().verify(CHANGED, &sig).is_err());
}
