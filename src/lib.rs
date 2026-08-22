//! Core encode/decode/hash logic, kept independent of wasm-bindgen so it can be
//! unit tested with a plain `cargo test` on the host target. Thin wasm-bindgen
//! wrappers at the bottom of this file expose the same logic to JavaScript.

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use md5::{Digest, Md5};
use sha2::Sha256;
use wasm_bindgen::prelude::*;

pub fn to_base64(input: &str) -> String {
    BASE64.encode(input.as_bytes())
}

pub fn from_base64(input: &str) -> Result<String, String> {
    let bytes = BASE64
        .decode(input.trim())
        .map_err(|_| "Invalid base64 input".to_string())?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn to_hex(input: &str) -> String {
    hex::encode(input.as_bytes())
}

pub fn from_hex(input: &str) -> Result<String, String> {
    let bytes = hex::decode(input.trim()).map_err(|_| "Invalid hex input".to_string())?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn url_encode(input: &str) -> String {
    urlencoding::encode(input).into_owned()
}

pub fn url_decode(input: &str) -> Result<String, String> {
    urlencoding::decode(input)
        .map(|s| s.into_owned())
        .map_err(|_| "Invalid percent-encoded input".to_string())
}

pub fn sha256_hex(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    hex::encode(digest)
}

pub fn md5_hex(input: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn generate_uuid_v4() -> String {
    uuid::Uuid::new_v4().to_string()
}

// --- wasm-bindgen bindings -------------------------------------------------

#[wasm_bindgen(js_name = toBase64)]
pub fn wasm_to_base64(input: &str) -> String {
    to_base64(input)
}

#[wasm_bindgen(js_name = fromBase64)]
pub fn wasm_from_base64(input: &str) -> Result<String, JsValue> {
    from_base64(input).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen(js_name = toHex)]
pub fn wasm_to_hex(input: &str) -> String {
    to_hex(input)
}

#[wasm_bindgen(js_name = fromHex)]
pub fn wasm_from_hex(input: &str) -> Result<String, JsValue> {
    from_hex(input).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen(js_name = urlEncode)]
pub fn wasm_url_encode(input: &str) -> String {
    url_encode(input)
}

#[wasm_bindgen(js_name = urlDecode)]
pub fn wasm_url_decode(input: &str) -> Result<String, JsValue> {
    url_decode(input).map_err(|e| JsValue::from_str(&e))
}

#[wasm_bindgen(js_name = sha256Hex)]
pub fn wasm_sha256_hex(input: &str) -> String {
    sha256_hex(input)
}

#[wasm_bindgen(js_name = md5Hex)]
pub fn wasm_md5_hex(input: &str) -> String {
    md5_hex(input)
}

#[wasm_bindgen(js_name = generateUuidV4)]
pub fn wasm_generate_uuid_v4() -> String {
    generate_uuid_v4()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trip() {
        let original = "Hello, Codec Lab! 🦀";
        let encoded = to_base64(original);
        assert_eq!(from_base64(&encoded).unwrap(), original);
    }

    #[test]
    fn base64_known_vector() {
        assert_eq!(to_base64("hello"), "aGVsbG8=");
    }

    #[test]
    fn base64_rejects_invalid_input() {
        assert!(from_base64("not valid base64!!").is_err());
    }

    #[test]
    fn hex_round_trip() {
        let original = "Rust + WASM";
        let encoded = to_hex(original);
        assert_eq!(from_hex(&encoded).unwrap(), original);
    }

    #[test]
    fn hex_known_vector() {
        assert_eq!(to_hex("ab"), "6162");
    }

    #[test]
    fn hex_rejects_invalid_input() {
        assert!(from_hex("zz").is_err());
        assert!(from_hex("abc").is_err()); // odd length
    }

    #[test]
    fn url_round_trip() {
        let original = "a b/c?d=e&f";
        let encoded = url_encode(original);
        assert_eq!(url_decode(&encoded).unwrap(), original);
    }

    #[test]
    fn url_known_vector() {
        assert_eq!(url_encode("a b"), "a%20b");
    }

    #[test]
    fn sha256_known_vector_empty_string() {
        assert_eq!(
            sha256_hex(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn sha256_known_vector_nist_abc() {
        // FIPS 180-4 test vector
        assert_eq!(
            sha256_hex("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn md5_known_vector() {
        assert_eq!(md5_hex(""), "d41d8cd98f00b204e9800998ecf8427e");
    }

    #[test]
    fn md5_matches_known_hash() {
        assert_eq!(md5_hex("abc"), "900150983cd24fb0d6963f7d28e17f72");
    }

    #[test]
    fn uuid_v4_has_expected_shape() {
        let id = generate_uuid_v4();
        assert_eq!(id.len(), 36);
        assert_eq!(id.chars().filter(|&c| c == '-').count(), 4);
        // version nibble must be '4' for UUIDv4
        assert_eq!(id.chars().nth(14), Some('4'));
    }

    #[test]
    fn uuid_v4_generates_unique_values() {
        let a = generate_uuid_v4();
        let b = generate_uuid_v4();
        assert_ne!(a, b);
    }
}
