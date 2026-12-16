use crate::*;
pub fn run() {
    let width = 32 * 8 + 0;
    let selected: fn(&[u8]) -> Vec<u8> = match width {
        256 => digest::<sha2::Sha256>,
        _ => panic!("Unsupported width"),
    };
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
