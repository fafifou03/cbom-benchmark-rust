use crate::*;
#[path = "a016_l06_source.rs"]
mod source;
pub fn run() {
    assert_eq!(
        hex::encode(source::select()(MESSAGE)),
        "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0"
    );
}
