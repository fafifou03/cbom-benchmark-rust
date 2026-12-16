use crate::*;
pub fn run() {
    let registry: [(u16, fn(&[u8]) -> Vec<u8>); 1] = [(1, digest::<sha1::Sha1>)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
}
