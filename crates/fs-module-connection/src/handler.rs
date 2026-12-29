//! The native words `account.create` and `account.update` as the module runs them: check the arguments, then write the record as the
//! CALLER's own hand.
//!
//! Pattern: Command handler over the host's person-hand write. The host refuses a seat that is not a person's own hand
//! (`actor-not-a-person`), fills the holder from the caller (`computed = "actor"`, never an argument) and writes only the
//! `word_written` columns; this function adds the checks of the arguments and the status `unlinked`. A failed check writes nothing.

use std::fmt;

use fs_core_objects::ObjectId;
use fs_core_objects_host::{Created, ModuleKey, ObjectHost, Refusal};
use fs_door_client::WriteGrant;

use crate::{ChangedAccount, CreateRefusal, NewAccount};

/// The kind of the account in the sheet.
const KIND: &str = "Account";

/// Why `account.create` did not write.
#[derive(Debug)]
#[non_exhaustive]
pub enum AccountCreateError {
    /// The arguments are refused (nothing was written).
    Arguments(CreateRefusal),
    /// The host refused the write (the caller is no person's own hand, the column is not `word_written`, the name is taken ...).
    Host(Refusal),
}

impl AccountCreateError {
    /// The stable code: the word of the argument refusal, or the code of the host refusal.
    #[must_use]
    pub fn code(&self) -> &str {
        match self {
            Self::Arguments(refusal) => refusal.word(),
            Self::Host(refusal) => refusal.code(),
        }
    }
}

impl fmt::Display for AccountCreateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

impl std::error::Error for AccountCreateError {}

/// Creates the account of the caller: `arguments` are name, service, endpoint, way and optionally platformOwner.
///
/// # Errors
/// [`AccountCreateError::Arguments`] for a refused argument, [`AccountCreateError::Host`] for the host's refusal.
pub async fn create_account(
    host: &ObjectHost,
    key: &ModuleKey,
    arguments: &[(String, String)],
    grant: &WriteGrant<'_>,
    now: i64,
) -> Result<Created, AccountCreateError> {
    let account = NewAccount::check(arguments).map_err(AccountCreateError::Arguments)?;
    host.module_write_create(KIND, key, &account.given(), grant, now)
        .await
        .map_err(AccountCreateError::Host)
}

/// Changes `service`, `endpoint` or `way` of the caller's account `id` (a change to a way without a credential is refused while a credential reference is stored) under the revision `expect` the caller saw, and moves the account back
/// to `unlinked` in the same write (the credential must be confirmed again). The arguments are checked as the create word checks them.
///
/// # Errors
/// [`AccountCreateError::Arguments`] for a refused argument (nothing is written), [`AccountCreateError::Host`] for the host's refusal.
pub async fn update_account(
    host: &ObjectHost,
    key: &ModuleKey,
    id: ObjectId,
    expect: u64,
    arguments: &[(String, String)],
    grant: &WriteGrant<'_>,
    now: i64,
) -> Result<Created, AccountCreateError> {
    let change = ChangedAccount::check(arguments).map_err(AccountCreateError::Arguments)?;
    if change.names_credentialless_way() {
        // A way without a credential must not keep a stored reference: read the record the caller sees (the revision `expect` guards the write).
        let row = host
            .get(KIND, id, grant.call())
            .await
            .map_err(AccountCreateError::Host)?;
        if row
            .values
            .iter()
            .any(|(n, v)| n == "credential" && !v.is_empty())
        {
            return Err(AccountCreateError::Arguments(
                CreateRefusal::CredentialStored,
            ));
        }
    }
    host.module_write_update(KIND, id, key, expect, &change.given(), grant, now)
        .await
        .map_err(AccountCreateError::Host)
}
