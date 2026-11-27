// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The generated parts of the language reference, e.g. the tables of the keywords.

use mucad_lang_base::variant_infos;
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
}
