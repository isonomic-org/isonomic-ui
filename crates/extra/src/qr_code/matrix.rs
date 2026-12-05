// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The module side of a QR code: function patterns, codeword placement,
//! masks and their penalty, and the finished matrix.

use super::codewords::*;

pub(super) fn masked(mask: u8, x: usize, y: usize) -> bool {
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
    pub(super) version: usize,
    pub(super) level: EcLevel,
    pub(super) mask: u8,
    pub(super) size: usize,
    pub(super) dark: Vec<bool>,
    pub(super) function: Vec<bool>,
}

impl QrMatrix {
    pub(super) fn blank(version: usize, level: EcLevel) -> Self {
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

    pub(super) fn set(&mut self, x: usize, y: usize, dark: bool) {
        self.dark[y * self.size + x] = dark;
        self.function[y * self.size + x] = true;
    }

    pub(super) fn draw_function_patterns(&mut self) {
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

    pub(super) fn draw_format(&mut self, mask: u8) {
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
    pub(super) fn data_positions(&self) -> Vec<(usize, usize)> {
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

    pub(super) fn draw_codewords(&mut self, codewords: &[u8]) {
        for (i, (x, y)) in self.data_positions().into_iter().enumerate() {
            let dark = codewords
                .get(i / 8)
                .is_some_and(|byte| (byte >> (7 - i % 8)) & 1 == 1);
            self.dark[y * self.size + x] = dark;
        }
    }

    pub(super) fn apply_mask(&mut self, mask: u8) {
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
