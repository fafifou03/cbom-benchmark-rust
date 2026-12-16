use crate::*;
pub fn run() {
    let registry: [(u16, fn(&[u8]) -> Vec<u8>); 1] = [(1, digest::<sha2::Sha256>)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
