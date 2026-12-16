use crate::*;

pub fn run() {
    if std::env::var("CT17_WIDE").as_deref() == Ok("1") {
        assert_eq!(hex::encode(digest::<sha2::Sha512>(MESSAGE)), "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f");
    } else {
        assert_eq!(
            hex::encode(digest::<sha2::Sha256>(MESSAGE)),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
