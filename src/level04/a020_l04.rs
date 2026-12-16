use crate::*;
pub fn run() {
    let registry: [(u16, fn(&[u8]) -> Vec<u8>); 1] = [(1, digest::<ripemd::Ripemd160>)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc"
    );
}
