// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The color theme of the µcad viewers and editors, e.g. from TOML, and its CSS.

use mucad_core::Color;
use serde::{Deserialize, Serialize};

/// The color theme of the µcad viewers and editors.
///
/// [`Theme::dark`], the default, and [`Theme::light`] are the only definitions of the theme
/// colors in the workspace. It is read from TOML, missing entries are the ones of the default,
/// colors are written in hex like `#RRGGBB`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Theme {
    /// The name of the theme.
    pub name: String,
    /// The background.
    pub primary: Color,
    /// A bright color, e.g. for text and models.
    pub bright: Color,
    /// The brightest color, e.g. for highlighted text and lights.
    pub brighter: Color,
    /// A dark color, e.g. for the grid and panels.
    pub darker: Color,
    /// The complementary color, e.g. for errors, operators and intersections.
    pub complementary: Color,
    /// The signal color, e.g. for selections and buttons.
    pub signal: Color,
    /// The color of guides, e.g. inference lines.
    pub guide: Color,
    /// The color of errors, e.g. in a list of diagnostics.
    pub error: Color,
    /// The color of warnings, e.g. in a list of diagnostics.
    pub warning: Color,
    /// The color of advices, e.g. in a list of diagnostics.
    pub advice: Color,
    /// The background of the scenes of the viewers.
    pub background: Color,
    /// The color of models without a color.
    pub model: Color,
    /// The color of the edges of 3D models.
    pub edge: Color,
    /// The color of the grid and of the outlines of 2D models.
    pub grid: Color,
    /// The color of the X and Y axes of the grid.
    pub axis: Color,
}

/// The dark theme.
impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}

/// A color of a theme, which is valid hex.
fn hex(hex: &str) -> Color {
    Color::from_hex_str(hex).expect("A valid hex color")
}

impl Theme {
    /// The dark theme, the default: bright text and models on a dark blue background.
    ///
    /// The colors of the scenes are the ones of the text, e.g. `model` is `brighter`.
    pub fn dark() -> Self {
        Self {
            name: "dark".into(),
            primary: hex("#020D1A"),
            bright: hex("#82A8C4"),
            brighter: hex("#E6F4FF"),
            darker: hex("#33556D"),
            complementary: hex("#C5221F"),
            signal: hex("#FF9F0A"),
            guide: hex("#00B4D8"),
            error: hex("#E5534B"),
            warning: hex("#D29922"),
            advice: hex("#4FA8D1"),
            background: hex("#020D1A"),
            model: hex("#E6F4FF"),
            edge: hex("#020D1A"),
            grid: hex("#33556D"),
            axis: hex("#E6F4FF"),
        }
    }

    /// The light theme: dark text on a light background, with darker variants of the accents of
    /// the dark theme, which can be read on it, e.g. `signal`, and gray models with dark edges.
    ///
    /// The names stay the ones of the dark theme, e.g. `brighter` is the text with the most
    /// contrast, here the darkest one, and `darker` the one with the least contrast.
    pub fn light() -> Self {
        Self {
            name: "light".into(),
            primary: hex("#F5F8FB"),
            bright: hex("#3D5A70"),
            brighter: hex("#0B1E2E"),
            darker: hex("#8FA5B8"),
            complementary: hex("#B71C1A"),
            signal: hex("#AD5900"),
            guide: hex("#00779E"),
            error: hex("#C42B23"),
            warning: hex("#8A6100"),
            advice: hex("#2A6F9A"),
            background: hex("#F5F8FB"),
            model: hex("#A9BCCB"),
            edge: hex("#0B1E2E"),
            grid: hex("#8FA5B8"),
            axis: hex("#3D5A70"),
        }
    }
}

impl Theme {
    /// The built-in themes: [`Theme::dark`], the default, and [`Theme::light`].
    pub fn themes() -> [Self; 2] {
        [Self::dark(), Self::light()]
    }

    /// The built-in theme `name`, e.g. `light`, see [`Theme::themes`].
    pub fn by_name(name: &str) -> Option<Self> {
        Self::themes().into_iter().find(|theme| theme.name == name)
    }

    /// Whether the background is dark, e.g. for the native controls of a page.
    pub fn is_dark(&self) -> bool {
        let Color { r, g, b, .. } = self.primary;
        0.2126 * r + 0.7152 * g + 0.0722 * b < 0.5
    }

    /// The theme in TOML, missing entries are the defaults.
    pub fn from_toml(toml: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(toml)
    }

    /// The theme as TOML.
    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string(self)
    }

    /// The colors of the TOML of the theme as CSS custom properties of `selector`, e.g.
    /// `--primary: #020D1A;`, in alphabetical order, after its `color-scheme`, `dark` or `light`,
    /// for the native controls.
    pub fn to_css(&self, selector: &str) -> Result<String, toml::ser::Error> {
        let table = toml::Table::try_from(self)?;
        let scheme = if self.is_dark() { "dark" } else { "light" };
        let mut css = format!("{selector} {{\n  color-scheme: {scheme};\n");
        for (name, value) in &table {
            if name == "name" {
                continue;
            }
            if let Some(color) = value.as_str() {
                css.push_str(&format!("  --{}: {color};\n", name.replace('_', "-")));
            }
        }
        css.push_str("}\n");
        Ok(css)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The colors are written in hex and read in hex or by name, with alpha.
    #[test]
    fn toml() {
        let theme = Theme::default();
        let toml = theme.to_toml().expect("TOML");
        assert!(toml.contains("signal = \"#FF9F0A\""), "{toml}");
        assert_eq!(Theme::from_toml(&toml).expect("A theme"), theme);

        let theme = Theme::from_toml("signal = \"red\"\nerror = \"#FF000080\"").expect("A theme");
        assert_eq!(theme.signal, Color::RED);
        assert_eq!(theme.error, Color::rgba(1.0, 0.0, 0.0, 128.0 / 255.0));
        assert_eq!(theme.primary, Theme::default().primary);
        assert!(Theme::from_toml("signal = \"reddish\"").is_err());
    }

    /// The default is the dark theme, the light one differs in all colors.
    #[test]
    fn dark_and_light() {
        assert_eq!(Theme::default(), Theme::dark());
        let (dark, light) = (Theme::dark(), Theme::light());
        assert_eq!(
            Theme::from_toml(&light.to_toml().expect("TOML")).expect("A theme"),
            light
        );
        let dark = toml::Table::try_from(dark).expect("A table");
        let light = toml::Table::try_from(light).expect("A table");
        for (name, color) in &dark {
            assert_ne!(Some(color), light.get(name), "{name}");
        }
    }

    /// The built-in themes are found by their names, and know whether they are dark.
    #[test]
    fn themes() {
        assert_eq!(Theme::by_name("light"), Some(Theme::light()));
        assert_eq!(Theme::by_name("dark"), Some(Theme::dark()));
        assert_eq!(Theme::by_name("sepia"), None);
        assert!(Theme::dark().is_dark());
        assert!(!Theme::light().is_dark());
        let css = Theme::light().to_css("[data-theme]").expect("CSS");
        assert!(
            css.starts_with("[data-theme] {\n  color-scheme: light;\n"),
            "{css}"
        );
    }

    #[test]
    fn css() {
        let css = Theme::default().to_css(":root").expect("CSS");
        assert!(css.starts_with(":root {\n  color-scheme: dark;\n"), "{css}");
        assert!(css.contains("  --primary: #020D1A;\n"), "{css}");
        assert!(css.contains("  --brighter: #E6F4FF;\n"), "{css}");
        assert!(!css.contains("name"), "{css}");
        assert!(css.ends_with("}\n"));
    }
}
