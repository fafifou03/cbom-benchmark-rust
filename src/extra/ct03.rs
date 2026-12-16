use crate::*;

pub fn run() {
    assert_eq!(unsafe { bridge_component() }, 1);
}
