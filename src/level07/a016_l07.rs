use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a016_l07.txt").unwrap();
    let selected: fn(&[u8]) -> Vec<u8> = match value.trim().parse::<usize>().unwrap() {
        256 => digest::<sm3::Sm3>,
        _ => panic!("Unsupported width"),
    };
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0"
    );
}
