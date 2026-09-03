# abidec-cli

Static ABI return-data decoder for the command line. It reads one or more static Solidity types and a hex payload, then prints each decoded value on its own line.

## Why

Small scripts often need to inspect a return payload without pulling in a full Ethereum client. This tool keeps the decoder local, dependency-free, and easy to pipe.

## Behavior

- Accepts `uint256`, `address`, `bool`, `bytes32`, and `uint8`.
- Reads exactly one 32-byte word per requested type.
- Rejects odd-length hex, non-hex characters, and wrong payload sizes.
- Validates address left-padding and boolean word shape.
- Prints values as `type value` so output remains readable in a terminal.

## Usage

```sh
cargo run -- uint256,address 0x000000000000000000000000000000000000000000000000000000000000002a00000000000000000000000000112233445566778899aabbccddeeff00112233
```

Output:

```text
uint256 0x000000000000000000000000000000000000000000000000000000000000002a
address 0x00112233445566778899aabbccddeeff00112233
```

The payload must contain one word per type:

```sh
cargo run -- bool 0x0000000000000000000000000000000000000000000000000000000000000001
```

## Edge cases

- `0x` alone is treated as empty input.
- `uint8` words must be zero-padded in the first 31 bytes.
- `bytes32` is printed verbatim as a 32-byte hex string.
- Hex input is case-insensitive; output is lowercase.

## Tests

```sh
cargo test
```

The test suite covers mixed-type payloads, padding failures, odd hex, and out-of-range boolean words.
