use std::fmt;

const RATE: usize = 136;
const ROUNDS: usize = 24;

const ROTATION: [u32; 25] = [
    0, 1, 62, 28, 27,
    36, 44, 6, 55, 20,
    3, 10, 43, 25, 39,
    41, 45, 15, 21, 8,
    18, 2, 61, 56, 14,
];

const ROUND_CONSTANTS: [u64; ROUNDS] = [
    0x0000000000000001,
    0x0000000000008082,
    0x800000000000808a,
    0x8000000080008000,
    0x000000000000808b,
    0x0000000080000001,
    0x8000000080008081,
    0x8000000000008009,
    0x000000000000008a,
    0x0000000000000088,
    0x0000000080008009,
    0x000000008000000a,
    0x000000008000808b,
    0x800000000000008b,
    0x8000000000008089,
    0x8000000000008003,
    0x8000000000008002,
    0x8000000000000080,
    0x000000000000800a,
    0x800000008000000a,
    0x8000000080008081,
    0x8000000000008080,
    0x0000000080000001,
    0x8000000080008008,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressError {
    InvalidLength { found: usize },
    InvalidHex { index: usize, byte: u8 },
}

impl fmt::Display for AddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AddressError::InvalidLength { found } => {
                write!(f, "expected 40 hex characters, found {found}")
            }
            AddressError::InvalidHex { index, byte } => {
                write!(f, "invalid hex byte 0x{byte:02x} at index {index}")
            }
        }
    }
}

impl std::error::Error for AddressError {}

fn keccak_f(state: &mut [u64; 25]) {
    for round in 0..ROUNDS {
        let mut c = [0u64; 5];
        for x in 0..5 {
            c[x] = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
        }
        for x in 0..5 {
            let d = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
            for y in 0..5 {
                state[x + 5 * y] ^= d;
            }
        }
        let mut b = [0u64; 25];
        for x in 0..5 {
            for y in 0..5 {
                let index = x + 5 * y;
                b[y + 5 * ((2 * x + 3 * y) % 5)] = state[index].rotate_left(ROTATION[index]);
            }
        }
        for x in 0..5 {
            for y in 0..5 {
                let index = x + 5 * y;
                state[index] = b[index]
                    ^ ((!b[(x + 1) % 5 + 5 * y]) & b[(x + 2) % 5 + 5 * y]);
            }
        }
        state[0] ^= ROUND_CONSTANTS[round];
    }
}

fn xor_block(state: &mut [u64; 25], block: &[u8]) {
    for i in 0..RATE / 8 {
        let mut chunk = [0u8; 8];
        chunk.copy_from_slice(&block[i * 8..i * 8 + 8]);
        state[i] ^= u64::from_le_bytes(chunk);
    }
}

pub fn keccak256(input: &[u8]) -> [u8; 32] {
    let mut state = [0u64; 25];
    let mut offset = 0;
    while offset + RATE <= input.len() {
        xor_block(&mut state, &input[offset..offset + RATE]);
        keccak_f(&mut state);
        offset += RATE;
    }
    let remaining = input.len() - offset;
    let mut block = [0u8; RATE];
    block[..remaining].copy_from_slice(&input[offset..]);
    block[remaining] ^= 0x01;
    block[RATE - 1] ^= 0x80;
    xor_block(&mut state, &block);
    keccak_f(&mut state);
    let mut output = [0u8; 32];
    for i in 0..32 {
        output[i] = ((state[i / 8] >> (8 * (i % 8))) & 0xff) as u8;
    }
    output
}

fn strip_prefix(input: &str) -> &str {
    if let Some(rest) = input.strip_prefix("0x") {
        rest
    } else if let Some(rest) = input.strip_prefix("0X") {
        rest
    } else {
        input
    }
}

pub fn checksum(input: &str) -> Result<String, AddressError> {
    let raw = strip_prefix(input);
    if raw.len() != 40 {
        return Err(AddressError::InvalidLength { found: raw.len() });
    }

    let mut lower = String::with_capacity(40);
    for (index, byte) in raw.bytes().enumerate() {
        if !byte.is_ascii_hexdigit() {
            return Err(AddressError::InvalidHex { index, byte });
        }
        lower.push(byte.to_ascii_lowercase() as char);
    }

    let hash = keccak256(lower.as_bytes());
    let mut output = String::with_capacity(42);
    output.push_str("0x");
    for (index, byte) in lower.bytes().enumerate() {
        if byte.is_ascii_alphabetic() {
            let nibble = if index % 2 == 0 {
                hash[index / 2] >> 4
            } else {
                hash[index / 2] & 0x0f
            };
            if nibble >= 8 {
                output.push(byte.to_ascii_uppercase() as char);
                continue;
            }
        }
        output.push(byte as char);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keccak256_empty_vector() {
        let digest = keccak256(b"");
        let expected = "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470";
        let actual: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(actual, expected);
    }
}
