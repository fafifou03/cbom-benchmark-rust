use crate::*;
pub fn run() {
    let selected: fn(&[u8]) -> Vec<u8> = digest::<sha2::Sha256>;
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
