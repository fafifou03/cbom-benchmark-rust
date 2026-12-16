use crate::*;
pub fn run() {
    let registry: [(u16, fn(&mut rand_core::OsRng) -> p256::ecdsa::SigningKey); 1] =
        [(1, p256::ecdsa::SigningKey::random)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    use p256::ecdsa::{
        signature::{Signer, Verifier},
        Signature,
    };
    let sk = selected(&mut rand_core::OsRng);
    let sig: Signature = sk.sign(MESSAGE);
    sk.verifying_key().verify(MESSAGE, &sig).unwrap();
    assert!(sk.verifying_key().verify(CHANGED, &sig).is_err());
}
