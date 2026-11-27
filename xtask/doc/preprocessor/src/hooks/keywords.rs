// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The named hooks of the tables of the keywords, e.g. for the language reference.

use mucad_lang_markdown::table_builder::{Column, TableBuilder, TableRow};
use mucad_lang_parse::{Keyword, KeywordInfo};

use super::NamedHook;

/// The hooks `keywords` and `reserved_keywords`.
pub fn keyword_hooks() -> [NamedHook; 2] {
    [
        NamedHook {
            name: "keywords",
            markdown: || table(false),
        },
        NamedHook {
            name: "reserved_keywords",
            markdown: || table(true),
        },
    ]
}

/// A keyword as row of a table: the keyword and its description.
struct KeywordRow(KeywordInfo);

impl TableRow for KeywordRow {
    fn columns() -> Vec<Column> {
        vec!["Keyword".into(), "Description".into()]
    }

    fn cells(&self) -> Vec<String> {
        vec![format!("`{}`", self.0.name), self.0.doc.into()]
    }
}

/// The table of the used or the `reserved` keywords.
fn table(reserved: bool) -> String {
    Keyword::infos()
        .filter(|info| info.reserved == reserved)
        .map(KeywordRow)
        .collect::<TableBuilder>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyword_tables() {
        let used = table(false);
        assert!(used.starts_with("| Keyword  | Description"), "{used}");
        assert!(used.contains("| `fn`     | Defines a function"), "{used}");
        assert!(!used.contains("`enum`"), "{used}");
        let reserved = table(true);
        assert!(
            reserved.contains("`enum`") && !reserved.contains("`fn`"),
            "{reserved}"
        );
    }
}
