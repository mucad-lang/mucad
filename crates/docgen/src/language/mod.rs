// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The generated parts of the language reference, e.g. the tables of the keywords, the
//! operators and the units.

pub mod builtin;

use mucad_lang_base::{
    element::{BinaryOperator, UnaryOperator},
    variant_infos,
};
use mucad_lang_markdown::table_builder::{Column, TableBuilder, TableRow};
use mucad_lang_parse::Keyword;
use mucad_lang_types::Unit;
use strum::EnumMessage;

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

    /// The anchor of the row of the keyword in the tables of the keywords, e.g. `keyword-fn`.
    pub fn anchor(&self) -> String {
        format!("keyword-{}", self.name)
    }
}

impl TableRow for KeywordInfo {
    fn columns() -> Vec<Column> {
        vec!["Keyword".into(), "Description".into()]
    }

    /// The keyword with its anchor, which [`crate::links`] links to, as HTML, which is no code
    /// span, which would link to itself.
    fn cells(&self) -> Vec<String> {
        vec![
            format!("<code id=\"{}\">{}</code>", self.anchor(), self.name),
            self.doc.into(),
        ]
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

/// A unit with its description, e.g. `mm` of [`Unit::Millimeter`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitInfo {
    /// The text of the unit, e.g. `m²`.
    pub name: &'static str,
    /// The other texts of the unit, e.g. `m2`.
    pub aliases: Vec<&'static str>,
    /// The type of the quantities of the unit, e.g. `Area`.
    pub quantity: String,
    /// The description of the unit, the doc comment of its variant.
    pub doc: &'static str,
}

impl UnitInfo {
    /// All units with their descriptions, in the order of the variants of [`Unit`], without
    /// [`Unit::None`], which has no text.
    pub fn all() -> impl Iterator<Item = Self> {
        variant_infos::<Unit>()
            .filter(|info| !info.variant.is_none())
            .map(|info| Self {
                name: info.name,
                aliases: (info.variant.get_serializations().iter())
                    .copied()
                    .filter(|text| *text != info.name)
                    .collect(),
                quantity: info.variant.quantity_type().to_string(),
                doc: info.doc,
            })
    }
}

impl TableRow for UnitInfo {
    fn columns() -> Vec<Column> {
        vec![
            "Unit".into(),
            "Also written".into(),
            "Quantity".into(),
            "Description".into(),
        ]
    }

    fn cells(&self) -> Vec<String> {
        let code = |text: &str| format!("`{text}`");
        vec![
            code(self.name),
            self.aliases
                .iter()
                .map(|alias| code(alias))
                .collect::<Vec<_>>()
                .join(", "),
            self.quantity.clone(),
            self.doc.into(),
        ]
    }
}

/// The table of the units, e.g. `mm`.
pub fn units_table() -> TableBuilder {
    UnitInfo::all().collect()
}
