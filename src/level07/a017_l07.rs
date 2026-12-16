use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a017_l07.txt").unwrap();
    let selected: fn() = match value.trim().parse::<usize>().unwrap() {
        128 => block::<sm4::Sm4>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
