//! The commands of whoever operates the pilot. They are the only way to make an invite.

use std::ffi::OsString;

use crate::commands::Failure;
use crate::config::Variables;
use crate::diagnostics::Category;

/// Not implemented yet: every command fails.
pub fn access(_arguments: &[OsString], _variables: &Variables) -> Result<(), Failure> {
    Err(Category::Internal.into())
}
