use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a009_l07.txt").unwrap();
    let selected: fn(&[u8]) -> Vec<u8> = match value.trim().parse::<usize>().unwrap() {
        256 => digest::<sha2::Sha256>,
        _ => panic!("Unsupported width"),
    };
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
