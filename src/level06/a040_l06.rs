use crate::*;
#[path = "a040_l06_source.rs"]
mod source;
pub fn run() {
    let input = std::ffi::CString::new(source::select()).unwrap();
    assert_eq!(unsafe { bridge_group(input.as_ptr()) }, 1);
}
