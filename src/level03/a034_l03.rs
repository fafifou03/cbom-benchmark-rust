use crate::*;
pub fn run() {
    let prefix = "SLH_DSA_PUR";
    let suffix = "E_SHA2_128S";
    let selected = format!("{prefix}{suffix}");
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_sign(input.as_ptr()) }, 1);
}
