use rlp_enc::{bytes_to_hex, encode, encode_hex, hex_to_bytes, parse_list, Item};

fn bytes(input: &[u8]) -> Item {
    Item::Bytes(input.to_vec())
}

#[test]
fn single_byte_below_offset_is_itself() {
    assert_eq!(encode(&bytes(&[0x00])), vec![0x00]);
    assert_eq!(encode(&bytes(&[0x7f])), vec![0x7f]);
}

#[test]
fn single_byte_at_offset_gets_prefix() {
    assert_eq!(encode(&bytes(&[0x80])), vec![0x81, 0x80]);
}

#[test]
fn empty_values() {
    assert_eq!(encode_hex(&bytes(&[])), "0x80");
    assert_eq!(encode_hex(&Item::List(Vec::new())), "0xc0");
}

#[test]
fn short_string() {
    assert_eq!(encode_hex(&bytes(b"dog")), "0x83646f67");
}

#[test]
fn short_list_of_strings() {
    let item = Item::List(vec![bytes(b"cat"), bytes(b"dog")]);
    assert_eq!(encode_hex(&item), "0xc88363617483646f67");
}

#[test]
fn leading_zero_is_preserved() {
    assert_eq!(encode_hex(&Item::Bytes(vec![0x04, 0x00])), "0x820400");
}

#[test]
fn nested_empty_lists() {
    let item = Item::List(vec![
        Item::List(Vec::new()),
        Item::List(vec![Item::List(Vec::new())]),
    ]);
    assert_eq!(encode_hex(&item), "0xc3c0c1c0");
}

#[test]
fn parses_comma_separated_atoms() {
    let item = parse_list("0x01,0x02,0x03").expect("valid input");
    assert_eq!(encode_hex(&item), "0xc3010203");
    assert_eq!(
        item,
        Item::List(vec![bytes(&[0x01]), bytes(&[0x02]), bytes(&[0x03])])
    );
}

#[test]
fn hex_accepts_optional_prefix() {
    assert_eq!(hex_to_bytes("0x646f67").unwrap(), b"dog".to_vec());
    assert_eq!(hex_to_bytes("646f67").unwrap(), b"dog".to_vec());
    assert_eq!(hex_to_bytes("0x").unwrap(), Vec::<u8>::new());
}

#[test]
fn hex_render_is_lower_case() {
    assert_eq!(bytes_to_hex(&[0xde, 0xad, 0xbe, 0xef]), "0xdeadbeef");
}
