use crate::*;
pub fn run() {
    let input = std::ffi::CString::new("ML-DSA-65").unwrap();
    assert_eq!(unsafe { bridge_sign(input.as_ptr()) }, 1);
}
