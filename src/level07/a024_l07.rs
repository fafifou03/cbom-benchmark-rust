use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a024_l07.txt").unwrap();
    let selected: fn() = match value.trim().parse::<usize>().unwrap() {
        192 => block::<des::TdesEde3>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
