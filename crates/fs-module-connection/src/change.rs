//! The arguments of the native word `account.update`, checked: the three columns that decide where a credential goes (`service`,
//! `endpoint`, `way`) change only here, with the checks of `account.create`, and every change returns the account to `unlinked`.
//!
//! Pattern: Template Method (the same checks as the create word, shared helpers) over Value Objects of the connection contract. A
//! change of the endpoint of a READY account would otherwise send its credential to a new address: the status goes back to `unlinked`
//! in the same write, so the credential has to be confirmed again.

use fs_connection_contract::ServiceKind;

use crate::CreateRefusal;
use crate::create::{checked_endpoint, served_way};

/// The names of the arguments of the word.
const ARGUMENTS: [&str; 3] = ["service", "endpoint", "way"];

/// A checked change of an account: at least one of service, endpoint and way; the status goes back to `unlinked`, and a change to a way without a credential is refused by the handler while a credential reference is stored.
#[derive(Clone, PartialEq, Eq)]
pub struct ChangedAccount {
    columns: Vec<(String, String)>,
    credentialless_way: bool,
}

impl std::fmt::Debug for ChangedAccount {
    /// Names the shape only: no value is printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ChangedAccount { .. }")
    }
}

impl ChangedAccount {
    /// Checks the arguments of `account.update` (name, value pairs): an unknown or doubled argument, then none given, then each value as
    /// the create word checks it (`service`, `way`, `endpoint`).
    ///
    /// # Errors
    /// The first [`CreateRefusal`]; `ArgumentMissing` when no argument is given.
    pub fn check(arguments: &[(String, String)]) -> Result<Self, CreateRefusal> {
        let mut seen: [Option<&str>; ARGUMENTS.len()] = [None; ARGUMENTS.len()];
        for (name, value) in arguments {
            let at = ARGUMENTS
                .iter()
                .position(|known| known == name)
                .ok_or(CreateRefusal::ArgumentUnknown)?;
            if seen[at].replace(value).is_some() {
                return Err(CreateRefusal::ArgumentTwice);
            }
        }
        let [service, endpoint, way] = seen;
        if service.is_none() && endpoint.is_none() && way.is_none() {
            return Err(CreateRefusal::ArgumentMissing);
        }
        let mut columns = Vec::new();
        let mut credentialless_way = false;
        if let Some(text) = service {
            let service = ServiceKind::parse(text).map_err(|_| CreateRefusal::Service)?;
            columns.push(("service".to_owned(), service.as_str().to_owned()));
        }
        if let Some(text) = way {
            let (way, needs_credential) = served_way(text)?;
            columns.push(("way".to_owned(), way.as_str().to_owned()));
            credentialless_way = !needs_credential;
        }
        if let Some(text) = endpoint {
            let (_, canonical) = checked_endpoint(text)?;
            columns.push(("endpoint".to_owned(), canonical));
        }
        columns.push(("status".to_owned(), "unlinked".to_owned()));
        Ok(Self {
            columns,
            credentialless_way,
        })
    }

    /// Whether the change names a way that needs no credential (`public`): the handler refuses it while the account holds a credential reference.
    #[must_use]
    pub const fn names_credentialless_way(&self) -> bool {
        self.credentialless_way
    }

    /// The columns the host writes: the changed ones and the status `unlinked`.
    #[must_use]
    pub fn given(&self) -> Vec<(String, String)> {
        self.columns.clone()
    }
}
