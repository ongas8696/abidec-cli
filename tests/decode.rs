use abidec::{decode_types, parse_hex, DecodeError, StaticType};

fn left_pad(value: &str) -> String {
    format!("{value:0>64}")
}

fn address_word(address: &str) -> String {
    format!("{}{}", "0".repeat(24), address)
}

#[test]
fn decodes_uint256_and_address() {
    let payload = format!(
        "0x{}{}",
        left_pad("2a"),
        address_word("00112233445566778899aabbccddeeff00112233")
    );
    let data = parse_hex(&payload).unwrap();
    let values = decode_types(&[StaticType::Uint256, StaticType::Address], &data).unwrap();
    assert_eq!(values[0], format!("0x{}", left_pad("2a")));
    assert_eq!(values[1], "0x00112233445566778899aabbccddeeff00112233");
}

#[test]
fn decodes_bool_and_uint8() {
    let payload = format!("0x{}{}", left_pad("01"), left_pad("ff"));
    let data = parse_hex(&payload).unwrap();
    let values = decode_types(&[StaticType::Bool, StaticType::Uint8], &data).unwrap();
    assert_eq!(values, vec!["true".to_string(), "255".to_string()]);
}

#[test]
fn rejects_bad_bool_word() {
    let data = parse_hex(&left_pad("02")).unwrap();
    let err = decode_types(&[StaticType::Bool], &data).unwrap_err();
    assert!(matches!(err, DecodeError::ValueOutOfRange { .. }));
}

#[test]
fn rejects_nonzero_address_padding() {
    let mut data = vec![0u8; 32];
    data[0] = 1;
    data[31] = 7;
    let err = decode_types(&[StaticType::Address], &data).unwrap_err();
    assert!(matches!(err, DecodeError::NonZeroPadding { .. }));
}

#[test]
fn rejects_odd_hex_and_unknown_types() {
    assert!(matches!(parse_hex("0xabc"), Err(DecodeError::OddHexLength(3))));
    assert!(matches!(
        "uint128".parse::<StaticType>(),
        Err(DecodeError::UnknownType(_))
    ));
}

#[test]
fn rejects_wrong_payload_size() {
    let data = parse_hex("0x00").unwrap();
    let err = decode_types(&[StaticType::Uint256], &data).unwrap_err();
    assert!(matches!(
        err,
        DecodeError::InvalidLength {
            expected: 32,
            actual: 1
        }
    ));
}
