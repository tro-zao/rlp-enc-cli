//! Minimal RLP encoder for nested byte arrays.
//!
//! The crate exposes an [`Item`] tree, an [`encode`] function that turns the
//! tree into RLP bytes, and a parser that reads hex atoms and bracketed lists
//! from a command line string.

use std::fmt;

/// A byte string or a nested list of items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// Raw bytes, never interpreted as an integer.
    Bytes(Vec<u8>),
    /// Ordered children, encoded depth first.
    List(Vec<Item>),
}

/// Problems found while parsing input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RlpError {
    /// No atoms were supplied.
    EmptyInput,
    /// An atom has an uneven number of hex digits.
    OddHexLength(String),
    /// An atom contains a character outside the hex range.
    InvalidHex(String),
    /// A bracket was left open, or a closing bracket appeared on its own.
    UnbalancedBrackets,
    /// More tokens followed a complete expression.
    TrailingInput,
}

impl fmt::Display for RlpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RlpError::EmptyInput => write!(f, "no input to encode"),
            RlpError::OddHexLength(atom) => write!(f, "odd hex length in {}", atom),
            RlpError::InvalidHex(atom) => write!(f, "invalid hex digit in {}", atom),
            RlpError::UnbalancedBrackets => write!(f, "unbalanced square brackets"),
            RlpError::TrailingInput => write!(f, "trailing input after expression"),
        }
    }
}

impl std::error::Error for RlpError {}

/// Encode an item into its RLP byte form.
pub fn encode(item: &Item) -> Vec<u8> {
    let mut out = Vec::new();
    encode_into(item, &mut out);
    out
}

/// Encode an item and render the result as lower case hex.
pub fn encode_hex(item: &Item) -> String {
    bytes_to_hex(&encode(item))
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

/// Decode a hex atom, with or without a `0x` prefix.
pub fn hex_to_bytes(atom: &str) -> Result<Vec<u8>, RlpError> {
    let body = atom
        .strip_prefix("0x")
        .or_else(|| atom.strip_prefix("0X"))
        .unwrap_or(atom);
    let digits: Vec<char> = body.chars().collect();
    if digits.is_empty() {
        return Ok(Vec::new());
    }
    if digits.len() % 2 != 0 {
        return Err(RlpError::OddHexLength(atom.to_string()));
    }
    let mut out = Vec::with_capacity(digits.len() / 2);
    for pair in digits.chunks(2) {
        let high = pair[0]
            .to_digit(16)
            .ok_or_else(|| RlpError::InvalidHex(atom.to_string()))?;
        let low = pair[1]
            .to_digit(16)
            .ok_or_else(|| RlpError::InvalidHex(atom.to_string()))?;
        out.push((high as u8) << 4 | low as u8);
    }
    Ok(out)
}

/// Render bytes as a lower case `0x` prefixed string.
pub fn bytes_to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(2 + bytes.len() * 2);
    out.push_str("0x");
    for byte in bytes {
        out.push_str(&format!("{:02x}", byte));
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Open,
    Close,
    Comma,
    Atom(String),
}

fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut atom = String::new();
    for ch in input.chars() {
        match ch {
            '[' => {
                flush_atom(&mut atom, &mut tokens);
                tokens.push(Token::Open);
            }
            ']' => {
                flush_atom(&mut atom, &mut tokens);
                tokens.push(Token::Close);
            }
            ',' => {
                flush_atom(&mut atom, &mut tokens);
                tokens.push(Token::Comma);
            }
            other if other.is_whitespace() => flush_atom(&mut atom, &mut tokens),
            other => atom.push(other),
        }
    }
    flush_atom(&mut atom, &mut tokens);
    tokens
}

fn flush_atom(atom: &mut String, tokens: &mut Vec<Token>) {
    if !atom.is_empty() {
        tokens.push(Token::Atom(std::mem::take(atom)));
    }
}

/// Parse exactly one expression, which may be a nested list.
pub fn parse(input: &str) -> Result<Item, RlpError> {
    let tokens = tokenize(input);
    if tokens.is_empty() {
        return Err(RlpError::EmptyInput);
    }
    let mut pos = 0;
    let item = parse_item(&tokens, &mut pos)?;
    if pos != tokens.len() {
        return Err(RlpError::TrailingInput);
    }
    Ok(item)
}

/// Parse a comma separated sequence and wrap it in one outer list.
pub fn parse_list(input: &str) -> Result<Item, RlpError> {
    let tokens = tokenize(input);
    if tokens.is_empty() {
        return Err(RlpError::EmptyInput);
    }
    let mut pos = 0;
    let mut children = Vec::new();
    loop {
        children.push(parse_item(&tokens, &mut pos)?);
        match tokens.get(pos) {
            Some(Token::Comma) => pos += 1,
            None => break,
            _ => return Err(RlpError::TrailingInput),
        }
    }
    Ok(Item::List(children))
}

fn parse_item(tokens: &[Token], pos: &mut usize) -> Result<Item, RlpError> {
    match tokens.get(*pos) {
        Some(Token::Atom(text)) => {
            *pos += 1;
            Ok(Item::Bytes(hex_to_bytes(text)?))
        }
        Some(Token::Open) => {
            *pos += 1;
            let mut children = Vec::new();
            if tokens.get(*pos) == Some(&Token::Close) {
                *pos += 1;
                return Ok(Item::List(children));
            }
            loop {
                children.push(parse_item(tokens, pos)?);
                match tokens.get(*pos) {
                    Some(Token::Comma) => *pos += 1,
                    Some(Token::Close) => {
                        *pos += 1;
                        break;
                    }
                    _ => return Err(RlpError::UnbalancedBrackets),
                }
            }
            Ok(Item::List(children))
        }
        _ => Err(RlpError::UnbalancedBrackets),
    }
}
