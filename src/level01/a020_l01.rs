use crate::*;
pub fn run() {
    assert_eq!(
        hex::encode(digest::<ripemd::Ripemd160>(MESSAGE)),
        "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc"
    );
}
