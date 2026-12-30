//! Colour palettes.
//!
//! A palette is the accent family of the theme: the colours that change while
//! everything else (type, spacing, charcoal and the neutrals) stays the same.
//! They are defined in `assets/theme/palettes.yaml`, which is the only place
//! the colours live; this module hands them to the Typst theme and to the
//! code-highlighting theme.

use serde_yaml_ng::Value;

const PALETTES: &str = include_str!("../assets/theme/palettes.yaml");
const CODE_THEME: &str = include_str!("../assets/theme/code.tmTheme");

/// The colours every palette must define.
pub const COLORS: [&str; 7] = ["accent", "wash", "tip", "success", "warning", "danger", "example"];

#[derive(Clone, Debug)]
pub struct Palette {
    name: String,
    colors: Vec<(String, String)>,
}

/// Every palette, in file order. The file is built in, so a mistake in it is a
/// bug that the tests catch, not something a user can cause.
fn load() -> Vec<Palette> {
    let file: Value = serde_yaml_ng::from_str(PALETTES).expect("palettes.yaml is valid YAML");
    let table = file.as_mapping().expect("palettes.yaml is a mapping");
    table
        .iter()
        .map(|(name, colors)| Palette {
            name: name.as_str().expect("palette names are text").to_string(),
            colors: colors
                .as_mapping()
                .expect("a palette is a mapping")
                .iter()
                .map(|(key, hex)| {
                    let key = key.as_str().expect("colour names are text");
                    let hex = hex.as_str().expect("colours are text");
                    (key.to_string(), hex.to_string())
                })
                .collect(),
        })
        .collect()
}

/// The names of all palettes; the first is the default.
pub fn names() -> Vec<String> {
    load().into_iter().map(|palette| palette.name).collect()
}

impl Default for Palette {
    fn default() -> Self {
        load().remove(0)
    }
}

impl Palette {
    /// The palette called `name` (case does not matter).
    pub fn named(name: &str) -> Result<Palette, String> {
        let all = load();
        let choices: Vec<&str> = all.iter().map(|p| p.name.as_str()).collect();
        let choices = choices.join(", ");
        all.iter()
            .find(|palette| palette.name.eq_ignore_ascii_case(name.trim()))
            .cloned()
            .ok_or_else(|| format!("unknown palette '{name}' (choose from: {choices})"))
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The colour called `key`, as `#rrggbb`.
    pub fn color(&self, key: &str) -> Option<&str> {
        self.colors.iter().find(|(k, _)| k == key).map(|(_, hex)| hex.as_str())
    }

    /// Typst code that defines `palette`, placed ahead of the theme.
    pub(crate) fn typst(&self) -> String {
        let entries: Vec<String> =
            self.colors.iter().map(|(key, hex)| format!("{key}: rgb(\"{hex}\")")).collect();
        format!("#let palette = ({})\n", entries.join(", "))
    }

    /// The code-highlighting theme in this palette's colours.
    pub fn code_theme(&self) -> Vec<u8> {
        let mut theme = CODE_THEME.to_string();
        for (key, hex) in &self.colors {
            theme = theme.replace(&format!("{{{{{key}}}}}"), hex);
        }
        theme.into_bytes()
    }
}
