// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The generated parts of the language reference, e.g. the tables of the keywords and the
//! operators.

use mucad_lang_base::{
    element::{BinaryOperator, UnaryOperator},
    variant_infos,
};
use mucad_lang_markdown::table_builder::{Column, TableBuilder, TableRow};
use mucad_lang_parse::Keyword;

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

impl KeywordInfo {
    /// All keywords with their descriptions, in the order of the variants of [`Keyword`].
    pub fn all() -> impl Iterator<Item = Self> {
        variant_infos::<Keyword>().map(|info| Self {
            name: info.name,
            doc: info.doc,
            reserved: info.variant.is_reserved(),
        })
    }
}

impl TableRow for KeywordInfo {
    fn columns() -> Vec<Column> {
        vec!["Keyword".into(), "Description".into()]
    }

    fn cells(&self) -> Vec<String> {
        vec![format!("`{}`", self.name), self.doc.into()]
    }
}

/// The table of the used or the `reserved` keywords.
pub fn keywords_table(reserved: bool) -> TableBuilder {
    KeywordInfo::all()
        .filter(|info| info.reserved == reserved)
        .collect()
}

/// An operator with its description, e.g. `+` of [`BinaryOperator::Add`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorInfo {
    /// The text of the operator, e.g. `+`.
    pub name: &'static str,
    /// The description of the operator, the doc comment of its variant.
    pub doc: &'static str,
}

impl TableRow for OperatorInfo {
    fn columns() -> Vec<Column> {
        vec!["Operator".into(), "Description".into()]
    }

    fn cells(&self) -> Vec<String> {
        vec![format!("`{}`", self.name), self.doc.into()]
    }
}

/// The table of the binary operators, e.g. `+`.
pub fn binary_operators_table() -> TableBuilder {
    variant_infos::<BinaryOperator>()
        .map(|info| OperatorInfo {
            name: info.name,
            doc: info.doc,
        })
        .collect()
}

/// The table of the unary operators, e.g. `!`.
pub fn unary_operators_table() -> TableBuilder {
    variant_infos::<UnaryOperator>()
        .map(|info| OperatorInfo {
            name: info.name,
            doc: info.doc,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyword_tables() {
        let used = keywords_table(false).to_string();
        assert!(used.starts_with("| Keyword  | Description"), "{used}");
        assert!(used.contains("| `fn`     | Defines a function"), "{used}");
        assert!(!used.contains("`enum`"), "{used}");
        let reserved = keywords_table(true).to_string();
        assert!(
            reserved.contains("`enum`") && !reserved.contains("`fn`"),
            "{reserved}"
        );
    }

    #[test]
    fn operator_tables() {
        let binary = binary_operators_table().to_string();
        assert!(binary.starts_with("| Operator | Description"), "{binary}");
        assert!(
            binary.contains("| `>=`     | Greater than or equal"),
            "{binary}"
        );
        assert!(binary.contains("| `~`      | Nearly equal"), "{binary}");
        assert!(binary.contains("| `\\|`     | The union"), "{binary}");
        let unary = unary_operators_table().to_string();
        assert!(unary.contains("| `!`      | The logical not"), "{unary}");
    }
}
