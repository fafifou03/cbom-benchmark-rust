use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a023_l07.txt").unwrap();
    let selected: fn() = match value.trim().parse::<usize>().unwrap() {
        64 => block::<des::Des>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
