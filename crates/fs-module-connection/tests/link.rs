//! The native word `account.link` on the real host of the object kit: an account leaves `unlinked` once it holds what its way needs,
//! only the holder sees and links it, and nothing else moves.

#[allow(
    dead_code,
    reason = "each rows file uses its part of the shared helpers"
)]
mod support;

use fs_module_connection::{create_account, link_account};
use fs_object_kit::{Rig, me};
use support::{args, rig_sheet};

const T0: i64 = 1_794_823_200_000;

const BOT: [(&str, &str); 4] = [
    ("name", "my-matrix"),
    ("service", "matrix"),
    ("endpoint", "https://matrix.example.org"),
    ("way", "bot"),
];

const PUBLIC: [(&str, &str); 4] = [
    ("name", "my-source"),
    ("service", "matrix"),
    ("endpoint", "https://source.example.org"),
    ("way", "public"),
];

async fn status_and_credential(
    rig: &Rig,
    id: fs_core_value::ObjectId,
    who: &fs_core_door_client::Verified,
) -> (String, String) {
    let row = rig
        .host
        .get("Account", id, who)
        .await
        .expect("the holder sees it");
    let at = |name: &str| {
        row.values
            .iter()
            .find(|(n, _)| n == name)
            .map_or_else(String::new, |(_, v)| v.clone())
    };
    (at("status"), at("credential"))
}

#[tokio::test]
async fn a_way_that_needs_a_credential_links_only_with_one() {
    let rig = Rig::open(&rig_sheet("link-credential"), 1_000_000, T0)
        .await
        .unwrap();
    let owner = me(1);
    let grant = owner.write().unwrap();
    let made = create_account(&rig.host, &rig.key, &args(&BOT), &grant, T0 + 1)
        .await
        .unwrap();
    let refused = link_account(&rig.host, &rig.key, made.id, &[], &grant, T0 + 2)
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "account-link-credential-missing");
    assert_eq!(
        status_and_credential(&rig, made.id, &owner).await.0,
        "unlinked"
    );
    link_account(
        &rig.host,
        &rig.key,
        made.id,
        &args(&[("credential", "lease-1")]),
        &grant,
        T0 + 3,
    )
    .await
    .unwrap();
    assert_eq!(
        status_and_credential(&rig, made.id, &owner).await,
        ("ready".to_owned(), "lease-1".to_owned())
    );
}

#[tokio::test]
async fn the_way_public_links_without_a_credential_and_takes_none() {
    let rig = Rig::open(&rig_sheet("link-public"), 1_000_000, T0)
        .await
        .unwrap();
    let owner = me(1);
    let grant = owner.write().unwrap();
    let made = create_account(&rig.host, &rig.key, &args(&PUBLIC), &grant, T0 + 1)
        .await
        .unwrap();
    let refused = link_account(
        &rig.host,
        &rig.key,
        made.id,
        &args(&[("credential", "lease-1")]),
        &grant,
        T0 + 2,
    )
    .await
    .unwrap_err();
    assert_eq!(refused.code(), "account-link-credential-not-taken");
    link_account(&rig.host, &rig.key, made.id, &[], &grant, T0 + 3)
        .await
        .unwrap();
    assert_eq!(
        status_and_credential(&rig, made.id, &owner).await.0,
        "ready"
    );
}

#[tokio::test]
async fn only_an_unlinked_account_is_linked_and_a_stranger_sees_nothing() {
    let rig = Rig::open(&rig_sheet("link-state"), 1_000_000, T0)
        .await
        .unwrap();
    let owner = me(1);
    let grant = owner.write().unwrap();
    let made = create_account(&rig.host, &rig.key, &args(&PUBLIC), &grant, T0 + 1)
        .await
        .unwrap();
    let stranger = me(2);
    let their_grant = stranger.write().unwrap();
    let unseen = link_account(&rig.host, &rig.key, made.id, &[], &their_grant, T0 + 2)
        .await
        .unwrap_err();
    assert_eq!(unseen.code(), "record-unseen");
    link_account(&rig.host, &rig.key, made.id, &[], &grant, T0 + 3)
        .await
        .unwrap();
    let again = link_account(&rig.host, &rig.key, made.id, &[], &grant, T0 + 4)
        .await
        .unwrap_err();
    assert_eq!(again.code(), "account-link-not-unlinked");
}

#[tokio::test]
async fn a_refused_argument_writes_nothing() {
    let rig = Rig::open(&rig_sheet("link-arguments"), 1_000_000, T0)
        .await
        .unwrap();
    let owner = me(1);
    let grant = owner.write().unwrap();
    let made = create_account(&rig.host, &rig.key, &args(&BOT), &grant, T0 + 1)
        .await
        .unwrap();
    for (given, word) in [
        (
            args(&[("status", "ready")]),
            "account-link-argument-unknown",
        ),
        (
            args(&[("credential", "a"), ("credential", "b")]),
            "account-link-argument-twice",
        ),
        (args(&[("credential", "")]), "account-link-credential"),
        (
            args(&[("credential", "bad\ntext")]),
            "account-link-credential",
        ),
    ] {
        let refused = link_account(&rig.host, &rig.key, made.id, &given, &grant, T0 + 2)
            .await
            .unwrap_err();
        assert_eq!(refused.code(), word);
    }
    assert_eq!(
        status_and_credential(&rig, made.id, &owner).await.0,
        "unlinked"
    );
}
