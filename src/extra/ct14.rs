use crate::*;

pub fn run() {
    let value = std::fs::read_to_string("config/ct14.txt").unwrap();
    let selected = match value.trim() {
        "256" => digest::<sha2::Sha256>,
        _ => panic!("Unknown width"),
    };
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
