//! The closed answers of the egress checks.
//!
//! Pattern: Value Object - a refusal is a code from a closed set, never the address, the host or any text of the remote service
//! (they could carry a secret or tell what is not for the caller). A log line or an error holds the code and nothing else.

use std::fmt;

/// Why the egress core refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Reason {
    /// The name resolved to an address in a refused range (`url.private`).
    Private,
    /// The name resolved to nothing, or the resolver failed (`url.resolve`).
    Unresolved,
    /// A redirect to another host, port or scheme, a malformed location, or more redirects than the ceiling (`url.redirect`).
    Redirect,
}

impl Reason {
    /// The stable text of the code.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::Private => "url.private",
            Self::Unresolved => "url.resolve",
            Self::Redirect => "url.redirect",
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(self.code())
    }
}

impl std::error::Error for Reason {}
