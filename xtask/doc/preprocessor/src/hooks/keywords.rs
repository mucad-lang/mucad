// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The named hooks of the tables of the keywords, e.g. for the language reference.

use mucad_docgen::language::keywords_table;

use super::NamedHook;

/// The hooks `keywords` and `reserved_keywords`, see [`keywords_table`].
pub fn keyword_hooks() -> [NamedHook; 2] {
    [
        NamedHook {
            name: "keywords",
            markdown: || keywords_table(false).to_string(),
        },
        NamedHook {
            name: "reserved_keywords",
            markdown: || keywords_table(true).to_string(),
        },
    ]
}
