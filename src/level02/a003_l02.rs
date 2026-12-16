use crate::*;
pub fn run() {
    let selected: &'static str = "RSA";
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_op003(input.as_ptr()) }, 1);
}
