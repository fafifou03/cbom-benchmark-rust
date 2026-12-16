use crate::*;
#[path = "a020_l06_source.rs"]
mod source;
pub fn run() {
    assert_eq!(
        hex::encode(source::select()(MESSAGE)),
        "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc"
    );
}
