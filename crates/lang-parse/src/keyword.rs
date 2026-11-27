// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Keywords in the µcad languages. Keywords cannot be used as identifiers.

use strum::{EnumMessage, EnumProperty, IntoEnumIterator};

/// A keyword, e.g. `fn`, which cannot be used as an identifier.
///
/// The doc comment of a variant describes the keyword, e.g. in the language reference, see
/// [`Keyword::infos`]. Reserved keywords have the property `reserved`.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    strum::Display,
    strum::EnumIter,
    strum::EnumMessage,
    strum::EnumProperty,
    strum::EnumString,
    strum::IntoStaticStr,
)]
pub enum Keyword {
    /// Renames an imported symbol, e.g. `use std::geo2d::Circle as Disc;`.
    #[strum(serialize = "as")]
    As,
    /// Defines a constant of a module, e.g. `const WIDTH = 10mm;`.
    #[strum(serialize = "const")]
    Const,
    /// The alternative of an `if` expression.
    #[strum(serialize = "else")]
    Else,
    /// Defines a function, e.g. `fn area(r: Length) -> Area { … }`.
    #[strum(serialize = "fn")]
    Fn,
    /// A conditional expression, e.g. `if x > 0 { … } else { … }`.
    #[strum(serialize = "if")]
    If,
    /// Defines an initializer of a workbench, e.g. `init(d: Length) { … }`.
    #[strum(serialize = "init")]
    Init,
    /// Defines a module, inline or of a file, e.g. `mod parts;`.
    #[strum(serialize = "mod")]
    Mod,
    /// Defines an operation, a workbench, which changes models, e.g. `op twist() { … }`.
    #[strum(serialize = "op")]
    Op,
    /// Defines a part, a workbench of a 3D model, e.g. `part Brick() { … }`.
    #[strum(serialize = "part")]
    Part,
    /// Defines a property of a workbench, e.g. `prop area = width * height;`.
    #[strum(serialize = "prop")]
    Prop,
    /// Makes a symbol visible outside of its module, e.g. `pub fn area() { … }`.
    #[strum(serialize = "pub")]
    Pub,
    /// Returns the result of a function, e.g. `return x * 2;`.
    #[strum(serialize = "return")]
    Return,
    /// Defines a sketch, a workbench of a 2D model, e.g. `sketch Frame() { … }`.
    #[strum(serialize = "sketch")]
    Sketch,
    /// The parent module in a path, e.g. `super::WIDTH`.
    #[strum(serialize = "super")]
    Super,
    /// Imports symbols, e.g. `use std::geo2d::*;`.
    #[strum(serialize = "use")]
    Use,
    /// Reserved for a future assembly of parts.
    #[strum(serialize = "assembly", props(reserved = true))]
    Assembly,
    /// Reserved for a future asset, e.g. of a file.
    #[strum(serialize = "asset", props(reserved = true))]
    Asset,
    /// Reserved for future attributes.
    #[strum(serialize = "attr", props(reserved = true))]
    Attribute,
    /// Reserved for a future enumeration type.
    #[strum(serialize = "enum", props(reserved = true))]
    Enum,
    /// Reserved for a future loop.
    #[strum(serialize = "for", props(reserved = true))]
    For,
    /// Reserved for future layers of models.
    #[strum(serialize = "layer", props(reserved = true))]
    Layer,
    /// Reserved for future libraries.
    #[strum(serialize = "lib", props(reserved = true))]
    Lib,
    /// Reserved for a future match expression.
    #[strum(serialize = "match", props(reserved = true))]
    Match,
    /// Reserved for future materials of models.
    #[strum(serialize = "material", props(reserved = true))]
    Material,
    /// Reserved for future plugins.
    #[strum(serialize = "__plugin", props(reserved = true))]
    Plugin,
    /// Reserved for a future reference to the current workbench.
    #[strum(serialize = "self", props(reserved = true))]
    Self_,
    /// Reserved for a future structure type.
    #[strum(serialize = "struct", props(reserved = true))]
    Struct,
    /// Reserved for future type aliases.
    #[strum(serialize = "type", props(reserved = true))]
    Type,
    /// Reserved for future units.
    #[strum(serialize = "unit", props(reserved = true))]
    Unit,
}

/// A keyword with its description, e.g. for the language reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeywordInfo {
    /// The text of the keyword, e.g. `fn`.
    pub name: &'static str,
    /// The description of the keyword, the doc comment of its variant.
    pub doc: &'static str,
    /// Whether the keyword is reserved for the future, see [`Keyword::is_reserved`].
    pub reserved: bool,
}

impl Keyword {
    /// The text of the keyword, e.g. `fn`.
    pub fn as_str(self) -> &'static str {
        self.into()
    }

    /// Returns if the keyword is reserved for the future, e.g. `enum`:
    /// it has no meaning yet, but cannot be used as an identifier.
    pub fn is_reserved(self) -> bool {
        self.get_bool("reserved").unwrap_or(false)
    }

    /// The keyword with its description.
    pub fn info(self) -> KeywordInfo {
        KeywordInfo {
            name: self.as_str(),
            doc: self.get_documentation().unwrap_or_default(),
            reserved: self.is_reserved(),
        }
    }

    /// All keywords with their descriptions, in the order of the variants.
    pub fn infos() -> impl Iterator<Item = KeywordInfo> {
        Self::iter().map(Self::info)
    }
}

#[cfg(test)]
mod tests {
    use super::Keyword;
    use strum::IntoEnumIterator;

    /// The text of every keyword is parsed into the keyword again.
    #[test]
    fn keyword_texts() {
        for keyword in Keyword::iter() {
            assert_eq!(keyword.as_str().parse(), Ok(keyword));
            assert_eq!(keyword.to_string(), keyword.as_str());
        }
        assert_eq!("fn".parse(), Ok(Keyword::Fn));
        assert!("function".parse::<Keyword>().is_err());
        assert_eq!(Keyword::iter().next(), Some(Keyword::As));
    }

    /// Every keyword has a description, reserved keywords are marked.
    #[test]
    fn keyword_infos() {
        assert!(Keyword::infos().all(|info| !info.doc.is_empty()));
        let info = Keyword::Fn.info();
        assert_eq!(info.name, "fn");
        assert!(info.doc.starts_with("Defines a function"), "{}", info.doc);
        assert!(!info.reserved);
        assert!(Keyword::Enum.info().reserved);
        assert_eq!(Keyword::infos().filter(|info| info.reserved).count(), 14);
    }
}
