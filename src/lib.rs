//! Minimal RLP encoder for nested byte arrays.
//!
//! Only the encoder lives here for now; the hex parser lands with the CLI.

/// A byte string or a nested list of items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// Raw bytes, never interpreted as an integer.
    Bytes(Vec<u8>),
    /// Ordered children, encoded depth first.
    List(Vec<Item>),
}

/// Encode an item into its RLP byte form.
pub fn encode(item: &Item) -> Vec<u8> {
    let mut out = Vec::new();
    encode_into(item, &mut out);
    out
}

fn encode_into(item: &Item, out: &mut Vec<u8>) {
    match item {
        Item::Bytes(bytes) => encode_bytes_into(bytes, out),
        Item::List(children) => {
            let mut payload = Vec::new();
            for child in children {
                encode_into(child, &mut payload);
            }
            write_header(payload.len(), 0xc0, out);
            out.extend_from_slice(&payload);
        }
    }
}

fn encode_bytes_into(bytes: &[u8], out: &mut Vec<u8>) {
    if bytes.len() == 1 && bytes[0] < 0x80 {
        out.push(bytes[0]);
        return;
    }
    write_header(bytes.len(), 0x80, out);
    out.extend_from_slice(bytes);
}

/// Write a short or long form header for a payload of `len` bytes.
fn write_header(len: usize, offset: u8, out: &mut Vec<u8>) {
    if len <= 55 {
        out.push(offset + len as u8);
        return;
    }
    let raw = len.to_be_bytes();
    let first = raw
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(raw.len() - 1);
    let significant = &raw[first..];
    out.push(offset + 55 + significant.len() as u8);
    out.extend_from_slice(significant);
}
