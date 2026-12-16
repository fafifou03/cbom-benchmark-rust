pub fn select() -> fn(&[u8]) -> Result<hmac::Hmac<sha2::Sha256>, hmac::digest::InvalidLength> {
    <hmac::Hmac<sha2::Sha256> as hmac::Mac>::new_from_slice
}
