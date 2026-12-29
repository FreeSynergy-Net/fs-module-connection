//! The native word `account.link`: the account leaves `unlinked` for `ready`, once it holds what its way needs.
//!
//! Pattern: Command handler over the host's person-hand write, with a Guard in front (the module check of the way). A way that needs a
//! credential (data: `data/ways.toml`) links only with a credential reference, the one given now or the one the record already holds;
//! the way `public` takes none and links without. Only the status `unlinked` moves on: a `ready`, `paused`, `penalised`, `revoked` or
//! `broken` account is not linked by this word. The record is read through the caller's own sight (an unseen record is `record-unseen`,
//! one answer); the write is the caller's own hand under the revision just read, so a record changed in between is refused (`changed`),
//! never overwritten. The credential is a reference to a vault lease and never a secret; no refusal word holds a piece of the input.

use std::fmt;

use fs_connection_contract::LeaseRef;
use fs_core_door_client::WriteGrant;
use fs_core_object_host::{Created, ModuleKey, ObjectHost, Refusal};
use fs_core_value::ObjectId;

use crate::create::ways;

/// The kind of the account in the sheet.
const KIND: &str = "Account";

/// Why the arguments or the state of `account.link` are refused. The word never holds a piece of the input.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LinkRefusal {
    /// An argument the word does not know (only `credential` is one).
    ArgumentUnknown,
    /// An argument given twice.
    ArgumentTwice,
    /// `credential` is no lease reference (the contract's name rule).
    Credential,
    /// The vault does not confirm that the credential reference resolves for the holder of the account.
    CredentialUnconfirmed,
    /// The account is not `unlinked` (this word moves nothing else).
    NotUnlinked,
    /// The way needs a credential and neither the record nor the call has one.
    CredentialMissing,
    /// The way takes no credential and one was given.
    CredentialNotTaken,
    /// The record names a way this module does not serve.
    Way,
}

impl LinkRefusal {
    /// The stable word of the refusal.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::ArgumentUnknown => "account-link-argument-unknown",
            Self::ArgumentTwice => "account-link-argument-twice",
            Self::Credential => "account-link-credential",
            Self::CredentialUnconfirmed => "account-link-credential-unconfirmed",
            Self::NotUnlinked => "account-link-not-unlinked",
            Self::CredentialMissing => "account-link-credential-missing",
            Self::CredentialNotTaken => "account-link-credential-not-taken",
            Self::Way => "account-link-way",
        }
    }
}

impl fmt::Display for LinkRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for LinkRefusal {}

/// Why `account.link` did not write.
#[derive(Debug)]
#[non_exhaustive]
pub enum AccountLinkError {
    /// The arguments or the state are refused (nothing was written).
    Link(LinkRefusal),
    /// The host refused the read or the write (the record is not seen, the revision changed, the caller is no person's own hand ...).
    Host(Refusal),
}

impl AccountLinkError {
    /// The stable code: the word of the link refusal, or the code of the host refusal.
    #[must_use]
    pub fn code(&self) -> &str {
        match self {
            Self::Link(refusal) => refusal.word(),
            Self::Host(refusal) => refusal.code(),
        }
    }
}

impl fmt::Display for AccountLinkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for AccountLinkError {}

/// The vault as this word needs it: a question only, never a secret. `true` when the lease reference resolves FOR THIS HOLDER (an entry
/// of the holder's own vault); any doubt, an unreadable vault included, is `false`.
pub trait Vault {
    /// Whether `lease` names a live entry of the vault of `holder` (the reference text of the person the account belongs to).
    fn resolves(&self, lease: &LeaseRef, holder: &str) -> bool;
}

/// The credential argument: at most one, a lease reference by the contract's own rule.
fn credential_argument(arguments: &[(String, String)]) -> Result<Option<LeaseRef>, LinkRefusal> {
    let mut found = None;
    for (name, value) in arguments {
        if name != "credential" {
            return Err(LinkRefusal::ArgumentUnknown);
        }
        if found.is_some() {
            return Err(LinkRefusal::ArgumentTwice);
        }
        found = Some(LeaseRef::parse(value).map_err(|_| LinkRefusal::Credential)?);
    }
    Ok(found)
}

/// The module check: what this account may be linked with. `held` says whether the record already holds a credential.
fn check(status: &str, way: &str, held: bool, given: bool) -> Result<bool, LinkRefusal> {
    if status != "unlinked" {
        return Err(LinkRefusal::NotUnlinked);
    }
    let needs = ways()
        .into_iter()
        .find(|(word, _)| word == way)
        .map(|(_, needs)| needs)
        .ok_or(LinkRefusal::Way)?;
    match (needs, held, given) {
        (false, _, true) => Err(LinkRefusal::CredentialNotTaken),
        (true, false, false) => Err(LinkRefusal::CredentialMissing),
        _ => Ok(needs),
    }
}

fn value<'a>(values: &'a [(String, String)], name: &str) -> Option<&'a str> {
    values
        .iter()
        .find(|(n, v)| n == name && !v.is_empty())
        .map(|(_, v)| v.as_str())
}

/// Links the account `id` of the caller: `arguments` are `credential` (optional). Returns the new revision. A way that needs a credential
/// is written `ready` only when `vault` confirms that the reference resolves for the holder of the account.
///
/// # Errors
/// [`AccountLinkError::Link`] for a refused argument or state, [`AccountLinkError::Host`] for the host's refusal (including
/// `record-unseen` and `changed`).
pub async fn link_account(
    host: &ObjectHost,
    key: &ModuleKey,
    vault: &dyn Vault,
    id: ObjectId,
    arguments: &[(String, String)],
    grant: &WriteGrant<'_>,
    now: i64,
) -> Result<Created, AccountLinkError> {
    let given = credential_argument(arguments).map_err(AccountLinkError::Link)?;
    let row = host
        .get(KIND, id, grant.call())
        .await
        .map_err(AccountLinkError::Host)?;
    let status = value(&row.values, "status").unwrap_or("");
    let way = value(&row.values, "way").unwrap_or("");
    let held = value(&row.values, "credential");
    let needs =
        check(status, way, held.is_some(), given.is_some()).map_err(AccountLinkError::Link)?;
    if needs {
        let lease = match (&given, held) {
            (Some(lease), _) => lease.clone(),
            (None, Some(text)) => LeaseRef::parse(text)
                .map_err(|_| AccountLinkError::Link(LinkRefusal::Credential))?,
            (None, None) => return Err(AccountLinkError::Link(LinkRefusal::CredentialMissing)),
        };
        let holder = value(&row.values, "holder").unwrap_or("");
        if holder.is_empty() || !vault.resolves(&lease, holder) {
            return Err(AccountLinkError::Link(LinkRefusal::CredentialUnconfirmed));
        }
    }
    let mut changes = vec![("status".to_owned(), "ready".to_owned())];
    if let Some(lease) = &given {
        changes.push(("credential".to_owned(), lease.as_str().to_owned()));
    }
    host.module_write_update(KIND, id, key, row.revision, &changes, grant, now)
        .await
        .map_err(AccountLinkError::Host)
}
