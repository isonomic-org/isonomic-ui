// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks of the encoder against the standard's worked example and tables.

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

#[test]
fn the_drawn_matrix_is_built_again_only_when_its_input_changes() {
    let mut cache = Encoded::default();
    let link = SharedString::from("https://isonomic.com");
    let first = cache.get(&link, EcLevel::Medium).expect("fits");
    let again = cache.get(&link, EcLevel::Medium).expect("fits");
    assert!(
        Rc::ptr_eq(&first, &again),
        "same text and level, same matrix"
    );
    let higher = cache.get(&link, EcLevel::High).expect("fits");
    assert!(!Rc::ptr_eq(&first, &higher));
    assert_eq!(higher.level(), EcLevel::High);
    let too_long = SharedString::from("x".repeat(3000));
    assert!(cache.get(&too_long, EcLevel::Medium).is_none());
}
