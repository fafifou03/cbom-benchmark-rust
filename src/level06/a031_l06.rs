use crate::*;
#[path = "a031_l06_source.rs"]
mod source;
pub fn run() {
    let input = std::ffi::CString::new(source::select()).unwrap();
    assert_eq!(unsafe { bridge_sign(input.as_ptr()) }, 1);
}
