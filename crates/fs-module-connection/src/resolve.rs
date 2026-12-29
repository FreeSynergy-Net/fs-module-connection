//! The resolver port and the whole-answer rule.
//!
//! Pattern: Port and Adapter - the door owns the resolver, resolves once and hands the checked addresses to the client, which
//! connects to exactly those and never resolves on its own (that closes DNS rebinding). EVERY returned address is judged and a
//! single refused one refuses the whole request: the client could otherwise pick the bad one.

use std::net::IpAddr;

use super::{Reason, judge};

/// Pattern: Port - turns a host name into addresses. The system resolver is the adapter of the client head; the tests use a fake.
pub trait Resolver {
    /// The addresses of `host`, every one of them.
    ///
    /// # Errors
    /// `Reason::Unresolved` when the name does not resolve.
    fn resolve(&self, host: &str) -> Result<Vec<IpAddr>, Reason>;
}

/// Resolves `host` once and judges every address; the connection goes to exactly the returned list.
///
/// # Errors
/// `Unresolved` for an empty answer or a failing resolver; `Private` when any address is refused.
pub fn resolve_checked(resolver: &dyn Resolver, host: &str) -> Result<Vec<IpAddr>, Reason> {
    let addresses = resolver.resolve(host)?;
    if addresses.is_empty() {
        return Err(Reason::Unresolved);
    }
    for address in &addresses {
        judge(*address)?;
    }
    Ok(addresses)
}
