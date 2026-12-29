//! The egress door of ONE account.
//!
//! Pattern: Port and Adapter (the door answers the contract's `EgressDoor`; the transport is the port to the network, a fake in the
//! tests) + State (one request is a loop over the allowed hops). The door is minted for ONE account and its stored endpoint: a
//! request names neither, so a kind cannot send for another account or to another address. It resolves once per hop, judges EVERY
//! returned address, hands the checked list to the transport (which connects only to that list and never resolves), and follows a
//! redirect only inside the origin, at most three times, resolving and judging again at every hop (a name can rebind between hops).

use std::net::IpAddr;

use fs_connection_contract::{AccountId, Answer, EgressDoor, Refusal, Request, ServiceEndpoint};

use super::{Origin, RedirectPolicy, Resolver, resolve_checked};

/// Pattern: Value Object - what the service answered to one exchange.
#[derive(Debug)]
pub enum Reply {
    /// The bounded answer.
    Answer(Answer),
    /// A redirect: the `Location` the service named.
    Redirect(String),
}

/// Pattern: Port - one exchange with the service. The adapter of the client head connects only to `to` (the list the door judged),
/// attaches the lease for this exchange only and never to another host, bounds the reply in bytes and time, and never resolves.
pub trait Transport {
    /// Sends `request` for `path` of `origin` to exactly the addresses `to`.
    ///
    /// # Errors
    /// A closed refusal code.
    fn exchange(
        &self,
        to: &[IpAddr],
        origin: &Origin,
        path: &str,
        request: &Request,
    ) -> Result<Reply, Refusal>;
}

/// The door of one account: its id, its stored endpoint, its redirect allowance and the two ports.
pub struct Door<'a> {
    account: AccountId,
    endpoint: ServiceEndpoint,
    redirects: u8,
    resolver: &'a dyn Resolver,
    transport: &'a dyn Transport,
}

impl<'a> Door<'a> {
    /// The door of `account` at its stored `endpoint`; `redirects` is the data's allowance (the code lowers it to the ceiling).
    #[must_use]
    pub fn new(
        account: AccountId,
        endpoint: ServiceEndpoint,
        redirects: u8,
        resolver: &'a dyn Resolver,
        transport: &'a dyn Transport,
    ) -> Self {
        Self {
            account,
            endpoint,
            redirects,
            resolver,
            transport,
        }
    }

    /// The path the endpoint stores (path and query; the contract refuses a fragment); the root when it names none.
    fn first_path(&self) -> String {
        let written = self.endpoint.path();
        if written.is_empty() {
            "/".to_owned()
        } else {
            written.to_owned()
        }
    }
}

impl EgressDoor for Door<'_> {
    fn account(&self) -> &AccountId {
        &self.account
    }

    fn send(&self, request: &Request) -> Result<Answer, Refusal> {
        let origin = Origin::new(self.endpoint.host(), self.endpoint.port());
        let mut policy = RedirectPolicy::new(origin.clone(), self.redirects);
        let mut path = self.first_path();
        loop {
            let addresses = resolve_checked(self.resolver, self.endpoint.host())?;
            match self
                .transport
                .exchange(&addresses, &origin, &path, request)?
            {
                Reply::Answer(answer) => return Ok(answer),
                Reply::Redirect(location) => policy.follow(&location)?.clone_into(&mut path),
            }
        }
    }
}
