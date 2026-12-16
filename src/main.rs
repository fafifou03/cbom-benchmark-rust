const MESSAGE: &[u8] = b"abc";

fn random<const N: usize>() -> [u8; N] {
    let mut data = [0; N];
    getrandom::getrandom(&mut data).unwrap();
    data
}

fn digest<D: sha2::Digest>(data: &[u8]) -> Vec<u8> {
    D::digest(data).to_vec()
}
#[link(name = "bridge")]
extern "C" {
    pub fn bridge_start();
    pub fn bridge_reference() -> i32;
    pub fn bridge_component() -> i32;
    pub fn bridge_compare() -> i32;

    pub fn bridge_group(input: *const std::ffi::c_char) -> i32;
    pub fn bridge_kem(input: *const std::ffi::c_char) -> i32;
}
#[path = "extra/ct01.rs"]
mod ct01;
#[path = "extra/ct02.rs"]
mod ct02;
#[path = "extra/ct03.rs"]
mod ct03;
#[path = "extra/ct04.rs"]
mod ct04;
#[path = "extra/ct05.rs"]
mod ct05;
#[path = "extra/ct06.rs"]
mod ct06;
#[path = "extra/ct07.rs"]
mod ct07;
#[path = "extra/ct08.rs"]
mod ct08;
#[path = "extra/ct09.rs"]
mod ct09;
#[path = "extra/ct10.rs"]
mod ct10;
#[path = "extra/ct11.rs"]
mod ct11;
#[path = "extra/ct12.rs"]
mod ct12;
#[path = "extra/ct13.rs"]
mod ct13;
#[path = "extra/ct14.rs"]
mod ct14;
#[path = "extra/ct15.rs"]
mod ct15;
#[path = "extra/ct16.rs"]
mod ct16;
#[path = "extra/ct17.rs"]
mod ct17;
#[path = "extra/ct18.rs"]
mod ct18;
fn main() {
    unsafe {
        bridge_start();
    }
    let selected = std::env::args().nth(1);
    let suite: &[(&str, fn())] = &[
        ("CT01", ct01::run),
        ("CT02", ct02::run),
        ("CT03", ct03::run),
        ("CT04", ct04::run),
        ("CT05", ct05::run),
        ("CT06", ct06::run),
        ("CT07", ct07::run),
        ("CT08", ct08::run),
        ("CT09", ct09::run),
        ("CT10", ct10::run),
        ("CT11", ct11::run),
        ("CT12", ct12::run),
        ("CT13", ct13::run),
        ("CT14", ct14::run),
        ("CT15", ct15::run),
        ("CT16", ct16::run),
        ("CT17", ct17::run),
        ("CT18", ct18::run),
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
