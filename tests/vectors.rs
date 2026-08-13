#[path = "../src/checksum.rs"]
mod checksum;

use checksum::{adler32, crc32, Algorithm};

#[test]
fn crc32_matches_standard_vector() {
    assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
}

#[test]
fn adler32_matches_standard_vector() {
    assert_eq!(adler32(b"123456789"), 0x091e_01de);
}

#[test]
fn parser_accepts_mixed_case() {
    assert_eq!(Algorithm::parse("CRC32").unwrap(), Algorithm::Crc32);
    assert_eq!(Algorithm::parse("Adler32").unwrap(), Algorithm::Adler32);
}

#[test]
fn empty_slices_use_initial_values() {
    assert_eq!(crc32(&[]), 0);
    assert_eq!(adler32(&[]), 1);
}
