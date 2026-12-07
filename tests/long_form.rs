use rlp_enc::{bytes_to_hex, encode, Item};

fn repeated(byte: u8, len: usize) -> Vec<u8> {
    vec![byte; len]
}

#[test]
fn fifty_five_byte_string_stays_short() {
    let item = Item::Bytes(repeated(0x61, 55));
    let encoded = encode(&item);
    assert_eq!(encoded.len(), 56);
    assert_eq!(encoded[0], 0xb7);
}

#[test]
fn fifty_six_byte_string_uses_long_form() {
    let item = Item::Bytes(repeated(0x61, 56));
    let encoded = encode(&item);
    assert_eq!(&encoded[..2], &[0xb8, 0x38]);
    assert_eq!(encoded.len(), 58);
}

#[test]
fn two_byte_length_prefix() {
    let item = Item::Bytes(repeated(0x00, 256));
    let encoded = encode(&item);
    assert_eq!(&encoded[..3], &[0xb9, 0x01, 0x00]);
    assert_eq!(encoded.len(), 259);
}

#[test]
fn long_list_payload_uses_list_offset() {
    let children: Vec<Item> = (0..60).map(|_| Item::Bytes(Vec::new())).collect();
    let encoded = encode(&Item::List(children));
    assert_eq!(&encoded[..2], &[0xf8, 0x3c]);
    assert_eq!(bytes_to_hex(&encoded[..4]), "0xf83c8080");
}
