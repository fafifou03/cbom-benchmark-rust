use crate::*;
pub fn select() -> fn() {
    block::<aes::Aes128>
}
