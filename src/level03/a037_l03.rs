use crate::*;
pub fn run() {
    let prefix = "Falco";
    let suffix = "n-512";
    let selected = format!("{prefix}{suffix}");
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_sign(input.as_ptr()) }, 1);
}
