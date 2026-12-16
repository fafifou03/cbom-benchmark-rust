use crate::*;
pub fn run() {
    let registry: [(u16, fn(&[u8]) -> Vec<u8>); 1] = [(1, digest::<blake2::Blake2b512>)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    assert_eq!(hex::encode(selected(MESSAGE)), "ba80a53f981c4d0d6a2797b69f12f6e94c212f14685ac4b74b12bb6fdbffa2d17d87c5392aab792dc252d5de4533cc9518d38aa8dbf1925ab92386edd4009923");
}
