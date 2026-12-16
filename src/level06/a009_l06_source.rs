use crate::*;
pub fn select() -> fn(&[u8]) -> Vec<u8> {
    digest::<sha2::Sha256>
}
