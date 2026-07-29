use eip55::{checksum, AddressError};

#[test]
fn checksums_published_vectors() {
    let vectors = [
        ("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359", "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359"),
        ("0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed", "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed"),
        ("0xdbf03b407c01e7cd3cbea99509d93f8dddc8c6fb", "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB"),
    ];
    for (input, expected) in vectors {
        assert_eq!(checksum(input).unwrap(), expected);
    }
}

#[test]
fn accepts_uppercase_prefix_and_mixed_case_input() {
    let input = "0X5AAEB6053F3E94C9B9A09F33669435E7EF1BEAED";
    assert_eq!(checksum(input).unwrap(), "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed");
}

#[test]
fn prefixless_input_is_supported() {
    let input = "5aaeb6053f3e94c9b9a09f33669435e7ef1beaed";
    assert_eq!(checksum(input).unwrap(), "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed");
}

#[test]
fn rejects_wrong_length() {
    assert_eq!(checksum("0x1234"), Err(AddressError::InvalidLength { found: 4 }));
}

#[test]
fn rejects_non_hex_characters() {
    let result = checksum("0xzz6916095ca1df60bb79ce92ce3ea74c37c5d359");
    match result {
        Err(AddressError::InvalidHex { index, byte }) => {
            assert_eq!(index, 0);
            assert_eq!(byte, b'z');
        }
        other => panic!("unexpected result: {other:?}"),
    }
}
