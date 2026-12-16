use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a021_l07.txt").unwrap();
    let selected: fn(&[u8]) -> Vec<u8> = match value.trim().parse::<usize>().unwrap() {
        512 => digest::<blake2::Blake2b512>,
        _ => panic!("Unsupported width"),
    };
    assert_eq!(hex::encode(selected(MESSAGE)), "ba80a53f981c4d0d6a2797b69f12f6e94c212f14685ac4b74b12bb6fdbffa2d17d87c5392aab792dc252d5de4533cc9518d38aa8dbf1925ab92386edd4009923");
}
