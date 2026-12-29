//! Rows of the arguments of `account.create`: the order of the checks, the closed words, what is never an argument.

use fs_module_connection::{CreateRefusal, NewAccount};

fn args(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()))
        .collect()
}

fn good() -> Vec<(&'static str, &'static str)> {
    vec![
        ("name", "my-matrix"),
        ("service", "matrix"),
        ("endpoint", "https://matrix.example.org"),
        ("way", "bot"),
    ]
}

fn refusal(pairs: &[(&str, &str)]) -> CreateRefusal {
    NewAccount::check(&args(pairs)).expect_err("this must be refused")
}

fn with(replace: &str, value: &'static str) -> Vec<(&'static str, &'static str)> {
    good()
        .into_iter()
        .map(|(n, v)| if n == replace { (n, value) } else { (n, v) })
        .collect()
}

#[test]
fn good_arguments_make_an_account_that_is_unlinked_and_has_no_credential() {
    let account = NewAccount::check(&args(&good())).expect("good");
    let columns = account.given();
    assert!(columns.contains(&("status".to_owned(), "unlinked".to_owned())));
    let names: Vec<&str> = columns.iter().map(|(n, _)| n.as_str()).collect();
    assert!(!names.contains(&"holder") && !names.contains(&"credential"));
    assert!(account.needs_credential());
}

#[test]
fn the_public_way_needs_no_credential() {
    let account = NewAccount::check(&args(&with("way", "public"))).expect("public");
    assert!(!account.needs_credential());
}

#[test]
fn holder_status_credential_and_unknown_names_are_not_arguments() {
    for extra in [
        "holder",
        "status",
        "credential",
        "penalisedUntil",
        "anything",
    ] {
        let mut all = good();
        all.push((extra, "x"));
        assert_eq!(refusal(&all), CreateRefusal::ArgumentUnknown, "{extra}");
    }
}

#[test]
fn an_argument_twice_or_missing_is_refused() {
    let mut twice = good();
    twice.push(("way", "user"));
    assert_eq!(refusal(&twice), CreateRefusal::ArgumentTwice);
    for missing in ["name", "service", "endpoint", "way"] {
        let rest: Vec<_> = good().into_iter().filter(|(n, _)| *n != missing).collect();
        assert_eq!(refusal(&rest), CreateRefusal::ArgumentMissing, "{missing}");
    }
}

#[test]
fn each_value_is_refused_with_its_own_closed_word() {
    assert_eq!(refusal(&with("name", "Bad Name")), CreateRefusal::Name);
    assert_eq!(
        refusal(&with("service", "Bad Service!")),
        CreateRefusal::Service
    );
    assert_eq!(refusal(&with("way", "teleport")), CreateRefusal::Way);
    assert_eq!(refusal(&with("way", "BOT")), CreateRefusal::Way);
}

#[test]
fn an_endpoint_the_contract_refuses_is_refused() {
    for bad in [
        "http://matrix.example.org",
        "https://user:pw@matrix.example.org",
        "https://matrix.example.org/#frag",
        "https://10.0.0.1",
        "https://localhost",
        "https://[::1]",
        "",
    ] {
        assert_eq!(
            refusal(&with("endpoint", bad)),
            CreateRefusal::Endpoint,
            "{bad}"
        );
    }
}

#[test]
fn the_platform_owner_is_optional_bounded_and_clean() {
    let mut with_owner = good();
    with_owner.push(("platformOwner", "some-person-reference"));
    let account = NewAccount::check(&args(&with_owner)).expect("optional");
    assert!(account.given().iter().any(|(n, _)| n == "platformOwner"));
    for bad in ["", "tab\there", &"x".repeat(200)] {
        let mut all = good();
        all.push(("platformOwner", bad));
        assert_eq!(refusal(&all), CreateRefusal::PlatformOwner);
    }
}

#[test]
fn the_order_of_the_checks_is_names_then_name_service_way_endpoint() {
    let all = [
        ("name", "Bad Name"),
        ("service", "Bad Service!"),
        ("endpoint", "http://x"),
        ("way", "teleport"),
    ];
    assert_eq!(refusal(&all), CreateRefusal::Name);
    let from_service = [
        ("name", "ok"),
        ("service", "Bad Service!"),
        ("endpoint", "http://x"),
        ("way", "teleport"),
    ];
    assert_eq!(refusal(&from_service), CreateRefusal::Service);
    let from_way = [
        ("name", "ok"),
        ("service", "matrix"),
        ("endpoint", "http://x"),
        ("way", "teleport"),
    ];
    assert_eq!(refusal(&from_way), CreateRefusal::Way);
}

#[test]
fn no_refusal_word_or_debug_output_holds_the_input() {
    let secret = "https://matrix.secret-host.example/private-path";
    let mut all = good();
    all.retain(|(n, _)| *n != "endpoint");
    all.push(("endpoint", secret));
    let account = NewAccount::check(&args(&all)).expect("good");
    let debug = format!("{account:?}");
    assert!(!debug.contains("secret-host") && !debug.contains("my-matrix"));
    let bad = refusal(&with("endpoint", "http://secret-host.example/private"));
    assert!(!bad.to_string().contains("secret"));
}

#[test]
fn the_words_are_stable() {
    assert_eq!(
        CreateRefusal::ArgumentUnknown.word(),
        "account-create-argument-unknown"
    );
    assert_eq!(CreateRefusal::Endpoint.word(), "account-create-endpoint");
    assert_eq!(CreateRefusal::Way.to_string(), "account-create-way");
}

#[test]
fn the_data_file_reads_and_every_way_is_there_exactly_once() {
    let ways = fs_module_connection::served_ways();
    let mut words: Vec<&str> = ways.iter().map(|(w, _)| w.as_str()).collect();
    words.sort_unstable();
    assert_eq!(words, ["bot", "public", "setup", "user"]);
    assert_eq!(ways.iter().filter(|(_, needs)| !needs).count(), 1);
    assert!(ways.iter().any(|(w, needs)| w == "public" && !needs));
}

#[test]
fn the_stored_endpoint_is_the_canonical_text_of_the_parts() {
    let endpoint = |text: &'static str| {
        NewAccount::check(&args(&with("endpoint", text)))
            .expect("good")
            .given()
            .into_iter()
            .find(|(n, _)| n == "endpoint")
            .map(|(_, v)| v)
            .expect("the endpoint column")
    };
    assert_eq!(
        endpoint("HTTPS://Matrix.Example.org:443/a?x=1"),
        "https://matrix.example.org/a?x=1"
    );
    assert_eq!(
        endpoint("https://matrix.example.org:8448"),
        "https://matrix.example.org:8448"
    );
    assert_eq!(
        endpoint("https://matrix.example.org"),
        "https://matrix.example.org"
    );
}
