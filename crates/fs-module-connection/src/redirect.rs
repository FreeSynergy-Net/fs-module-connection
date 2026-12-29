//! The redirect rule.
//!
//! Pattern: State (the policy counts the hops it has allowed) + Value Object (the origin that is pinned) - a redirect may only
//! lead to another path on the SAME scheme, host and port the account names, at most [`MAX_REDIRECTS`] times. A redirect to another
//! host, another port, another scheme or a location with userinfo is refused, so the lease never goes to a third host. Every
//! allowed hop is resolved and judged again by the door (a name can rebind between two hops).

use super::Reason;

/// The ceiling of redirects in code. Data may lower it (to 0), never raise it.
pub const MAX_REDIRECTS: u8 = 3;

/// Pattern: Value Object - the host and port an account is pinned to (scheme is always `https`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    host: String,
    port: u16,
}

impl Origin {
    /// The origin `host` (lower case ASCII, as the endpoint stores it) and `port`.
    #[must_use]
    pub fn new(host: &str, port: u16) -> Self {
        Self {
            host: host.to_ascii_lowercase(),
            port,
        }
    }
}

/// Pattern: State - counts the redirects of ONE request.
#[derive(Debug)]
pub struct RedirectPolicy {
    origin: Origin,
    left: u8,
}

impl RedirectPolicy {
    /// The policy for `origin` with `wanted` redirects; a number above [`MAX_REDIRECTS`] is lowered to it.
    #[must_use]
    pub fn new(origin: Origin, wanted: u8) -> Self {
        Self {
            origin,
            left: wanted.min(MAX_REDIRECTS),
        }
    }

    /// Follows the `Location` of an answer: the path (and query) to ask next, on the same origin.
    ///
    /// # Errors
    /// `Reason::Redirect` when the ceiling is used up, the location leaves the origin or is malformed.
    pub fn follow<'a>(&mut self, location: &'a str) -> Result<&'a str, Reason> {
        if self.left == 0 {
            return Err(Reason::Redirect);
        }
        let path = self.same_origin_path(location).ok_or(Reason::Redirect)?;
        self.left -= 1;
        Ok(path)
    }

    fn same_origin_path<'a>(&self, location: &'a str) -> Option<&'a str> {
        // a fragment is no part of the request: it is cut here, so the transport never sees one
        let location = location.split('#').next().unwrap_or("");
        if location.is_empty() || !location.bytes().all(|b| b.is_ascii_graphic() && b != b'\\') {
            return None;
        }
        if let Some(rest) = location.strip_prefix("https://") {
            let (authority, tail) = match rest.find(['/', '?', '#']) {
                Some(at) => rest.split_at(at),
                None => (rest, "/"),
            };
            let (host, port) = match authority.rsplit_once(':') {
                Some((host, port)) => (host, port.parse::<u16>().ok()?),
                None => (authority, 443),
            };
            let same = !host.contains('@')
                && host.eq_ignore_ascii_case(&self.origin.host)
                && port == self.origin.port;
            // the same rule as a relative location: one leading slash, never `//` (a path of `//host` is read as a host by a proxy or a client)
            return (same && tail.starts_with('/') && !tail.starts_with("//")).then_some(tail);
        }
        // A relative location: one leading slash, not a scheme-relative `//host`.
        (location.starts_with('/') && !location.starts_with("//")).then_some(location)
    }
}
