use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a020_l07.txt").unwrap();
    let selected: fn(&[u8]) -> Vec<u8> = match value.trim().parse::<usize>().unwrap() {
        160 => digest::<ripemd::Ripemd160>,
        _ => panic!("Unsupported width"),
    };
    assert_eq!(
        hex::encode(selected(MESSAGE)),
        "8eb208f7e05d987a9b044a8e98c6b087f15a0bfc"
    );
}
