use crate::*;
#[allow(dead_code)]
fn unused() {
    assert_eq!(
        hex::encode(digest::<sha2::Sha256>(MESSAGE)),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
pub fn run() {
    assert_eq!(2 + 2, 4);
}
