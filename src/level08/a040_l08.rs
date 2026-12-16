use crate::*;
fn dispatch(resolve: &dyn Fn() -> &'static str) {
    let selected = resolve();
    let input = std::ffi::CString::new(selected).unwrap();
    assert_eq!(unsafe { bridge_group(input.as_ptr()) }, 1);
}
pub fn run() {
    dispatch(&|| "SecP384r1MLKEM1024");
}
