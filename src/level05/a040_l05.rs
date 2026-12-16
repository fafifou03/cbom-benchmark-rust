use crate::*;
fn apply(selected: &'static str) {
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_group(input.as_ptr()) }, 1);
}
pub fn run() {
    apply("SecP384r1MLKEM1024");
}
