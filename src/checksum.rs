#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    Crc32,
    Adler32,
}

impl Algorithm {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.to_ascii_lowercase().as_str() {
            "crc32" => Ok(Self::Crc32),
            "adler32" => Ok(Self::Adler32),
            other => Err(format!("unknown algorithm: {other}")),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Crc32 => "crc32",
            Self::Adler32 => "adler32",
        }
    }
}

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = 0u32.wrapping_sub(crc & 1);
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

pub fn adler32(data: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65_521;
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + u32::from(byte)) % MOD_ADLER;
        b = (b + a) % MOD_ADLER;
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_known_vector() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn adler32_known_vector() {
        assert_eq!(adler32(b"123456789"), 0x091e_01de);
    }

    #[test]
    fn empty_input_has_standard_values() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(adler32(b""), 1);
    }

    #[test]
    fn algorithm_names_round_trip() {
        for value in ["crc32", "adler32"] {
            let algorithm = Algorithm::parse(value).unwrap();
            assert_eq!(algorithm.name(), value);
        }
    }

    #[test]
    fn unknown_algorithm_is_rejected() {
        assert!(Algorithm::parse("md5").is_err());
    }
}
