use crate::*;
pub fn run() {
    let input = std::ffi::CString::new("SLH_DSA_PURE_SHA2_128S").unwrap();
    assert_eq!(unsafe { bridge_sign(input.as_ptr()) }, 1);
}
