// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The named hooks of the tables of the language reference, e.g. of the keywords.

use mucad_docgen::language::{
    binary_operators_table, keywords_table, unary_operators_table, units_table,
};

use super::NamedHook;

/// The hooks of the tables of the language reference: `keywords`, `reserved_keywords`,
/// `binary_operators`, `unary_operators` and `units`.
pub fn language_hooks() -> [NamedHook; 5] {
    [
        NamedHook {
            name: "keywords",
            markdown: || keywords_table(false).to_string(),
        },
        NamedHook {
            name: "reserved_keywords",
            markdown: || keywords_table(true).to_string(),
        },
        NamedHook {
            name: "binary_operators",
            markdown: || binary_operators_table().to_string(),
        },
        NamedHook {
            name: "unary_operators",
            markdown: || unary_operators_table().to_string(),
        },
        NamedHook {
            name: "units",
            markdown: || units_table().to_string(),
        },
    ]
}
