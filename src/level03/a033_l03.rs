use crate::*;
pub fn run() {
    let prefix = "ML-D";
    let suffix = "SA-87";
    let selected = format!("{prefix}{suffix}");
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_sign(input.as_ptr()) }, 1);
}
