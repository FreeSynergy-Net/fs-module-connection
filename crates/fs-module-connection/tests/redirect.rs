//! Kit rows of the redirect rule: the ceiling, the pinned origin, the refused locations.
//!
//! Pattern: Table-driven test - one row per location.

use fs_module_connection::{MAX_REDIRECTS, Origin, Reason, RedirectPolicy};

fn policy(wanted: u8) -> RedirectPolicy {
    RedirectPolicy::new(Origin::new("Api.Example.org", 443), wanted)
}

#[test]
fn the_ceiling_is_three_and_data_cannot_raise_it() {
    assert_eq!(MAX_REDIRECTS, 3);
    let mut raised = policy(200);
    for _ in 0..3 {
        assert_eq!(raised.follow("/next"), Ok("/next"));
    }
    assert_eq!(
        raised.follow("/next"),
        Err(Reason::Redirect),
        "the fourth redirect is refused"
    );
}

#[test]
fn data_may_lower_the_ceiling_to_zero() {
    let mut none = policy(0);
    assert_eq!(none.follow("/next"), Err(Reason::Redirect));
    let mut one = policy(1);
    assert_eq!(one.follow("/a"), Ok("/a"));
    assert_eq!(one.follow("/b"), Err(Reason::Redirect));
}

#[test]
fn a_path_on_the_same_origin_is_followed() {
    let mut p = policy(3);
    assert_eq!(p.follow("/v2/items?page=2"), Ok("/v2/items?page=2"));
    assert_eq!(p.follow("https://api.example.org/login"), Ok("/login"));
    assert_eq!(p.follow("https://API.EXAMPLE.ORG:443/x"), Ok("/x"));
}

#[test]
fn a_host_only_location_means_the_root() {
    let mut p = policy(3);
    assert_eq!(p.follow("https://api.example.org"), Ok("/"));
    assert_eq!(p.follow("https://api.example.org:443"), Ok("/"));
}

#[test]
fn a_location_that_leaves_the_origin_is_refused() {
    for location in [
        "https://other.example.org/x",
        "https://api.example.org.evil.example/x",
        "https://evil.example/api.example.org",
        "https://api.example.org:8443/x",
        "http://api.example.org/x",
        "//api.example.org/x",
        "ftp://api.example.org/x",
        "file:///etc/passwd",
        "https://user@api.example.org/x",
        "https://user:pw@api.example.org/x",
        "https://api.example.org@evil.example/x",
        "https://127.0.0.1/x",
        "https://api.example.org\\@evil.example/",
        "https://api.example.org//evil.example/x",
        "https://api.example.org:443//evil.example/x",
    ] {
        let mut p = policy(3);
        assert_eq!(p.follow(location), Err(Reason::Redirect), "{location}");
    }
}

#[test]
fn a_malformed_location_is_refused() {
    for location in [
        "",
        "x",
        "relative/path",
        "/a b",
        "/a\tb",
        "/a\nb",
        "/a\\b",
        "/\u{e9}",
        "?q=1",
        "#frag",
    ] {
        let mut p = policy(3);
        assert_eq!(p.follow(location), Err(Reason::Redirect), "{location:?}");
    }
}

#[test]
fn a_refused_location_does_not_use_up_a_hop() {
    let mut p = policy(1);
    assert_eq!(p.follow("https://evil.example/"), Err(Reason::Redirect));
    assert_eq!(
        p.follow("/ok"),
        Ok("/ok"),
        "the one allowed hop is still there"
    );
}

#[test]
fn a_fragment_of_the_location_is_cut_before_the_transport_sees_it() {
    let mut p = policy(3);
    assert_eq!(p.follow("/a#frag"), Ok("/a"));
    assert_eq!(p.follow("https://api.example.org/b?x=1#frag"), Ok("/b?x=1"));
    assert_eq!(p.follow("/c#"), Ok("/c"));
}
