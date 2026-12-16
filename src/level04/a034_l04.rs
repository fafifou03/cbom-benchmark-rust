use crate::*;
pub fn run() {
    let registry: [(u16, &'static str); 1] = [(1, "SLH_DSA_PURE_SHA2_128S")];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_sign(input.as_ptr()) }, 1);
}
