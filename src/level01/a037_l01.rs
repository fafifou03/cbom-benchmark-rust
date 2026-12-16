use crate::*;
pub fn run() {
    let input = std::ffi::CString::new("Falcon-512").unwrap();
    assert_eq!(unsafe { bridge_sign(input.as_ptr()) }, 1);
}
