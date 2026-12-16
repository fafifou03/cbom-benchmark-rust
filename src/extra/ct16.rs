use crate::*;

pub fn run() {
    let first = digest::<sha2::Sha256>(MESSAGE);
    assert_eq!(digest::<sha2::Sha512>(&first).len(), 64);
}
