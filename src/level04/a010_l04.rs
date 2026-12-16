use crate::*;
pub fn run() {
    let registry: [(u16, fn(&[u8]) -> Vec<u8>); 1] = [(1, digest::<sha2::Sha512>)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    assert_eq!(hex::encode(selected(MESSAGE)), "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
}
