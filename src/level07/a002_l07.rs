use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a002_l07.txt").unwrap();
    let selected: fn() = match value.trim().parse::<usize>().unwrap() {
        256 => authenticated::<aes_gcm::Aes256Gcm>,
        _ => panic!("Unsupported width"),
    };
    selected();
}
