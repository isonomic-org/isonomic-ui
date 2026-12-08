// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! The macOS app icon holds a PNG for every size macOS asks for, and the
//! bundle's `Info.plist` points at it with the app's identity.

const ICNS: &[u8] = include_bytes!("../resources/macos/AppIcon.icns");
const INFO_PLIST: &str = include_str!("../resources/macos/Info.plist");
const MAIN: &str = include_str!("../src/main.rs");
const LIB: &str = include_str!("../src/lib.rs");

fn be32(bytes: &[u8]) -> usize {
    u32::from_be_bytes(bytes[..4].try_into().unwrap()) as usize
}

/// The (type, width, height) of each image in the icon file.
fn images() -> Vec<(String, usize, usize)> {
    assert_eq!(&ICNS[..4], b"icns");
    assert_eq!(
        be32(&ICNS[4..]),
        ICNS.len(),
        "the header holds the file size"
    );
    let mut images = Vec::new();
    let mut at = 8;
    while at < ICNS.len() {
        let kind = String::from_utf8(ICNS[at..at + 4].to_vec()).unwrap();
        let len = be32(&ICNS[at + 4..]);
        let data = &ICNS[at + 8..at + len];
        assert_eq!(&data[..8], b"\x89PNG\r\n\x1a\n", "{kind} is a PNG");
        images.push((kind, be32(&data[16..]), be32(&data[20..])));
        at += len;
    }
    assert_eq!(at, ICNS.len());
    images
}

#[test]
fn icon_has_every_macos_size_at_1x_and_2x() {
    let mut expected = vec![
        ("icp4", 16),
        ("ic11", 32),
        ("icp5", 32),
        ("ic12", 64),
        ("ic07", 128),
        ("ic13", 256),
        ("ic08", 256),
        ("ic14", 512),
        ("ic09", 512),
        ("ic10", 1024),
    ];
    let mut found: Vec<_> = images()
        .into_iter()
        .map(|(kind, width, height)| {
            assert_eq!(width, height, "{kind} is square");
            (kind, width)
        })
        .collect();
    expected.sort();
    found.sort();
    let found: Vec<_> = found.iter().map(|(k, s)| (k.as_str(), *s)).collect();
    assert_eq!(found, expected);
}

#[test]
fn info_plist_names_the_icon_binary_and_identity() {
    let value = |key: &str| {
        let rest = INFO_PLIST
            .split(&format!("<key>{key}</key>"))
            .nth(1)
            .unwrap_or_else(|| panic!("Info.plist has {key}"));
        let start = rest.find("<string>").unwrap() + "<string>".len();
        let end = rest.find("</string>").unwrap();
        rest[start..end].to_owned()
    };
    assert_eq!(value("CFBundleIconFile"), "AppIcon");
    assert_eq!(value("CFBundleExecutable"), "isonomic-ui-playground");
    let identity = format!(
        "set_app_identity({:?}, {:?})",
        value("CFBundleIdentifier"),
        value("CFBundleName")
    );
    assert!(
        MAIN.contains(&identity),
        "the bundle and the app agree on {identity}"
    );
    let app_id = format!("APP_ID: &str = {:?};", value("CFBundleIdentifier"));
    assert!(
        LIB.contains(&app_id),
        "the data folder is named after the bundle: {app_id}"
    );
}
