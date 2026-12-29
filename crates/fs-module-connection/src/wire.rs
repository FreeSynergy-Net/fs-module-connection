//! The closed codes of the egress core, in the words of the contract.
//!
//! Pattern: Adapter - the module's reasons become the contract's refusal codes at the one place where an answer leaves the door, so
//! a kind sees only the contract's closed set and never an address or a host.

use fs_connection_contract::{Refusal, RefusalCode};

use super::Reason;

impl From<Reason> for Refusal {
    fn from(reason: Reason) -> Self {
        let code = match reason {
            Reason::Private | Reason::Redirect => RefusalCode::BadAddress,
            Reason::Unresolved => RefusalCode::Failed,
        };
        Refusal::new(code)
    }
}
