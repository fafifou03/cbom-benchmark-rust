use crate::*;
pub fn run() {
    let selected: &'static str = "Falcon-512";
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_sign(input.as_ptr()) }, 1);
}
