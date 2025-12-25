pub fn encrypt(text: &str, shift: u8) -> String {
    let shift = shift % 26;
    let mut result = String::with_capacity(text.len());

    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            let base = if c.is_ascii_lowercase() { b'a' } else { b'A' };
            let offset = (c as u8 - base + shift) % 26;
            result.push((base + offset) as char);
        } else {
            result.push(c);
        }
    }
    result
}

pub fn decrypt(text: &str, shift: u8) -> String {
    let shift = shift % 26;
    encrypt(text, (26 - shift) % 26)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_caesar_roundtrip() {
        let original = "Hello, World!";
        let shift = 3;
        let encrypted = encrypt(original, shift);
        let decrypted = decrypt(&encrypted, shift);
        assert_eq!(decrypted, original);
    }

    #[test]
    fn test_large_shift() {
        let original = "RustLang";
        let shift = 52;
        let encrypted = encrypt(original, shift);
        assert_eq!(encrypted, original);
    }

    #[test]
    fn test_encrypt_lowercase() {
        let text = "abc";
        let shift = 1;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "bcd");
    }

    #[test]
    fn test_encrypt_uppercase() {
        let text = "XYZ";
        let shift = 3;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "ABC");
    }

    #[test]
    fn test_encrypt_mixed_case() {
        let text = "Hello";
        let shift = 3;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "Khoor");
    }

    #[test]
    fn test_encrypt_with_punctuation() {
        let text = "Hello, World!";
        let shift = 5;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "Mjqqt, Btwqi!");
    }

    #[test]
    fn test_encrypt_empty_string() {
        let text = "";
        let shift = 5;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "");
    }

    #[test]
    fn test_encrypt_zero_shift() {
        let text = "NoChange";
        let shift = 0;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "NoChange");
    }

    #[test]
    fn test_encrypt_numbers_unchanged() {
        let text = "Test123";
        let shift = 5;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "Yjxy123");
    }

    #[test]
    fn test_encrypt_special_chars_unchanged() {
        let text = "Test@#$%";
        let shift = 3;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "Whvw@#$%");
    }

    #[test]
    fn test_decrypt_lowercase() {
        let text = "bcd";
        let shift = 1;
        let decrypted = decrypt(text, shift);
        assert_eq!(decrypted, "abc");
    }

    #[test]
    fn test_decrypt_uppercase() {
        let text = "DEF";
        let shift = 3;
        let decrypted = decrypt(text, shift);
        assert_eq!(decrypted, "ABC");
    }

    #[test]
    fn test_wraparound_lowercase() {
        let text = "xyz";
        let shift = 3;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "abc");
    }

    #[test]
    fn test_wraparound_uppercase() {
        let text = "XYZ";
        let shift = 3;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "ABC");
    }

    #[test]
    fn test_shift_26() {
        let text = "Hello";
        let shift = 26;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "Hello");
    }

    #[test]
    fn test_shift_greater_than_26() {
        let text = "Test";
        let shift = 29; // 29 % 26 = 3
        let encrypted = encrypt(text, shift);
        let expected = encrypt(text, 3);
        assert_eq!(encrypted, expected);
    }

    #[test]
    fn test_complete_alphabet_lowercase() {
        let text = "abcdefghijklmnopqrstuvwxyz";
        let shift = 13; // ROT13
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "nopqrstuvwxyzabcdefghijklm");
    }

    #[test]
    fn test_complete_alphabet_uppercase() {
        let text = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
        let shift = 13; // ROT13
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "NOPQRSTUVWXYZABCDEFGHIJKLM");
    }

    #[test]
    fn test_rot13_is_self_inverse() {
        let text = "Hello, World!";
        let shift = 13;
        let encrypted = encrypt(text, shift);
        let decrypted = decrypt(&encrypted, shift);
        assert_eq!(decrypted, text);
        // ROT13 applied twice should give the original
        let double_encrypted = encrypt(&encrypted, shift);
        assert_eq!(double_encrypted, text);
    }

    #[test]
    fn test_sentence_with_spacing() {
        let text = "The quick brown fox jumps over the lazy dog";
        let shift = 7;
        let encrypted = encrypt(text, shift);
        let decrypted = decrypt(&encrypted, shift);
        assert_eq!(decrypted, text);
    }

    #[test]
    fn test_only_spaces() {
        let text = "     ";
        let shift = 5;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "     ");
    }

    #[test]
    fn test_unicode_unchanged() {
        let text = "Hello 世界";
        let shift = 3;
        let encrypted = encrypt(text, shift);
        assert_eq!(encrypted, "Khoor 世界");
    }
}
