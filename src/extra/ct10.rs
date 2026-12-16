use crate::*;

pub fn run() {
    let a = x25519_dalek::EphemeralSecret::random_from_rng::<rand_core::OsRng>(rand_core::OsRng);
    let b = x25519_dalek::EphemeralSecret::random_from_rng::<rand_core::OsRng>(rand_core::OsRng);
    let p = x25519_dalek::PublicKey::from(&a);
    let q = x25519_dalek::PublicKey::from(&b);
    assert_eq!(
        a.diffie_hellman(&q).as_bytes(),
        b.diffie_hellman(&p).as_bytes()
    );
    let input = std::ffi::CString::new("ML-KEM-768").unwrap();
    assert_eq!(unsafe { bridge_kem(input.as_ptr()) }, 1);
}
