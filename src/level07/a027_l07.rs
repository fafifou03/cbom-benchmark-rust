use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a027_l07.txt").unwrap();
    let selected: fn(&[u8]) -> Vec<u8> = match value.trim().parse::<usize>().unwrap() {
        160 => digest::<sha1::Sha1>,
        _ => panic!("Unsupported width"),
    };
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
}
