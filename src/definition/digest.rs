//! sha256 digests for the evidence contract: every artifact stexo reads or
//! writes in a run (factory, plan, instructions, skills, transcript) is hashed
//! and the digest recorded, so a later reader can tell the bytes changed.
//! Tamper-evident, not tamper-proof: the digests live next to the files they
//! describe, they do not protect them.

use sha2::{Digest, Sha256};

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_of_empty_is_the_known_constant() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn sha256_hex_is_lowercase_64_chars() {
        let d = sha256_hex(b"stexo");
        assert_eq!(d.len(), 64);
        assert!(d
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    }
}
