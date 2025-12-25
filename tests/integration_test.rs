use assert_cmd::cargo::cargo_bin_cmd;
use predicates::prelude::*;

#[test]
fn test_encrypt_command_basic() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("encrypt")
        .arg("--text")
        .arg("Hello")
        .arg("--shift")
        .arg("3");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Encrypted: Khoor"));
}

#[test]
fn test_decrypt_command_basic() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("decrypt")
        .arg("--text")
        .arg("Khoor")
        .arg("--shift")
        .arg("3");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Decrypted: Hello"));
}

#[test]
fn test_encrypt_with_punctuation() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("encrypt")
        .arg("--text")
        .arg("Hello, World!")
        .arg("--shift")
        .arg("5");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Encrypted: Mjqqt, Btwqi!"));
}

#[test]
fn test_decrypt_roundtrip() {
    // First encrypt
    let mut encrypt_cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    let encrypt_output = encrypt_cmd
        .arg("encrypt")
        .arg("--text")
        .arg("Secret Message")
        .arg("--shift")
        .arg("7")
        .output()
        .unwrap();

    let encrypted_text = String::from_utf8(encrypt_output.stdout).unwrap();
    // Extract just the encrypted text (remove "Encrypted: " prefix and newline)
    let encrypted_value = encrypted_text.trim().strip_prefix("Encrypted: ").unwrap();

    // Then decrypt
    let mut decrypt_cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    decrypt_cmd
        .arg("decrypt")
        .arg("--text")
        .arg(encrypted_value)
        .arg("--shift")
        .arg("7");

    decrypt_cmd
        .assert()
        .success()
        .stdout(predicate::str::contains("Decrypted: Secret Message"));
}

#[test]
fn test_zero_shift() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("encrypt")
        .arg("--text")
        .arg("NoChange")
        .arg("--shift")
        .arg("0");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Encrypted: NoChange"));
}

#[test]
fn test_large_shift_value() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("encrypt")
        .arg("--text")
        .arg("Test")
        .arg("--shift")
        .arg("52");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Encrypted: Test"));
}

#[test]
fn test_rot13() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("encrypt")
        .arg("--text")
        .arg("Hello")
        .arg("--shift")
        .arg("13");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Encrypted: Uryyb"));
}

#[test]
fn test_empty_text() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("encrypt")
        .arg("--text")
        .arg("")
        .arg("--shift")
        .arg("5");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Encrypted: "));
}

#[test]
fn test_numbers_and_special_chars() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("encrypt")
        .arg("--text")
        .arg("Test123!@#")
        .arg("--shift")
        .arg("3");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Encrypted: Whvw123!@#"));
}

#[test]
fn test_uppercase_letters() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("encrypt")
        .arg("--text")
        .arg("HELLO")
        .arg("--shift")
        .arg("3");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Encrypted: KHOOR"));
}

#[test]
fn test_lowercase_letters() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("encrypt")
        .arg("--text")
        .arg("hello")
        .arg("--shift")
        .arg("3");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Encrypted: khoor"));
}

#[test]
fn test_mixed_case() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("encrypt")
        .arg("--text")
        .arg("HeLLo WoRLd")
        .arg("--shift")
        .arg("1");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Encrypted: IfMMp XpSMe"));
}

#[test]
fn test_alphabet_wraparound() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("encrypt")
        .arg("--text")
        .arg("xyz")
        .arg("--shift")
        .arg("3");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Encrypted: abc"));
}

#[test]
fn test_full_sentence() {
    let mut cmd = cargo_bin_cmd!("rust-secret-cipher-cli");
    cmd.arg("encrypt")
        .arg("--text")
        .arg("The quick brown fox jumps over the lazy dog")
        .arg("--shift")
        .arg("5");

    cmd.assert().success().stdout(predicate::str::contains(
        "Encrypted: Ymj vznhp gwtbs ktc ozrux tajw ymj qfed itl",
    ));
}
