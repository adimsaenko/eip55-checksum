# eip55-checksum

`eip55-checksum` applies EIP-55 mixed-case checksum casing to 20-byte Ethereum addresses. It accepts addresses with or without a `0x` prefix and prints the canonical checksummed form.

## Quick start

```console
$ cargo run --quiet -- checksum 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

Install from source when you want the binary on your path:

```console
$ git clone https://github.com/adimsaenko/eip55-checksum
$ cd eip55-checksum
$ cargo install --path .
```

Then:

```console
$ eip55-checksum checksum 0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed
0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed
```

## How it works

1. Validate that the input is exactly 40 hexadecimal characters after an optional `0x` or `0X` prefix.
2. Lowercase the address and hash those ASCII bytes with Keccak-256.
3. Walk the lowercase address nibble by nibble. When a hex letter's matching hash nibble is 8 or higher, uppercase that letter.
4. Return the `0x`-prefixed result.

The implementation is std-only. Keccak-256 lives in `src/lib.rs`; the CLI in `src/main.rs` is a thin wrapper around `checksum`.

## Options and exit codes

`eip55-checksum checksum <address>` is the only command.

| Exit code | Meaning |
| --- | --- |
| 0 | Checksummed address printed |
| 2 | Missing command, missing address, invalid length, or non-hex input |

Errors are written to stderr. The checksum result is written to stdout.

## Examples

Input can be prefixless:

```console
$ cargo run --quiet -- checksum 5aaeb6053f3e94c9b9a09f33669435e7ef1beaed
0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed
```

Invalid input fails without producing a partial address:

```console
$ cargo run --quiet -- checksum 0x1234
error: expected 40 hex characters, found 4
$ echo $?
2
```

## Development and tests

```console
$ cargo fmt --check
$ cargo check --all-targets
$ cargo test
```

The integration tests in `tests/eip55.rs` cover the published EIP-55 vectors, prefix handling, length checks, and invalid hex errors.

## Limitations

This tool only checksums address text. It does not validate EIP-55 signatures, query chain state, or confirm that an address exists. The license is MIT.
