use crate::*;
pub fn select() -> fn(&[u8]) -> Vec<u8> {
    digest::<blake2::Blake2b512>
}
