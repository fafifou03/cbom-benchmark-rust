pub fn run() {
    fn encrypt_aes(n: u32) -> u32 {
        n + 1
    }
    assert_eq!(encrypt_aes(3), 4);
}
