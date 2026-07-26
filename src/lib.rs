use std::str::FromStr;

pub mod error;
pub use error::DecodeError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticType {
    Uint256,
    Address,
    Bool,
    Bytes32,
    Uint8,
}

impl FromStr for StaticType {
    type Err = DecodeError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "uint256" => Ok(Self::Uint256),
            "address" => Ok(Self::Address),
            "bool" => Ok(Self::Bool),
            "bytes32" => Ok(Self::Bytes32),
            "uint8" => Ok(Self::Uint8),
            other => Err(DecodeError::UnknownType(other.to_string())),
        }
    }
}

impl StaticType {
    pub fn name(self) -> &'static str {
        match self {
            Self::Uint256 => "uint256",
            Self::Address => "address",
            Self::Bool => "bool",
            Self::Bytes32 => "bytes32",
            Self::Uint8 => "uint8",
        }
    }
}

pub fn parse_hex(input: &str) -> Result<Vec<u8>, DecodeError> {
    let trimmed = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input);
    if trimmed.is_empty() {
        return Err(DecodeError::EmptyInput);
    }
    if trimmed.len() % 2 != 0 {
        return Err(DecodeError::OddHexLength(trimmed.len()));
    }
    let bytes = trimmed.as_bytes();
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0;
    while i < bytes.len() {
        let hi = hex_nibble(bytes[i])?;
        let lo = hex_nibble(bytes[i + 1])?;
        out.push((hi << 4) | lo);
        i += 2;
    }
    Ok(out)
}

fn hex_nibble(byte: u8) -> Result<u8, DecodeError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        other => Err(DecodeError::InvalidHex((other as char).to_string())),
    }
}

pub fn decode_types(types: &[StaticType], data: &[u8]) -> Result<Vec<String>, DecodeError> {
    let expected = types.len() * 32;
    if data.len() != expected {
        return Err(DecodeError::InvalidLength {
            expected,
            actual: data.len(),
        });
    }
    let mut values = Vec::with_capacity(types.len());
    for (idx, ty) in types.iter().enumerate() {
        let start = idx * 32;
        let mut word = [0u8; 32];
        word.copy_from_slice(&data[start..start + 32]);
        values.push(decode_word(*ty, &word)?);
    }
    Ok(values)
}

pub fn decode_word(ty: StaticType, word: &[u8; 32]) -> Result<String, DecodeError> {
    match ty {
        StaticType::Uint256 => Ok(format!("0x{}", hex_encode(word))),
        StaticType::Bytes32 => Ok(format!("0x{}", hex_encode(word))),
        StaticType::Address => {
            if word[..12].iter().any(|byte| *byte != 0) {
                return Err(DecodeError::NonZeroPadding {
                    ty: ty.name().to_string(),
                });
            }
            Ok(format!("0x{}", hex_encode(&word[12..])))
        }
        StaticType::Bool => {
            if word[..31].iter().any(|byte| *byte != 0) || word[31] > 1 {
                return Err(DecodeError::ValueOutOfRange {
                    ty: ty.name().to_string(),
                });
            }
            Ok(if word[31] == 1 { "true".into() } else { "false".into() })
        }
        StaticType::Uint8 => {
            if word[..31].iter().any(|byte| *byte != 0) {
                return Err(DecodeError::ValueOutOfRange {
                    ty: ty.name().to_string(),
                });
            }
            Ok(word[31].to_string())
        }
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}
