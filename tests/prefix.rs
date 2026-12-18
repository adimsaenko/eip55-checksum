use eip55::checksum;

#[test]
fn uppercase_prefix_matches_lowercase_prefix() {
    let lower = checksum("0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed").unwrap();
    let upper = checksum("0X5AAEB6053F3E94C9B9A09F33669435E7EF1BEAED").unwrap();
    assert_eq!(lower, upper);
}
