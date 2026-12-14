//! Fonts compiled into the binary. System fonts are deliberately ignored so
//! the same Markdown gives the same PDF on every machine.
//!
//! To add or swap a font: put the file in `assets/fonts/`, list it in
//! `EXTRA_FONTS`, then name its family in `assets/theme/theme.typ`.

use typst::foundations::Bytes;
use typst::text::Font;

/// Fonts we ship ourselves.
const EXTRA_FONTS: &[&[u8]] = &[
    // Text
    include_bytes!("../../assets/fonts/EBGaramond-Regular.otf"),
    include_bytes!("../../assets/fonts/EBGaramond-Italic.otf"),
    include_bytes!("../../assets/fonts/EBGaramond-SemiBold.otf"),
    include_bytes!("../../assets/fonts/EBGaramond-SemiBoldItalic.otf"),
    include_bytes!("../../assets/fonts/EBGaramond-Bold.otf"),
    include_bytes!("../../assets/fonts/EBGaramond-BoldItalic.otf"),
    // Math
    include_bytes!("../../assets/fonts/Garamond-Math.otf"),
    // Code
    include_bytes!("../../assets/fonts/IBMPlexMono-Regular.ttf"),
    include_bytes!("../../assets/fonts/IBMPlexMono-Italic.ttf"),
    include_bytes!("../../assets/fonts/IBMPlexMono-Bold.ttf"),
    include_bytes!("../../assets/fonts/IBMPlexMono-BoldItalic.ttf"),
];

/// Our fonts, followed by those in `typst-assets` (New Computer Modern), which
/// only step in for the few symbols the Garamond fonts lack.
pub fn load() -> Vec<Font> {
    EXTRA_FONTS
        .iter()
        .copied()
        .chain(typst_assets::fonts())
        .flat_map(|data| Font::iter(Bytes::new(data)))
        .collect()
}
