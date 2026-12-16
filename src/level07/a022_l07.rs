use crate::*;
pub fn run() {
    let value = std::fs::read_to_string("config/a022_l07.txt").unwrap();
    let selected: fn(&[u8]) -> Vec<u8> = match value.trim().parse::<usize>().unwrap() {
        512 => digest::<whirlpool::Whirlpool>,
        _ => panic!("Unsupported width"),
    };
    assert_eq!(hex::encode(selected(MESSAGE)), "4e2448a4c6f486bb16b6562c73b4020bf3043e3a731bce721ae1b303d97e6d4c7181eebdb6c57e277d0e34957114cbd6c797fc9d95d8b582d225292076d4eef5");
}
