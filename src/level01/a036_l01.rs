use crate::*;
pub fn run() {
    let input = std::ffi::CString::new("HQC-128").unwrap();
    assert_eq!(unsafe { bridge_kem(input.as_ptr()) }, 1);
}
