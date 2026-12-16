use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a001_l07.txt").unwrap();
    let selected: fn() = match value.trim().parse::<usize>().unwrap() {
        128 => block::<aes::Aes128>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
