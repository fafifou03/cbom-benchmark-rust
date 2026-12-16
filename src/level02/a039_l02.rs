use crate::*;
pub fn run() {
    let selected: &'static str = "SecP256r1MLKEM768";
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_group(input.as_ptr()) }, 1);
}
