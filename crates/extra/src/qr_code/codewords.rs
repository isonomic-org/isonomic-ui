// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The data side of a QR code: capacities, modes, the bit stream and
//! Reed-Solomon error correction, interleaved into codewords.

/// How much of the code can be damaged and still read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EcLevel {
    /// About 7 per cent.
    Low,
    /// About 15 per cent, the default.
    #[default]
    Medium,
    /// About 25 per cent.
    Quartile,
    /// About 30 per cent, for a code with a logo over it.
    High,
}

impl EcLevel {
    pub(super) fn index(self) -> usize {
        self as usize
    }

    /// The two bits the format information carries for this level.
    pub(super) fn format_bits(self) -> u32 {
        match self {
            Self::Low => 1,
            Self::Medium => 0,
            Self::Quartile => 3,
            Self::High => 2,
        }
    }
}

/// Why a text has no QR code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QrError {
    /// The text is longer than a version 40 code holds at this level.
    TooLong,
}

/// The error correction codewords in each block, by level and version.
pub(super) const ECC_PER_BLOCK: [[u8; 41]; 4] = [
    [
        0, 7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28,
        30, 30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
    [
        0, 10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28,
        28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
    ],
    [
        0, 13, 22, 18, 26, 18, 24, 18, 22, 20, 24, 28, 26, 24, 20, 30, 24, 28, 28, 26, 30, 28, 30,
        30, 30, 30, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
    [
        0, 17, 28, 22, 16, 22, 28, 26, 26, 24, 28, 24, 28, 22, 24, 24, 30, 28, 28, 26, 28, 30, 24,
        30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30,
    ],
];

/// The number of error correction blocks, by level and version.
pub(super) const BLOCKS: [[u8; 41]; 4] = [
    [
        0, 1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13,
        14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25,
    ],
    [
        0, 1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21,
        23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49,
    ],
    [
        0, 1, 1, 2, 2, 4, 4, 6, 6, 8, 8, 8, 10, 12, 16, 12, 17, 16, 18, 21, 20, 23, 23, 25, 27, 29,
        34, 34, 35, 38, 40, 43, 45, 48, 51, 53, 56, 59, 62, 65, 68,
    ],
    [
        0, 1, 1, 2, 4, 4, 4, 5, 6, 8, 8, 11, 11, 16, 16, 18, 16, 19, 21, 25, 25, 25, 34, 30, 32,
        35, 37, 40, 42, 45, 48, 51, 54, 57, 60, 63, 66, 70, 74, 77, 81,
    ],
];

pub(super) const ALPHANUMERIC: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

/// The modules of a version, less the function patterns, that hold data and
/// error correction bits.
pub fn raw_data_modules(version: usize) -> usize {
    let v = version;
    let mut result = (16 * v + 128) * v + 64;
    if v >= 2 {
        let align = v / 7 + 2;
        result -= (25 * align - 10) * align - 55;
        if v >= 7 {
            result -= 36;
        }
    }
    result
}

/// The data codewords a version holds at a level.
pub fn data_codewords(version: usize, level: EcLevel) -> usize {
    let l = level.index();
    raw_data_modules(version) / 8
        - usize::from(ECC_PER_BLOCK[l][version]) * usize::from(BLOCKS[l][version])
}

/// The centres of the alignment patterns along one axis.
pub fn alignment_positions(version: usize) -> Vec<usize> {
    if version == 1 {
        return Vec::new();
    }
    let count = version / 7 + 2;
    let step = (version * 8 + count * 3 + 5) / (count * 4 - 4) * 2;
    let size = version * 4 + 17;
    let mut result: Vec<usize> = (0..count - 1).map(|i| size - 7 - i * step).collect();
    result.push(6);
    result.reverse();
    result
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mode {
    Numeric,
    Alphanumeric,
    Byte,
}

impl Mode {
    pub(super) fn of(text: &str) -> Self {
        if text.bytes().all(|b| b.is_ascii_digit()) {
            Self::Numeric
        } else if text.chars().all(|c| ALPHANUMERIC.contains(c)) {
            Self::Alphanumeric
        } else {
            Self::Byte
        }
    }

    pub(super) fn indicator(self) -> u32 {
        match self {
            Self::Numeric => 1,
            Self::Alphanumeric => 2,
            Self::Byte => 4,
        }
    }

    pub(super) fn count_bits(self, version: usize) -> usize {
        let range = match version {
            1..=9 => 0,
            10..=26 => 1,
            _ => 2,
        };
        match self {
            Self::Numeric => [10, 12, 14][range],
            Self::Alphanumeric => [9, 11, 13][range],
            Self::Byte => [8, 16, 16][range],
        }
    }
}

#[derive(Default)]
pub(super) struct Bits(pub(super) Vec<bool>);

impl Bits {
    pub(super) fn push(&mut self, value: u32, len: usize) {
        for i in (0..len).rev() {
            self.0.push((value >> i) & 1 == 1);
        }
    }
}

/// The payload bits of `text` in `mode`, without the header.
pub(super) fn payload(text: &str, mode: Mode) -> Bits {
    let mut bits = Bits::default();
    match mode {
        Mode::Numeric => {
            for chunk in text.as_bytes().chunks(3) {
                let n = chunk.iter().fold(0u32, |n, b| n * 10 + u32::from(b - b'0'));
                bits.push(n, chunk.len() * 3 + 1);
            }
        }
        Mode::Alphanumeric => {
            let value = |c: char| ALPHANUMERIC.find(c).expect("checked by Mode::of") as u32;
            let chars: Vec<char> = text.chars().collect();
            for pair in chars.chunks(2) {
                match pair {
                    [a, b] => bits.push(value(*a) * 45 + value(*b), 11),
                    [a] => bits.push(value(*a), 6),
                    _ => {}
                }
            }
        }
        Mode::Byte => {
            for b in text.bytes() {
                bits.push(u32::from(b), 8);
            }
        }
    }
    bits
}

/// The data codewords for `text`, with the smallest version that holds it.
pub(super) fn data_for(text: &str, level: EcLevel) -> Result<(usize, Vec<u8>), QrError> {
    let mode = Mode::of(text);
    let body = payload(text, mode);
    let count = match mode {
        Mode::Byte => text.len(),
        _ => text.chars().count(),
    };
    let version = (1..=40)
        .find(|&v| {
            let bits = 4 + mode.count_bits(v) + body.0.len();
            count < (1 << mode.count_bits(v)) && bits <= data_codewords(v, level) * 8
        })
        .ok_or(QrError::TooLong)?;
    let capacity = data_codewords(version, level) * 8;
    let mut bits = Bits::default();
    bits.push(mode.indicator(), 4);
    bits.push(count as u32, mode.count_bits(version));
    bits.0.extend(body.0);
    let terminator = (capacity - bits.0.len()).min(4);
    bits.push(0, terminator);
    let pad = (8 - bits.0.len() % 8) % 8;
    bits.push(0, pad);
    let mut bytes: Vec<u8> = bits
        .0
        .chunks(8)
        .map(|byte| byte.iter().fold(0u8, |n, &b| (n << 1) | u8::from(b)))
        .collect();
    for pad in [0xEC, 0x11].into_iter().cycle() {
        if bytes.len() * 8 >= capacity {
            break;
        }
        bytes.push(pad);
    }
    Ok((version, bytes))
}

/// Multiply in GF(2^8) with the QR polynomial 0x11D.
pub(super) fn gf_mul(x: u8, y: u8) -> u8 {
    let mut z: u32 = 0;
    for i in (0..8).rev() {
        z = (z << 1) ^ ((z >> 7) * 0x11D);
        z ^= ((u32::from(y) >> i) & 1) * u32::from(x);
    }
    z as u8
}

/// The Reed-Solomon generator polynomial of `degree`, highest power first,
/// its leading 1 left out.
pub(super) fn rs_divisor(degree: usize) -> Vec<u8> {
    let mut result = vec![0u8; degree];
    result[degree - 1] = 1;
    let mut root = 1u8;
    for _ in 0..degree {
        for j in 0..degree {
            result[j] = gf_mul(result[j], root);
            if j + 1 < degree {
                result[j] ^= result[j + 1];
            }
        }
        root = gf_mul(root, 0x02);
    }
    result
}

/// The error correction codewords of `data`.
pub fn rs_remainder(data: &[u8], degree: usize) -> Vec<u8> {
    let divisor = rs_divisor(degree);
    let mut result = vec![0u8; degree];
    for &b in data {
        let factor = b ^ result.remove(0);
        result.push(0);
        for (r, &d) in result.iter_mut().zip(&divisor) {
            *r ^= gf_mul(d, factor);
        }
    }
    result
}

/// The data split into blocks, each with its error correction, interleaved.
pub(super) fn interleave(version: usize, level: EcLevel, data: &[u8]) -> Vec<u8> {
    let l = level.index();
    let blocks = usize::from(BLOCKS[l][version]);
    let ecc = usize::from(ECC_PER_BLOCK[l][version]);
    let raw = raw_data_modules(version) / 8;
    let short = blocks - raw % blocks;
    let short_len = raw / blocks;
    let mut split: Vec<Vec<u8>> = Vec::with_capacity(blocks);
    let mut k = 0;
    for i in 0..blocks {
        let len = short_len - ecc + usize::from(i >= short);
        let mut block = data[k..k + len].to_vec();
        k += len;
        let check = rs_remainder(&block, ecc);
        if i < short {
            block.push(0);
        }
        block.extend(check);
        split.push(block);
    }
    let mut result = Vec::with_capacity(raw);
    for i in 0..split[0].len() {
        for (j, block) in split.iter().enumerate() {
            if i != short_len - ecc || j >= short {
                result.push(block[i]);
            }
        }
    }
    result
}

/// The 15 format bits for a level and mask, BCH-coded and masked.
pub fn format_bits(level: EcLevel, mask: u8) -> u32 {
    let data = (level.format_bits() << 3) | u32::from(mask);
    let mut rem = data;
    for _ in 0..10 {
        rem = (rem << 1) ^ ((rem >> 9) * 0x537);
    }
    ((data << 10) | rem) ^ 0x5412
}

/// The 18 version bits, for versions 7 and up.
pub fn version_bits(version: usize) -> u32 {
    let mut rem = version as u32;
    for _ in 0..12 {
        rem = (rem << 1) ^ ((rem >> 11) * 0x1F25);
    }
    ((version as u32) << 12) | rem
}
