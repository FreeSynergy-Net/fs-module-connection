//! Kit rows of the limiter: the burst, the refill, the penalty, the isolation of keys and classes, the fail-closed class and the
//! rule that a settings profile can only tighten.
//!
//! Pattern: Table-driven test over a clock that the test sets (no waiting).

use fs_module_connection::{Admit, Limit, LimitSheet, Limiter};

fn limit(burst: u32, every_ms: u64) -> Limit {
    Limit::new(burst, every_ms).expect("a limit")
}

fn sheet() -> LimitSheet {
    LimitSheet::new(vec![
        ("send".to_owned(), limit(2, 1000)),
        ("read".to_owned(), limit(5, 100)),
    ])
}

fn limiter() -> Limiter<&'static str> {
    Limiter::new(sheet())
}

#[test]
fn a_limit_with_a_zero_burst_or_a_zero_interval_does_not_exist() {
    assert!(Limit::new(0, 1000).is_none());
    assert!(Limit::new(1, 0).is_none());
    assert_eq!(limit(3, 250).burst(), 3);
    assert_eq!(limit(3, 250).every_ms(), 250);
}

#[test]
fn the_burst_goes_out_then_the_call_waits_for_the_next_token() {
    let mut l = limiter();
    assert_eq!(l.admit(&"a", "send", 0), Admit::Go);
    assert_eq!(l.admit(&"a", "send", 0), Admit::Go);
    assert_eq!(l.admit(&"a", "send", 0), Admit::NotYet { until: 1000 });
    assert_eq!(l.admit(&"a", "send", 999), Admit::NotYet { until: 1000 });
    assert_eq!(l.admit(&"a", "send", 1000), Admit::Go);
    assert_eq!(l.admit(&"a", "send", 1000), Admit::NotYet { until: 2000 });
}

#[test]
fn a_long_pause_refills_to_the_burst_and_no_further() {
    let mut l = limiter();
    assert_eq!(l.admit(&"a", "send", 0), Admit::Go);
    assert_eq!(l.admit(&"a", "send", 0), Admit::Go);
    assert_eq!(l.admit(&"a", "send", 10_000), Admit::Go);
    assert_eq!(l.admit(&"a", "send", 10_000), Admit::Go);
    assert_eq!(
        l.admit(&"a", "send", 10_000),
        Admit::NotYet { until: 11_000 }
    );
}

#[test]
fn a_partial_refill_keeps_its_remainder() {
    let mut l = limiter();
    for _ in 0..2 {
        assert_eq!(l.admit(&"a", "send", 0), Admit::Go);
    }
    assert_eq!(
        l.admit(&"a", "send", 1500),
        Admit::Go,
        "one token after 1000 ms"
    );
    assert_eq!(
        l.admit(&"a", "send", 1500),
        Admit::NotYet { until: 2000 },
        "the other 500 ms still count"
    );
    assert_eq!(l.admit(&"a", "send", 2000), Admit::Go);
}

#[test]
fn two_accounts_and_two_classes_do_not_share_a_budget() {
    let mut l = limiter();
    for _ in 0..2 {
        assert_eq!(l.admit(&"a", "send", 0), Admit::Go);
    }
    assert!(matches!(l.admit(&"a", "send", 0), Admit::NotYet { .. }));
    assert_eq!(l.admit(&"b", "send", 0), Admit::Go, "another account");
    assert_eq!(l.admit(&"a", "read", 0), Admit::Go, "another class");
}

#[test]
fn a_penalty_blocks_the_key_until_its_time_and_a_shorter_one_does_not_shorten_it() {
    let mut l = limiter();
    l.penalise(&"a", "send", 5000);
    assert_eq!(l.admit(&"a", "send", 100), Admit::NotYet { until: 5000 });
    l.penalise(&"a", "send", 2000);
    assert_eq!(l.admit(&"a", "send", 4999), Admit::NotYet { until: 5000 });
    assert_eq!(l.admit(&"a", "send", 5000), Admit::Go);
    assert_eq!(
        l.admit(&"b", "send", 100),
        Admit::Go,
        "another account is not penalised"
    );
}

#[test]
fn a_blocked_call_uses_no_token() {
    let mut l = limiter();
    l.penalise(&"a", "send", 1000);
    for _ in 0..5 {
        assert!(matches!(l.admit(&"a", "send", 10), Admit::NotYet { .. }));
    }
    assert_eq!(l.admit(&"a", "send", 1000), Admit::Go);
    assert_eq!(
        l.admit(&"a", "send", 1000),
        Admit::Go,
        "the whole burst is still there"
    );
}

#[test]
fn a_clock_that_goes_back_gives_no_free_tokens() {
    let mut l = limiter();
    for _ in 0..2 {
        assert_eq!(l.admit(&"a", "send", 5000), Admit::Go);
    }
    assert!(matches!(l.admit(&"a", "send", 1000), Admit::NotYet { .. }));
}

#[test]
fn a_class_that_is_not_on_the_sheet_is_refused_and_a_penalty_for_it_does_nothing() {
    let mut l = limiter();
    assert_eq!(l.admit(&"a", "media", 0), Admit::NoSuchClass);
    l.penalise(&"a", "media", 9999);
    assert_eq!(l.admit(&"a", "media", 0), Admit::NoSuchClass);
}

#[test]
fn a_class_named_twice_on_a_sheet_keeps_the_stricter_limit() {
    let both = LimitSheet::new(vec![
        ("send".to_owned(), limit(5, 100)),
        ("send".to_owned(), limit(2, 1000)),
    ]);
    assert_eq!(both.get("send"), Some(limit(2, 1000)));
    let other_way = LimitSheet::new(vec![
        ("send".to_owned(), limit(2, 1000)),
        ("send".to_owned(), limit(5, 100)),
    ]);
    assert_eq!(other_way.get("send"), Some(limit(2, 1000)));
}

#[test]
fn a_profile_can_only_tighten_and_cannot_add_a_class() {
    let profile = LimitSheet::new(vec![
        ("send".to_owned(), limit(1, 5000)),
        ("read".to_owned(), limit(50, 10)),
        ("admin".to_owned(), limit(1, 1)),
    ]);
    let tight = sheet().tightened(&profile);
    assert_eq!(
        tight.get("send"),
        Some(limit(1, 5000)),
        "smaller burst and slower refill win"
    );
    assert_eq!(
        tight.get("read"),
        Some(limit(5, 100)),
        "a looser profile changes nothing"
    );
    assert_eq!(tight.get("admin"), None, "a profile cannot add a class");
    let mixed = sheet().tightened(&LimitSheet::new(vec![("send".to_owned(), limit(9, 5000))]));
    assert_eq!(
        mixed.get("send"),
        Some(limit(2, 5000)),
        "each of the two numbers takes the stricter side"
    );
    assert_eq!(
        sheet().tightened(&LimitSheet::default()),
        sheet(),
        "no profile, no change"
    );
}
