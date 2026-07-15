# rlp-enc-cli

RLP is the serialization format Ethereum uses for transactions, blocks and
account state. The rules are short, but the edges are easy to miss: a single
byte below `0x80` is its own encoding, the short form stops at 55 bytes, and
anything longer needs a length-of-length prefix. This crate encodes nested
byte arrays from the command line so a fixture can be checked without a full
client.

## Behaviour

- Hex atoms work with or without the `0x` prefix.
- One byte below `0x80` encodes to itself, not to `0x81` plus that byte.
- Empty byte strings become `0x80`; empty lists become `0xc0`.
- Payloads of 56 bytes or more switch to the long form and append the big
  endian length.
- Square brackets nest: `0x01,[0x02,0x03]` is a list holding one byte string
  and one inner list.
- Arguments are wrapped in one outer list unless `--scalar` is passed.
- Odd length atoms and non hex digits exit with status 1.

## Usage

```
$ rlpenc 0x01,0x02,0x03
0xc3010203
$ rlpenc --scalar 0x646f67
0x83646f67
$ rlpenc 0x01,[0x02,0x03]
0xc401c20203
```

## Caveats

- Encoder only; there is no decoder, so round trips live in the tests.
- Atoms are bytes, not integers, so `0x0400` keeps its leading zero.
- Nesting depth is bounded by the process stack.
- Only std is used, so the binary has no runtime dependencies.

## Tests

```
cargo test
```

Source: https://github.com/tro-zao/rlp-enc-cli
