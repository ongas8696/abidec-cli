use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    EmptyInput,
    InvalidHex(String),
    OddHexLength(usize),
    InvalidLength { expected: usize, actual: usize },
    UnknownType(String),
    ValueOutOfRange { ty: String },
    NonZeroPadding { ty: String },
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => write!(f, "input is empty"),
            Self::InvalidHex(ch) => write!(f, "invalid hex character: {ch}"),
            Self::OddHexLength(len) => write!(f, "hex payload has odd length: {len}"),
            Self::InvalidLength { expected, actual } => {
                write!(f, "expected {expected} bytes, got {actual}")
            }
            Self::UnknownType(ty) => write!(f, "unknown static type: {ty}"),
            Self::ValueOutOfRange { ty } => write!(f, "{ty} value is out of range"),
            Self::NonZeroPadding { ty } => write!(f, "{ty} has non-zero padding"),
        }
    }
}

impl std::error::Error for DecodeError {}
