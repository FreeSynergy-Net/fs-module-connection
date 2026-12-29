//! The arguments of the native word `account.create`, checked: syntax only, in a fixed order, each refusal a closed word that never
//! holds a piece of the input.
//!
//! Pattern: Template Method (the checks run in one order) over Value Objects of the connection contract; Null Object for the lease
//! (a new account holds no credential, so the word takes none). The caller is a Person, the holder is the caller, the status is
//! `unlinked`: none of these is an argument. That the name is unique per holder is the host's unique key in the same write unit,
//! never a read before the write (see CHECKLIST.md).

use std::fmt;

use fs_connection_contract::{AccountId, ServiceEndpoint, ServiceKind, WayName};

/// The ways this module serves, with whether the way needs a credential (data: `data/ways.toml`).
const WAYS: &str = include_str!("../data/ways.toml");

/// The longest `platformOwner` reference text.
const OWNER_MAX: usize = 64;

/// The names of the arguments of the word, in the order they are checked.
const ARGUMENTS: [&str; 5] = ["name", "service", "endpoint", "way", "platformOwner"];

/// Why the arguments of `account.create` are refused. The word never holds a piece of the input.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CreateRefusal {
    /// An argument the word does not know (`holder`, `status` and `credential` are never arguments).
    ArgumentUnknown,
    /// An argument given twice.
    ArgumentTwice,
    /// A required argument is missing.
    ArgumentMissing,
    /// `name` is no account id.
    Name,
    /// `service` is no service kind.
    Service,
    /// `way` is no way of the closed choice this module serves.
    Way,
    /// `endpoint` is not an https address the contract accepts.
    Endpoint,
    /// `platformOwner` is empty, too long or holds a control character.
    PlatformOwner,
}

impl CreateRefusal {
    /// The stable word of the refusal.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::ArgumentUnknown => "account-create-argument-unknown",
            Self::ArgumentTwice => "account-create-argument-twice",
            Self::ArgumentMissing => "account-create-argument-missing",
            Self::Name => "account-create-name",
            Self::Service => "account-create-service",
            Self::Way => "account-create-way",
            Self::Endpoint => "account-create-endpoint",
            Self::PlatformOwner => "account-create-platform-owner",
        }
    }
}

impl fmt::Display for CreateRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for CreateRefusal {}

/// The ways served and whether each needs a credential, read from the data file.
fn ways() -> impl Iterator<Item = (&'static str, bool)> {
    let mut word = "";
    WAYS.lines().filter_map(move |line| {
        let line = line.trim();
        if let Some(value) = line.strip_prefix("word = ") {
            word = value.trim_matches('"');
            None
        } else {
            line.strip_prefix("credential = ")
                .map(|needs| (word, needs == "true"))
        }
    })
}

/// A new account as the word makes it: checked values, no holder, no status, no credential.
#[derive(Clone, PartialEq, Eq)]
pub struct NewAccount {
    name: AccountId,
    service: ServiceKind,
    endpoint: ServiceEndpoint,
    // The text exactly as it passed the contract's parse: what the host stores.
    endpoint_text: String,
    way: WayName,
    needs_credential: bool,
    platform_owner: Option<String>,
}

impl fmt::Debug for NewAccount {
    /// Names the shape only: neither the endpoint nor the name nor the owner reference is printed.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NewAccount { .. }")
    }
}

impl NewAccount {
    /// Checks the arguments of `account.create` (name, value pairs as the word receives them).
    ///
    /// The order: the argument names (unknown, twice, missing), then `name`, `service`, `way`, `endpoint`, `platformOwner`. A failed check
    /// writes nothing and returns one closed word.
    ///
    /// # Errors
    /// The first [`CreateRefusal`] in that order.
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
        let [name, service, endpoint, way, owner] = seen;
        let (Some(name), Some(service), Some(endpoint), Some(way)) = (name, service, endpoint, way)
        else {
            return Err(CreateRefusal::ArgumentMissing);
        };
        let name = AccountId::parse(name).map_err(|_| CreateRefusal::Name)?;
        let service = ServiceKind::parse(service).map_err(|_| CreateRefusal::Service)?;
        let way_text = way;
        let way = WayName::parse(way_text).map_err(|_| CreateRefusal::Way)?;
        let needs_credential = ways()
            .find(|(served, _)| *served == way_text)
            .map(|(_, needs)| needs)
            .ok_or(CreateRefusal::Way)?;
        let endpoint_text = endpoint.to_owned();
        let endpoint = ServiceEndpoint::parse(endpoint).map_err(|_| CreateRefusal::Endpoint)?;
        let platform_owner = match owner {
            None => None,
            Some(text)
                if text.is_empty()
                    || text.chars().count() > OWNER_MAX
                    || text.chars().any(char::is_control) =>
            {
                return Err(CreateRefusal::PlatformOwner);
            }
            Some(text) => Some(text.to_owned()),
        };
        Ok(Self {
            name,
            service,
            endpoint,
            endpoint_text,
            way,
            needs_credential,
            platform_owner,
        })
    }

    /// Whether this way needs a credential before the account can leave `unlinked` (false for `public`).
    #[must_use]
    pub const fn needs_credential(&self) -> bool {
        self.needs_credential
    }

    /// The columns the host writes for this account (the holder is filled by the host from the caller, and the status is `unlinked`).
    #[must_use]
    pub fn given(&self) -> Vec<(String, String)> {
        let mut columns = vec![
            ("name".to_owned(), self.name.as_str().to_owned()),
            ("service".to_owned(), self.service.as_str().to_owned()),
            ("endpoint".to_owned(), self.endpoint_text.clone()),
            ("way".to_owned(), self.way.as_str().to_owned()),
            ("status".to_owned(), "unlinked".to_owned()),
        ];
        if let Some(owner) = &self.platform_owner {
            columns.push(("platformOwner".to_owned(), owner.clone()));
        }
        columns
    }
}
