use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a018_l07.txt").unwrap();
    let selected: fn() = match value.trim().parse::<usize>().unwrap() {
        256 => block::<twofish::Twofish>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
