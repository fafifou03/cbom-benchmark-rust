use crate::*;
pub fn run() {
    let registry: [(u16, fn(&[u8]) -> Vec<u8>); 1] = [(1, digest::<whirlpool::Whirlpool>)];
    let selected = registry.iter().find(|r| r.0 == 1).unwrap().1;
    assert_eq!(hex::encode(selected(MESSAGE)), "4e2448a4c6f486bb16b6562c73b4020bf3043e3a731bce721ae1b303d97e6d4c7181eebdb6c57e277d0e34957114cbd6c797fc9d95d8b582d225292076d4eef5");
}
