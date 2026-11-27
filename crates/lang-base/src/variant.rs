// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The variants of enums with strum derives, with their texts and doc comments, e.g. for the
//! documentation of keywords or operators.

use strum::{EnumMessage, IntoEnumIterator};

/// A variant of an enum with its text and its doc comment, e.g. of the keyword `fn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VariantInfo<E> {
    /// The variant, e.g. for its further properties.
    pub variant: E,
    /// The text of the variant, e.g. `fn`, see `strum::IntoStaticStr`.
    pub name: &'static str,
    /// The doc comment of the variant, empty without one.
    pub doc: &'static str,
}

/// The variants of the enum `E` with their texts and doc comments, in the order of the
/// variants, e.g. `variant_infos::<Keyword>()`.
///
/// The enum derives `strum::EnumIter`, `strum::EnumMessage` and `strum::IntoStaticStr`.
pub fn variant_infos<E>() -> impl Iterator<Item = VariantInfo<E>>
where
    E: IntoEnumIterator + EnumMessage + Into<&'static str> + Copy,
{
    E::iter().map(|variant| VariantInfo {
        variant,
        name: variant.into(),
        doc: variant.get_documentation().unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(
        Clone, Copy, Debug, PartialEq, strum::EnumIter, strum::EnumMessage, strum::IntoStaticStr,
    )]
    enum Fruit {
        /// A red fruit.
        #[strum(serialize = "apple")]
        Apple,
        #[strum(serialize = "pear")]
        Pear,
    }

    #[test]
    fn infos() {
        let infos: Vec<_> = variant_infos::<Fruit>().collect();
        assert_eq!(
            infos,
            [
                VariantInfo {
                    variant: Fruit::Apple,
                    name: "apple",
                    doc: "A red fruit."
                },
                VariantInfo {
                    variant: Fruit::Pear,
                    name: "pear",
                    doc: ""
                },
            ]
        );
    }
}
