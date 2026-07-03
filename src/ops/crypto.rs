// ROT13
pub fn rot13(input: &str) -> String {
    input.chars().map(|c| match c {
        'a'..='m' | 'A'..='M' => (c as u8 + 13) as char,
        'n'..='z' | 'N'..='Z' => (c as u8 - 13) as char,
        _ => c,
    }).collect()
}

// Caesar cipher
pub fn caesar_encrypt(input: &str, shift: u8) -> String {
    input.chars().map(|c| match c {
        'a'..='z' => (((c as u8 - b'a' + shift) % 26) + b'a') as char,
        'A'..='Z' => (((c as u8 - b'A' + shift) % 26) + b'A') as char,
        _ => c,
    }).collect()
}

pub fn caesar_decrypt(input: &str, shift: u8) -> String {
    caesar_encrypt(input, 26 - (shift % 26))
}

// XOR
pub fn xor_cipher(input: &str, key: u8) -> String {
    input.bytes().map(|b| (b ^ key) as char).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rot13() {
        assert_eq!(rot13("Hello"), "Uryyb");
        assert_eq!(rot13(rot13("Hello").as_str()), "Hello");
    }

    #[test]
    fn test_caesar() {
        assert_eq!(caesar_encrypt("abc", 3), "def");
        assert_eq!(caesar_decrypt("def", 3), "abc");
    }

    #[test]
    fn test_xor() {
        let encrypted = xor_cipher("hello", 42);
        let decrypted = xor_cipher(&encrypted, 42);
        assert_eq!(decrypted, "hello");
    }
}
