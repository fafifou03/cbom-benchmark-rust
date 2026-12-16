use crate::*;
pub fn run() {
    let selected: &'static str = "SLH_DSA_PURE_SHA2_128S";
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_sign(input.as_ptr()) }, 1);
}
