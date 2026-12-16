use crate::*;
pub fn run() {
    let registry: [(u16, fn(&[u8]) -> Vec<u8>); 1] = [(1, digest::<md5::Md5>)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "900150983cd24fb0d6963f7d28e17f72"
    );
}
