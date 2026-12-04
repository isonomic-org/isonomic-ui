// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! QR code: a square code a phone camera reads, for sharing a link, pairing a device or a sign-in code.
//!
//! [`encode`] builds the code itself, following the QR model 2 standard:
//! numeric, alphanumeric or byte mode chosen from the text, the smallest
//! version (1 to 40) that holds it at the chosen error correction level,
//! Reed-Solomon error correction, and the mask with the lowest penalty.
//! [`QrCode`] draws it with its four-module quiet zone, dark on light in
//! both themes, since many readers cannot read a light-on-dark code.
//!
//! A screen reader hears the code's label, "QR code" by default, and the
//! text it holds. With [`QrCode::on_click`] the code becomes pressable, for
//! "copy the link" or "show larger".

use std::rc::Rc;

use isonomic_ui::base::PressableExt as _;
use isonomic_ui::component::PressTintExt as _;
use isonomic_ui::{
    App, Bounds, ClickEvent, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window, canvas, div, fill, point,
    prelude::FluentBuilder as _, px, size, white,
};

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
    fn index(self) -> usize {
        self as usize
    }

    /// The two bits the format information carries for this level.
    fn format_bits(self) -> u32 {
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
const ECC_PER_BLOCK: [[u8; 41]; 4] = [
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
const BLOCKS: [[u8; 41]; 4] = [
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

const ALPHANUMERIC: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";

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
enum Mode {
    Numeric,
    Alphanumeric,
    Byte,
}

impl Mode {
    fn of(text: &str) -> Self {
        if text.bytes().all(|b| b.is_ascii_digit()) {
            Self::Numeric
        } else if text.chars().all(|c| ALPHANUMERIC.contains(c)) {
            Self::Alphanumeric
        } else {
            Self::Byte
        }
    }

    fn indicator(self) -> u32 {
        match self {
            Self::Numeric => 1,
            Self::Alphanumeric => 2,
            Self::Byte => 4,
        }
    }

    fn count_bits(self, version: usize) -> usize {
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
struct Bits(Vec<bool>);

impl Bits {
    fn push(&mut self, value: u32, len: usize) {
        for i in (0..len).rev() {
            self.0.push((value >> i) & 1 == 1);
        }
    }
}

/// The payload bits of `text` in `mode`, without the header.
fn payload(text: &str, mode: Mode) -> Bits {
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
fn data_for(text: &str, level: EcLevel) -> Result<(usize, Vec<u8>), QrError> {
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
fn gf_mul(x: u8, y: u8) -> u8 {
    let mut z: u32 = 0;
    for i in (0..8).rev() {
        z = (z << 1) ^ ((z >> 7) * 0x11D);
        z ^= ((u32::from(y) >> i) & 1) * u32::from(x);
    }
    z as u8
}

/// The Reed-Solomon generator polynomial of `degree`, highest power first,
/// its leading 1 left out.
fn rs_divisor(degree: usize) -> Vec<u8> {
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
fn interleave(version: usize, level: EcLevel, data: &[u8]) -> Vec<u8> {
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

fn masked(mask: u8, x: usize, y: usize) -> bool {
    match mask {
        0 => (x + y) % 2 == 0,
        1 => y % 2 == 0,
        2 => x % 3 == 0,
        3 => (x + y) % 3 == 0,
        4 => (x / 3 + y / 2) % 2 == 0,
        5 => x * y % 2 + x * y % 3 == 0,
        6 => (x * y % 2 + x * y % 3) % 2 == 0,
        _ => ((x + y) % 2 + x * y % 3) % 2 == 0,
    }
}

/// A finished code: a square of dark and light modules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrix {
    version: usize,
    level: EcLevel,
    mask: u8,
    size: usize,
    dark: Vec<bool>,
    function: Vec<bool>,
}

impl QrMatrix {
    fn blank(version: usize, level: EcLevel) -> Self {
        let size = version * 4 + 17;
        Self {
            version,
            level,
            mask: 0,
            size,
            dark: vec![false; size * size],
            function: vec![false; size * size],
        }
    }

    /// The version, 1 to 40.
    pub fn version(&self) -> usize {
        self.version
    }

    /// The error correction level.
    pub fn level(&self) -> EcLevel {
        self.level
    }

    /// The mask pattern, 0 to 7.
    pub fn mask(&self) -> u8 {
        self.mask
    }

    /// Modules along a side, without the quiet zone.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Whether the module at column `x`, row `y` is dark.
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        self.dark[y * self.size + x]
    }

    /// Whether the module is part of a fixed pattern rather than data.
    pub fn is_function(&self, x: usize, y: usize) -> bool {
        self.function[y * self.size + x]
    }

    fn set(&mut self, x: usize, y: usize, dark: bool) {
        self.dark[y * self.size + x] = dark;
        self.function[y * self.size + x] = true;
    }

    fn draw_function_patterns(&mut self) {
        let size = self.size;
        for i in 0..size {
            self.set(6, i, i % 2 == 0);
            self.set(i, 6, i % 2 == 0);
        }
        for (cx, cy) in [(3, 3), (size - 4, 3), (3, size - 4)] {
            for dy in -4i32..=4 {
                for dx in -4i32..=4 {
                    let (x, y) = (cx as i32 + dx, cy as i32 + dy);
                    if (0..size as i32).contains(&x) && (0..size as i32).contains(&y) {
                        let dist = dx.abs().max(dy.abs());
                        self.set(x as usize, y as usize, dist != 2 && dist != 4);
                    }
                }
            }
        }
        let align = alignment_positions(self.version);
        let last = align.len().saturating_sub(1);
        for (i, &ax) in align.iter().enumerate() {
            for (j, &ay) in align.iter().enumerate() {
                if (i == 0 && j == 0) || (i == 0 && j == last) || (i == last && j == 0) {
                    continue;
                }
                for dy in -2i32..=2 {
                    for dx in -2i32..=2 {
                        let dark = dx.abs().max(dy.abs()) != 1;
                        self.set((ax as i32 + dx) as usize, (ay as i32 + dy) as usize, dark);
                    }
                }
            }
        }
        self.draw_format(0);
        if self.version >= 7 {
            let bits = version_bits(self.version);
            for i in 0..18 {
                let dark = (bits >> i) & 1 == 1;
                let (a, b) = (size - 11 + i % 3, i / 3);
                self.set(a, b, dark);
                self.set(b, a, dark);
            }
        }
    }

    fn draw_format(&mut self, mask: u8) {
        let bits = format_bits(self.level, mask);
        let bit = |i: usize| (bits >> i) & 1 == 1;
        let size = self.size;
        for i in 0..=5 {
            self.set(8, i, bit(i));
        }
        self.set(8, 7, bit(6));
        self.set(8, 8, bit(7));
        self.set(7, 8, bit(8));
        for i in 9..15 {
            self.set(14 - i, 8, bit(i));
        }
        for i in 0..8 {
            self.set(size - 1 - i, 8, bit(i));
        }
        for i in 8..15 {
            self.set(8, size - 15 + i, bit(i));
        }
        self.set(8, size - 8, true);
    }

    /// The data module positions in reading order: two-column strips from
    /// the right, up then down, skipping the vertical timing column.
    fn data_positions(&self) -> Vec<(usize, usize)> {
        let size = self.size;
        let mut result = Vec::new();
        let mut right = size as i32 - 1;
        while right >= 1 {
            if right == 6 {
                right = 5;
            }
            for vert in 0..size {
                for j in 0..2 {
                    let x = (right - j) as usize;
                    let upward = (right + 1) & 2 == 0;
                    let y = if upward { size - 1 - vert } else { vert };
                    if !self.is_function(x, y) {
                        result.push((x, y));
                    }
                }
            }
            right -= 2;
        }
        result
    }

    fn draw_codewords(&mut self, codewords: &[u8]) {
        for (i, (x, y)) in self.data_positions().into_iter().enumerate() {
            let dark = codewords
                .get(i / 8)
                .is_some_and(|byte| (byte >> (7 - i % 8)) & 1 == 1);
            self.dark[y * self.size + x] = dark;
        }
    }

    fn apply_mask(&mut self, mask: u8) {
        for y in 0..self.size {
            for x in 0..self.size {
                if !self.is_function(x, y) && masked(mask, x, y) {
                    self.dark[y * self.size + x] ^= true;
                }
            }
        }
    }

    /// How hard the code is to read, by the standard's four rules: lower is better.
    pub fn penalty(&self) -> u32 {
        let n = self.size;
        let mut score = 0u32;
        for horizontal in [true, false] {
            for a in 0..n {
                let at = |b: usize| {
                    if horizontal {
                        self.is_dark(b, a)
                    } else {
                        self.is_dark(a, b)
                    }
                };
                let mut run = 1;
                for b in 1..n {
                    if at(b) == at(b - 1) {
                        run += 1;
                    } else {
                        if run >= 5 {
                            score += 3 + (run - 5);
                        }
                        run = 1;
                    }
                }
                if run >= 5 {
                    score += 3 + (run - 5);
                }
                const FINDER: [bool; 11] = [
                    true, false, true, true, true, false, true, false, false, false, false,
                ];
                for b in 0..n.saturating_sub(10) {
                    let forward = (0..11).all(|k| at(b + k) == FINDER[k]);
                    let backward = (0..11).all(|k| at(b + k) == FINDER[10 - k]);
                    score += 40 * (u32::from(forward) + u32::from(backward));
                }
            }
        }
        for y in 0..n - 1 {
            for x in 0..n - 1 {
                let c = self.is_dark(x, y);
                if c == self.is_dark(x + 1, y)
                    && c == self.is_dark(x, y + 1)
                    && c == self.is_dark(x + 1, y + 1)
                {
                    score += 3;
                }
            }
        }
        let dark = self.dark.iter().filter(|&&d| d).count();
        let total = n * n;
        let percent = dark * 100 / total;
        score += (percent.abs_diff(50) / 5) as u32 * 10;
        score
    }

    /// Runs of dark modules in row `y`, as (first column, length).
    pub fn dark_runs(&self, y: usize) -> Vec<(usize, usize)> {
        let mut runs = Vec::new();
        let mut x = 0;
        while x < self.size {
            if self.is_dark(x, y) {
                let start = x;
                while x < self.size && self.is_dark(x, y) {
                    x += 1;
                }
                runs.push((start, x - start));
            } else {
                x += 1;
            }
        }
        runs
    }

    /// Read the codewords back out, undoing the mask: the inverse of
    /// placement, used to check a code.
    pub fn read_codewords(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut byte = 0u8;
        let positions = self.data_positions();
        let whole = positions.len() / 8 * 8;
        for (i, &(x, y)) in positions.iter().take(whole).enumerate() {
            let bit = self.is_dark(x, y) ^ masked(self.mask, x, y);
            byte = (byte << 1) | u8::from(bit);
            if i % 8 == 7 {
                bytes.push(byte);
                byte = 0;
            }
        }
        bytes
    }
}

/// Encode `text` as a QR code at `level`.
pub fn encode(text: &str, level: EcLevel) -> Result<QrMatrix, QrError> {
    let (version, data) = data_for(text, level)?;
    let codewords = interleave(version, level, &data);
    let mut base = QrMatrix::blank(version, level);
    base.draw_function_patterns();
    base.draw_codewords(&codewords);
    let mut best: Option<(u32, QrMatrix)> = None;
    for mask in 0..8 {
        let mut candidate = base.clone();
        candidate.mask = mask;
        candidate.apply_mask(mask);
        candidate.draw_format(mask);
        let score = candidate.penalty();
        if best.as_ref().is_none_or(|(s, _)| score < *s) {
            best = Some((score, candidate));
        }
    }
    Ok(best.expect("eight masks tried").1)
}

/// The codewords a matrix should hold for `text`: data then error
/// correction, interleaved. Exposed for checks.
pub fn expected_codewords(text: &str, level: EcLevel) -> Result<Vec<u8>, QrError> {
    let (version, data) = data_for(text, level)?;
    Ok(interleave(version, level, &data))
}

/// The data codewords for `text`, before error correction. Exposed for checks.
pub fn data_codewords_for(text: &str, level: EcLevel) -> Result<Vec<u8>, QrError> {
    data_for(text, level).map(|(_, data)| data)
}

const QUIET_ZONE: usize = 4;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A drawn QR code.
#[derive(IntoElement)]
pub struct QrCode {
    id: ElementId,
    text: SharedString,
    level: EcLevel,
    side: Pixels,
    label: SharedString,
    on_click: Option<ClickHandler>,
}

impl QrCode {
    /// A code holding `text`, such as a link.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            level: EcLevel::Medium,
            side: px(160.),
            label: "QR code".into(),
            on_click: None,
        }
    }

    /// The error correction level. Defaults to [`EcLevel::Medium`].
    pub fn level(mut self, level: EcLevel) -> Self {
        self.level = level;
        self
    }

    /// The side of the code, quiet zone included. Defaults to 160 px.
    pub fn side(mut self, side: impl Into<Pixels>) -> Self {
        self.side = side.into();
        self
    }

    /// What the code is for, read before its text, such as "Pairing code".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Make the code pressable, to copy its text or show it larger.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for QrCode {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let matrix = encode(&self.text, self.level).ok();
        let spoken = match &matrix {
            Some(_) => format!("{}: {}", self.label, self.text),
            None => format!("{}: too long to show", self.label),
        };
        // A code is always dark on light: many readers cannot read it inverted.
        let ink: Hsla = isonomic_ui::black();
        let paper = white();
        let side = self.side;
        let drawing = canvas(
            |_, _, _| (),
            move |bounds: Bounds<Pixels>, _, window, _| {
                let Some(matrix) = &matrix else { return };
                let modules = matrix.size() + QUIET_ZONE * 2;
                let unit = f32::from(bounds.size.width.min(bounds.size.height)) / modules as f32;
                for y in 0..matrix.size() {
                    for (x, len) in matrix.dark_runs(y) {
                        let origin = point(
                            bounds.origin.x + px((x + QUIET_ZONE) as f32 * unit),
                            bounds.origin.y + px((y + QUIET_ZONE) as f32 * unit),
                        );
                        // A hair of overlap so neighbouring rows do not leave seams.
                        let extent = size(px(len as f32 * unit + 0.25), px(unit + 0.25));
                        window.paint_quad(fill(Bounds::new(origin, extent), ink));
                    }
                }
            },
        )
        .size_full();
        let pressable = self.on_click.is_some();
        div()
            .id(self.id)
            .test_support()
            .role(if pressable { Role::Button } else { Role::Image })
            .aria_label(spoken)
            .size(side)
            .flex_none()
            .rounded(px(6.))
            .overflow_hidden()
            .bg(paper)
            .child(drawing)
            .when_some(self.on_click, |this, handler| {
                this.pressable(true)
                    .press_tint_on(paper, cx)
                    .on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacities_match_the_standard() {
        assert_eq!(data_codewords(1, EcLevel::Low), 19);
        assert_eq!(data_codewords(1, EcLevel::Medium), 16);
        assert_eq!(data_codewords(1, EcLevel::Quartile), 13);
        assert_eq!(data_codewords(1, EcLevel::High), 9);
        assert_eq!(data_codewords(10, EcLevel::Medium), 216);
        assert_eq!(data_codewords(40, EcLevel::Low), 2956);
        assert_eq!(data_codewords(40, EcLevel::Medium), 2334);
        assert_eq!(data_codewords(40, EcLevel::Quartile), 1666);
        assert_eq!(data_codewords(40, EcLevel::High), 1276);
        // Every version's blocks split its codewords evenly enough.
        for v in 1..=40 {
            for level in [
                EcLevel::Low,
                EcLevel::Medium,
                EcLevel::Quartile,
                EcLevel::High,
            ] {
                let raw = raw_data_modules(v) / 8;
                let blocks = usize::from(BLOCKS[level.index()][v]);
                assert!(raw / blocks > usize::from(ECC_PER_BLOCK[level.index()][v]));
            }
        }
    }

    #[test]
    fn hello_world_matches_the_worked_example() {
        assert_eq!(
            data_codewords_for("HELLO WORLD", EcLevel::Medium).unwrap(),
            vec![
                32, 91, 11, 120, 209, 114, 220, 77, 67, 64, 236, 17, 236, 17, 236, 17
            ]
        );
        let data = data_codewords_for("HELLO WORLD", EcLevel::Medium).unwrap();
        assert_eq!(
            rs_remainder(&data, 10),
            vec![196, 35, 39, 119, 235, 215, 231, 226, 93, 23]
        );
    }

    #[test]
    fn format_and_version_bits_match_the_tables() {
        assert_eq!(format_bits(EcLevel::Low, 0), 0b111011111000100);
        assert_eq!(format_bits(EcLevel::Low, 4), 0b110011000101111);
        assert_eq!(format_bits(EcLevel::High, 7), 0b000100000111011);
        assert_eq!(version_bits(7), 0b000111110010010100);
    }

    #[test]
    fn alignment_patterns_sit_where_the_table_puts_them() {
        assert!(alignment_positions(1).is_empty());
        assert_eq!(alignment_positions(2), vec![6, 18]);
        assert_eq!(alignment_positions(7), vec![6, 22, 38]);
        assert_eq!(alignment_positions(32), vec![6, 34, 60, 86, 112, 138]);
        assert_eq!(alignment_positions(40), vec![6, 30, 58, 86, 114, 142, 170]);
    }

    #[test]
    fn modes_and_versions_are_the_smallest_that_fit() {
        assert_eq!(Mode::of("0123"), Mode::Numeric);
        assert_eq!(Mode::of("HELLO WORLD"), Mode::Alphanumeric);
        assert_eq!(Mode::of("https://isonomic.com"), Mode::Byte);
        assert_eq!(encode("HELLO WORLD", EcLevel::Medium).unwrap().version(), 1);
        // 17 bytes fill a version 1 low code; 18 need version 2.
        assert_eq!(encode(&"a".repeat(17), EcLevel::Low).unwrap().version(), 1);
        assert_eq!(encode(&"a".repeat(18), EcLevel::Low).unwrap().version(), 2);
        assert_eq!(
            encode(&"a".repeat(2953), EcLevel::Low).unwrap().version(),
            40
        );
        assert_eq!(
            encode(&"a".repeat(2954), EcLevel::Low),
            Err(QrError::TooLong)
        );
    }

    #[test]
    fn the_codewords_read_back_from_every_version() {
        for (text, level) in [
            ("HELLO WORLD", EcLevel::Quartile),
            ("https://isonomic.com/pair?code=4F7Q-9KD2", EcLevel::Medium),
            (
                "314159265358979323846264338327950288419716939937510",
                EcLevel::High,
            ),
            (&"x".repeat(300) as &str, EcLevel::Low),
            (&"y".repeat(1200) as &str, EcLevel::Medium),
        ] {
            let code = encode(text, level).unwrap();
            assert_eq!(
                code.read_codewords(),
                expected_codewords(text, level).unwrap(),
                "{text:.20} at {level:?}"
            );
            assert_eq!(code.size(), code.version() * 4 + 17);
        }
    }

    #[test]
    fn the_format_information_carries_the_level_and_mask() {
        let code = encode("https://isonomic.com", EcLevel::Quartile).unwrap();
        let mut bits = 0u32;
        for i in 0..=5 {
            bits |= u32::from(code.is_dark(8, i)) << i;
        }
        bits |= u32::from(code.is_dark(8, 7)) << 6;
        bits |= u32::from(code.is_dark(8, 8)) << 7;
        bits |= u32::from(code.is_dark(7, 8)) << 8;
        for i in 9..15 {
            bits |= u32::from(code.is_dark(14 - i, 8)) << i;
        }
        assert_eq!(bits, format_bits(EcLevel::Quartile, code.mask()));
        // The dark module and the three finder corners.
        let n = code.size();
        assert!(code.is_dark(8, n - 8));
        for (x, y) in [(0, 0), (n - 1, 0), (0, n - 1), (3, 3)] {
            assert!(code.is_dark(x, y));
        }
        assert!(!code.is_dark(7, 7), "the finder's separator is light");
    }

    #[test]
    fn the_chosen_mask_has_the_lowest_penalty() {
        let text = "Isonomic pairing 0042";
        let code = encode(text, EcLevel::Medium).unwrap();
        let chosen = code.penalty();
        let (version, data) = data_for(text, EcLevel::Medium).unwrap();
        let codewords = interleave(version, EcLevel::Medium, &data);
        for mask in 0..8 {
            let mut other = QrMatrix::blank(version, EcLevel::Medium);
            other.draw_function_patterns();
            other.draw_codewords(&codewords);
            other.mask = mask;
            other.apply_mask(mask);
            other.draw_format(mask);
            assert!(chosen <= other.penalty());
        }
    }

    #[test]
    fn dark_runs_cover_each_row() {
        let code = encode("RUNS", EcLevel::Low).unwrap();
        for y in 0..code.size() {
            let covered: usize = code.dark_runs(y).iter().map(|(_, len)| len).sum();
            let dark = (0..code.size()).filter(|&x| code.is_dark(x, y)).count();
            assert_eq!(covered, dark);
        }
    }
}
