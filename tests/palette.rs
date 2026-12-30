//! The colour palettes: all one family, differing only in colour.

use std::path::Path;

use velin::markdown::convert_with;
use velin::palette::{COLORS, Palette, names};

fn all() -> Vec<Palette> {
    names().iter().map(|name| Palette::named(name).unwrap()).collect()
}

#[test]
fn there_are_four_palettes_and_red_is_the_default() {
    assert_eq!(names(), ["red", "blue", "green", "violet"]);
    assert_eq!(Palette::default().name(), "red");
}

#[test]
fn names_are_matched_without_regard_to_case_and_unknown_ones_list_the_choices() {
    assert_eq!(Palette::named("Blue").unwrap().name(), "blue");
    assert_eq!(Palette::named(" VIOLET ").unwrap().name(), "violet");
    let error = Palette::named("teal").unwrap_err();
    assert!(error.contains("red, blue, green, violet"), "{error}");
}

#[test]
fn every_palette_defines_exactly_the_same_colours_as_valid_hex() {
    for palette in all() {
        for key in COLORS {
            let hex = palette.color(key).unwrap_or_else(|| panic!("{}: no {key}", palette.name()));
            let ok = hex.len() == 7
                && hex.starts_with('#')
                && hex[1..].chars().all(|c| c.is_ascii_hexdigit());
            assert!(ok, "{}: {key} = {hex}", palette.name());
        }
        assert_eq!(palette.color("nonsense"), None);
    }
}

#[test]
fn the_code_theme_is_filled_in_for_every_palette() {
    for palette in all() {
        let theme = String::from_utf8(palette.code_theme()).unwrap();
        assert!(!theme.contains("{{"), "{}: unfilled placeholder", palette.name());
        assert!(theme.contains(palette.color("accent").unwrap()), "{}", palette.name());
    }
}

/// Only the palette line may differ: the layout, type and spacing are the same.
#[test]
fn the_document_is_identical_in_every_palette_apart_from_its_colours() {
    let markdown =
        "---\ntitle: T\n---\n\n# H\n\nText with ==mark== and `code`.\n\n> [!tip] Hi\n> Body\n";
    let mut rest = Vec::new();
    let mut preludes = Vec::new();
    for palette in all() {
        let document = convert_with(markdown, Path::new("demo"), "t", &palette);
        velin::engine::render(document.source.clone(), document.files.clone())
            .unwrap_or_else(|e| panic!("{}: {e}", palette.name()));
        let (first, tail) = document.source.split_once('\n').unwrap();
        assert!(first.starts_with("#let palette = ("), "{first}");
        preludes.push(first.to_string());
        rest.push(tail.to_string());
    }
    assert!(rest.windows(2).all(|pair| pair[0] == pair[1]), "the Typst differs beyond the palette");
    preludes.sort();
    preludes.dedup();
    assert_eq!(preludes.len(), 4, "the palettes should differ");
}

// --- lightness (OKLab L), to keep the palettes one family -------------------

fn lightness(hex: &str) -> f64 {
    let channel = |at: usize| {
        let v = f64::from(u8::from_str_radix(&hex[at..at + 2], 16).unwrap()) / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    let (r, g, b) = (channel(1), channel(3), channel(5));
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s
}

#[test]
fn the_palettes_share_their_lightness() {
    let all = all();
    for (key, target) in [("accent", 0.396), ("wash", 0.925)] {
        for palette in &all {
            let l = lightness(palette.color(key).unwrap());
            assert!((l - target).abs() < 0.01, "{} {key}: L = {l:.3}", palette.name());
        }
    }
    for key in ["tip", "success", "warning", "danger", "example"] {
        for palette in &all {
            let l = lightness(palette.color(key).unwrap());
            assert!((l - 0.47).abs() < 0.01, "{} {key}: L = {l:.3}", palette.name());
        }
    }
}
