#[path = "negative/fp01.rs"]
mod fp01;
#[path = "negative/fp02.rs"]
mod fp02;
#[path = "negative/fp03.rs"]
mod fp03;
#[path = "negative/fp04.rs"]
mod fp04;
#[path = "negative/fp05.rs"]
mod fp05;
#[path = "negative/fp06.rs"]
mod fp06;
#[path = "negative/fp07.rs"]
mod fp07;
#[path = "negative/fp08.rs"]
mod fp08;
#[path = "negative/fp09.rs"]
mod fp09;
#[path = "negative/fp10.rs"]
mod fp10;
fn main() {
    let selected = std::env::args().nth(1);
    let suite: &[(&str, fn())] = &[
        ("FP01", fp01::run),
        ("FP02", fp02::run),
        ("FP03", fp03::run),
        ("FP04", fp04::run),
        ("FP05", fp05::run),
        ("FP06", fp06::run),
        ("FP07", fp07::run),
        ("FP08", fp08::run),
        ("FP09", fp09::run),
        ("FP10", fp10::run),
    ];
    let mut found = false;
    for &(id, run) in suite {
        if selected.as_ref().is_some_and(|s| s != id) {
            continue;
        }
        run();
        println!("PASS {}", id);
        found = true;
    }
    assert!(found, "Unknown case ID");
}
