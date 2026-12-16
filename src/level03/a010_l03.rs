use crate::*;
pub fn run() {
    let width = 64 * 8 + 0;
    let selected: fn(&[u8]) -> Vec<u8> = match width {
        512 => digest::<sha2::Sha512>,
        _ => panic!("Unsupported width"),
    };
    assert_eq!(hex::encode(selected(MESSAGE)), "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
}
