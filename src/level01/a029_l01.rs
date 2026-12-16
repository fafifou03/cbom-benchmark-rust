use crate::*;
pub fn run() {
    let input = std::ffi::CString::new("ML-KEM-768").unwrap();
    assert_eq!(unsafe { bridge_kem(input.as_ptr()) }, 1);
}
