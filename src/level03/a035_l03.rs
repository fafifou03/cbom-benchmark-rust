use crate::*;
pub fn run() {
    let prefix = "FrodoKEM";
    let suffix = "-640-AES";
    let selected = format!("{prefix}{suffix}");
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_kem(input.as_ptr()) }, 1);
}
