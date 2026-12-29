//! `fs-module-connection`: the native module that holds our accounts at outside services and is the one door every call to the
//! outside goes through (account records, the holder's consent, limits, the egress checks). The egress core is here: the judge of a
//! resolved address, the resolver port with the whole-answer rule, the redirect rule and the limiter (one budget per account and endpoint class). The account records and the client that
//! opens the connection come with their own heads: see `CHECKLIST.md`.
//!
//! Pattern: Ports and Adapters - the module is the one server that answers the egress door of the connection contract; the
//! resolver is a port the door owns (a fake in the tests, the system resolver in the client head).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod address;
mod change;
mod create;
mod handler;
mod limiter;
mod reason;
mod redirect;
mod resolve;

pub use address::judge;
pub use change::ChangedAccount;
pub use create::{CreateRefusal, NewAccount, served_ways};
pub use handler::{AccountCreateError, create_account, update_account};
pub use limiter::{Admit, Limit, LimitSheet, Limiter};
pub use reason::Reason;
pub use redirect::{MAX_REDIRECTS, Origin, RedirectPolicy};
pub use resolve::{Resolver, resolve_checked};
