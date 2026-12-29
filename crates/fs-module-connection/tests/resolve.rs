//! Kit rows of the whole-answer rule and of rebinding.
//!
//! Pattern: Fake object - a resolver that answers from a script, so the door's checks run offline.

use std::cell::Cell;
use std::net::IpAddr;

use fs_module_connection::{Reason, Resolver, resolve_checked};

struct Fixed(Result<Vec<IpAddr>, Reason>);

impl Resolver for Fixed {
    fn resolve(&self, _host: &str) -> Result<Vec<IpAddr>, Reason> {
        self.0.clone()
    }
}

/// Answers public the first time and private the second time (DNS rebinding).
struct Rebinding {
    asked: Cell<u8>,
}

impl Resolver for Rebinding {
    fn resolve(&self, _host: &str) -> Result<Vec<IpAddr>, Reason> {
        let asked = self.asked.get();
        self.asked.set(asked + 1);
        let text = if asked == 0 {
            "93.184.216.34"
        } else {
            "127.0.0.1"
        };
        Ok(vec![text.parse().expect("a test address")])
    }
}

fn ips(texts: &[&str]) -> Vec<IpAddr> {
    texts
        .iter()
        .map(|t| t.parse().expect("a test address"))
        .collect()
}

#[test]
fn a_public_answer_is_returned_whole() {
    let answer = ips(&["93.184.216.34", "2606:4700:4700::1111"]);
    let got = resolve_checked(&Fixed(Ok(answer.clone())), "example.org");
    assert_eq!(got, Ok(answer));
}

#[test]
fn one_private_address_refuses_the_whole_request() {
    for private in [
        "127.0.0.1",
        "10.1.2.3",
        "169.254.169.254",
        "::1",
        "::ffff:10.0.0.1",
        "fd00:ec2::254",
    ] {
        let first_private = ips(&[private, "93.184.216.34"]);
        let last_private = ips(&["93.184.216.34", private]);
        assert_eq!(
            resolve_checked(&Fixed(Ok(first_private)), "x.example"),
            Err(Reason::Private),
            "{private} first"
        );
        assert_eq!(
            resolve_checked(&Fixed(Ok(last_private)), "x.example"),
            Err(Reason::Private),
            "{private} last"
        );
    }
}

#[test]
fn an_empty_answer_and_a_failing_resolver_are_unresolved() {
    assert_eq!(
        resolve_checked(&Fixed(Ok(Vec::new())), "x.example"),
        Err(Reason::Unresolved)
    );
    assert_eq!(
        resolve_checked(&Fixed(Err(Reason::Unresolved)), "x.example"),
        Err(Reason::Unresolved)
    );
}

#[test]
fn a_name_that_rebinds_is_refused_at_the_second_look() {
    let resolver = Rebinding {
        asked: Cell::new(0),
    };
    assert!(
        resolve_checked(&resolver, "rebind.example").is_ok(),
        "the first look is public"
    );
    assert_eq!(
        resolve_checked(&resolver, "rebind.example"),
        Err(Reason::Private),
        "the next hop looks again"
    );
}

#[test]
fn the_codes_are_stable_and_carry_no_address() {
    assert_eq!(Reason::Private.code(), "url.private");
    assert_eq!(Reason::Unresolved.code(), "url.resolve");
    assert_eq!(Reason::Redirect.code(), "url.redirect");
    for reason in [Reason::Private, Reason::Unresolved, Reason::Redirect] {
        assert_eq!(reason.to_string(), reason.code());
        assert!(
            !format!("{reason:?}").contains('.')
                || format!("{reason:?}")
                    .chars()
                    .all(|c| c.is_ascii_alphabetic())
        );
    }
}
