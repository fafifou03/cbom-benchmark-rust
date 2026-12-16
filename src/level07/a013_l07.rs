use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a013_l07.txt").unwrap();
    let selected: fn() = match value.trim().parse::<usize>().unwrap() {
        256 => block::<camellia::Camellia256>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
