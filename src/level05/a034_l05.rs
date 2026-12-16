use crate::*;
fn apply(selected: &'static str) {
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_sign(input.as_ptr()) }, 1);
}
pub fn run() {
    apply("SLH_DSA_PURE_SHA2_128S");
}
