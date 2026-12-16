#[path = "a006_l06_source.rs"]
mod source;
pub fn run() {
    let a = source::select()(&mut rand_core::OsRng);
    let b = source::select()(&mut rand_core::OsRng);
    let x = a.diffie_hellman(&b.public_key());
    let y = b.diffie_hellman(&a.public_key());
    assert_eq!(x.raw_secret_bytes(), y.raw_secret_bytes());
}
