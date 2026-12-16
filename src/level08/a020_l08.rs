use crate::*;
fn dispatch(resolve: &dyn Fn() -> fn(&[u8]) -> Vec<u8>) {
    let selected = resolve();
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc"
    );
}
pub fn run() {
    dispatch(&|| digest::<ripemd::Ripemd160>);
}
