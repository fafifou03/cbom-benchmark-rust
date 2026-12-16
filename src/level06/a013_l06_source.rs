use crate::*;
pub fn select() -> fn() {
    block::<camellia::Camellia256>
}
