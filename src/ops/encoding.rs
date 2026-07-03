use base64::{engine::general_purpose, Engine as _};

// Base64
pub fn base64_encode(input: &str) -> String {
    general_purpose::STANDARD.encode(input)
}

pub fn base64_decode(input: &str) -> Result<String, String> {
    let bytes = general_purpose::STANDARD
        .decode(input)
        .map_err(|e| format!("Base64 decode error: {}", e))?;
    String::from_utf8(bytes).map_err(|e| format!("UTF-8 error: {}", e))
}

// Hex
pub fn hex_encode(input: &str) -> String {
    hex::encode(input)
}

pub fn hex_decode(input: &str) -> Result<String, String> {
    let bytes = hex::decode(input).map_err(|e| format!("Hex decode error: {}", e))?;
    String::from_utf8(bytes).map_err(|e| format!("UTF-8 error: {}", e))
}

// URL
pub fn url_encode(input: &str) -> String {
    urlencoding::encode(input).to_string()
}

pub fn url_decode(input: &str) -> Result<String, String> {
    urlencoding::decode(input)
        .map(|s| s.to_string())
        .map_err(|e| format!("URL decode error: {}", e))
}

// Binary
pub fn binary_encode(input: &str) -> String {
    input.bytes().map(|b| format!("{:08b}", b)).collect::<Vec<_>>().join(" ")
}

pub fn binary_decode(input: &str) -> Result<String, String> {
    let bytes: Result<Vec<u8>, _> = input
        .split_whitespace()
        .map(|s| u8::from_str_radix(s, 2).map_err(|e| format!("Binary decode error: {}", e)))
        .collect();
    let bytes = bytes?;
    String::from_utf8(bytes).map_err(|e| format!("UTF-8 error: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64_encode() {
        assert_eq!(base64_encode("hello"), "aGVsbG8=");
    }

    #[test]
    fn test_base64_decode() {
        assert_eq!(base64_decode("aGVsbG8=").unwrap(), "hello");
    }

    #[test]
    fn test_hex_encode() {
        assert_eq!(hex_encode("hi"), "6869");
    }

    #[test]
    fn test_hex_decode() {
        assert_eq!(hex_decode("6869").unwrap(), "hi");
    }

    #[test]
    fn test_url_encode() {
        assert_eq!(url_encode("hello world"), "hello%20world");
    }

    #[test]
    fn test_url_decode() {
        assert_eq!(url_decode("hello%20world").unwrap(), "hello world");
    }

    #[test]
    fn test_binary_encode() {
        assert_eq!(binary_encode("A"), "01000001");
    }

    #[test]
    fn test_binary_decode() {
        assert_eq!(binary_decode("01000001").unwrap(), "A");
    }
}
