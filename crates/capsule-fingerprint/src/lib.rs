#![forbid(unsafe_code)]
use sha2::{Digest, Sha256};
use std::fmt::Write;
pub fn hex(input: impl AsRef<[u8]>) -> String {
    let d = Sha256::digest(input.as_ref());
    d.iter().fold(String::with_capacity(64), |mut out, byte| {
        write!(&mut out, "{byte:02x}").expect("writing to a string is infallible");
        out
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_sha256() {
        assert_eq!(
            hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
