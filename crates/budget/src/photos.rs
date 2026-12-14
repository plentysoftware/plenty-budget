//! Receipt photos (handover §8.6): named by their SHA-256 (base64url, 43 characters), never kept twice, and a photo
//! that arrives (server, backup, another device) is checked against its name and refused if it doesn't match, isn't
//! JPEG, PNG or WebP, or is over 8 MB. Making the kept JPEG (upright, at most 2000 px) is Plenty Core's picture piece.

use base64::Engine;
use sha2::{Digest, Sha256};

/// A kept photo's type.
pub const TYPE: &str = "image/jpeg";
/// The most photos one receipt keeps.
pub const MAX_PER_RECEIPT: usize = 4;
/// The biggest photo taken in (8 MB).
pub const MAX_BYTES: u64 = 8 * 1024 * 1024;
/// A kept photo's long side, at most.
pub const EDGE: u32 = 2000;
/// The most photos fetched from Plenty Connect in one sync.
pub const MAX_DOWNLOADS: usize = 30;

/// Whether `s` is a photo's name: 43 characters of base64url.
pub fn is_hash(s: &str) -> bool {
    s.len() == 43
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// A photo's name: its SHA-256, base64url without padding.
pub fn hash(bytes: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(bytes))
}

/// The file a photo is kept in, under the `photos` folder (`None` for a name that isn't a hash, so nothing can
/// reach outside the folder).
pub fn file_name(hash: &str) -> Option<String> {
    is_hash(hash).then(|| format!("{hash}.jpg"))
}

/// What kind of picture the bytes are, by their first bytes.
pub fn kind_of(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        _ => None,
    }
}

/// Whether a photo that arrived may be kept under `name`.
pub fn acceptable(name: &str, bytes: &[u8]) -> bool {
    is_hash(name)
        && !bytes.is_empty()
        && u64::try_from(bytes.len()).unwrap_or(u64::MAX) <= MAX_BYTES
        && kind_of(bytes).is_some()
        && hash(bytes) == name
}

#[cfg(test)]
mod tests {
    use super::*;

    // ReceiptPhotosTest.hashIsTheNameAndIsChecked
    #[test]
    fn hash_is_the_name_and_is_checked() {
        let bytes: Vec<u8> = (0..300).map(|i| (i % 256) as u8).collect();
        let h = hash(&bytes);
        assert_eq!(h.len(), 43);
        assert!(is_hash(&h));
        assert!(!is_hash("../../etc/passwd"));
        assert!(!is_hash(&format!("{h}a")));
        assert_eq!(file_name("../x"), None);
        assert_eq!(hash(b"abc"), "ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0");
    }

    // ReceiptPhotosTest.adoptRefusesAFileThatIsNotWhatItIsCalled
    #[test]
    fn a_photo_must_be_what_it_is_called() {
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0];
        jpeg.extend_from_slice(&[7; 100]);
        let name = hash(&jpeg);
        assert!(acceptable(&name, &jpeg));
        let mut other = jpeg.clone();
        other.push(1);
        assert!(!acceptable(&name, &other));
        let text = b"not a picture".to_vec();
        assert!(!acceptable(&hash(&text), &text));
        assert_eq!(kind_of(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
    }
}
