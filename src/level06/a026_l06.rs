use crate::*;
#[path = "a026_l06_source.rs"]
mod source;
pub fn run() {
    assert_eq!(
        hex::encode(source::select()(MESSAGE)),
        "900150983cd24fb0d6963f7d28e17f72"
    );
}
