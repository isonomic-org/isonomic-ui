// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

mod field;
mod form;
mod label_scope;

pub(crate) use label_scope::resolve_accessible_name;

pub use field::*;
pub use form::*;

/// Create a new [`Form`] with a vertical layout.
pub fn v_form() -> Form {
    Form::vertical()
}

/// Create a new [`Form`] with a horizontal layout.
pub fn h_form() -> Form {
    Form::horizontal()
}

/// Create a new [`Field`].
pub fn field() -> Field {
    Field::new()
}
