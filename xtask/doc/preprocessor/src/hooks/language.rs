// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The named hooks of the tables of the language reference, e.g. of the keywords.

use mdbook_preprocessor::errors::{Error, Result};
use mucad_docgen::language::{
    binary_operators_table, builtin, keywords_table, unary_operators_table, units_table,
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

/// The Markdown of a marker of the builtin library: the list of its modules for `__mu`, the page
/// of a module, e.g. for `__mu::geo2d`, an error for an unknown module, `None` for other names.
pub fn builtin_markdown(name: &str) -> Option<Result<String>> {
    match name {
        "__mu" => Some(Ok(builtin::modules().to_string())),
        name if name.starts_with("__mu::") => Some(
            builtin::module(name)
                .map(|md| md.to_string())
                .ok_or_else(|| Error::msg(format!("Unknown builtin module `{name}`"))),
        ),
        _ => None,
    }
}
