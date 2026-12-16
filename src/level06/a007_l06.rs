#[path = "a007_l06_source.rs"]
mod source;
pub fn run() {
    let a = source::select()(rand_core::OsRng);
    let b = source::select()(rand_core::OsRng);
    let p = x25519_dalek::PublicKey::from(&a);
    let q = x25519_dalek::PublicKey::from(&b);
    assert_eq!(
        a.diffie_hellman(&q).as_bytes(),
        b.diffie_hellman(&p).as_bytes()
    );
}
