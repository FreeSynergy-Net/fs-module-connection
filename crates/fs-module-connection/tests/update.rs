//! The native word `account.update` on the real host of the object kit: service, endpoint and way change only through it, with the checks
//! of the create word, and every change returns the account to `unlinked`.

mod common;

use common::{GOOD, T0, args, rig_sheet};
use fs_core_contract::Acting;
use fs_module_connection::{create_account, update_account};
use fs_object_kit::{Rig, call, me};

fn value<'a>(values: &'a [(String, String)], name: &str) -> &'a str {
    values
        .iter()
        .find(|(n, _)| n == name)
        .map_or("", |(_, v)| v.as_str())
}

#[tokio::test]
async fn a_generic_update_of_the_endpoint_is_refused() {
    let rig = Rig::open(&rig_sheet("update-generic"), 1_000_000, T0)
        .await
        .expect("the sheet loads");
    let owner = me(1);
    let grant = owner.write().expect("a person's own hand");
    let made = create_account(&rig.host, &rig.key, &args(&GOOD), &grant, T0 + 1)
        .await
        .expect("created");
    for column in ["endpoint", "way", "service", "credential"] {
        let refused = rig
            .host
            .update(
                "Account",
                made.id,
                made.revision,
                &[(
                    column.to_owned(),
                    "https://elsewhere.example.org".to_owned(),
                )],
                &grant,
                T0 + 2,
            )
            .await
            .expect_err("a generic update may not write this column");
        assert!(
            ["field-read-only", "word-not-offered"].contains(&refused.code()),
            "{column}: {}",
            refused.code()
        );
    }
}

#[tokio::test]
async fn an_update_with_a_bad_endpoint_or_way_is_refused_and_writes_nothing() {
    let rig = Rig::open(&rig_sheet("update-bad"), 1_000_000, T0)
        .await
        .expect("the sheet loads");
    let owner = me(1);
    let grant = owner.write().expect("a person's own hand");
    let made = create_account(&rig.host, &rig.key, &args(&GOOD), &grant, T0 + 1)
        .await
        .expect("created");
    for (pairs, word) in [
        (
            vec![("endpoint", "http://matrix.example.org")],
            "account-create-endpoint",
        ),
        (vec![("way", "no-such-way")], "account-create-way"),
        (
            vec![("holder", "someone")],
            "account-create-argument-unknown",
        ),
        (vec![], "account-create-argument-missing"),
    ] {
        let refused = update_account(
            &rig.host,
            &rig.key,
            made.id,
            made.revision,
            &args(&pairs),
            &grant,
            T0 + 2,
        )
        .await
        .expect_err("refused");
        assert_eq!(refused.code(), word);
    }
    let row = rig
        .host
        .get("Account", made.id, &owner)
        .await
        .expect("seen");
    assert_eq!(row.revision, made.revision, "nothing was written");
    assert_eq!(value(&row.values, "endpoint"), "https://matrix.example.org");
}

#[tokio::test]
async fn a_valid_change_moves_a_ready_account_back_to_unlinked() {
    let rig = Rig::open(&rig_sheet("update-valid"), 1_000_000, T0)
        .await
        .expect("the sheet loads");
    let owner = me(1);
    let grant = owner.write().expect("a person's own hand");
    let made = create_account(&rig.host, &rig.key, &args(&GOOD), &grant, T0 + 1)
        .await
        .expect("created");
    // The module's own write makes the account ready (a later card: the word that leaves `unlinked`).
    let ready = rig
        .host
        .module_write_update(
            "Account",
            made.id,
            &rig.key,
            made.revision,
            &args(&[("status", "ready")]),
            &grant,
            T0 + 2,
        )
        .await
        .expect("ready");
    let changed = update_account(
        &rig.host,
        &rig.key,
        made.id,
        ready.revision,
        &args(&[("endpoint", "https://Other.Example.org:443/api")]),
        &grant,
        T0 + 3,
    )
    .await
    .expect("a valid change is written");
    let row = rig
        .host
        .get("Account", made.id, &owner)
        .await
        .expect("seen");
    assert_eq!(row.revision, changed.revision);
    assert_eq!(value(&row.values, "status"), "unlinked");
    assert_eq!(
        value(&row.values, "endpoint"),
        "https://other.example.org/api"
    );
}

#[tokio::test]
async fn the_way_public_is_refused_while_a_credential_is_stored() {
    let rig = Rig::open(&rig_sheet("update-public"), 1_000_000, T0)
        .await
        .expect("the sheet loads");
    let owner = me(1);
    let grant = owner.write().expect("a person's own hand");
    let made = create_account(&rig.host, &rig.key, &args(&GOOD), &grant, T0 + 1)
        .await
        .expect("created");
    // A credential reference is written by the module's own word (a later card); the rig writes it as the module.
    let with_credential = rig
        .host
        .module_write_update(
            "Account",
            made.id,
            &rig.key,
            made.revision,
            &args(&[("credential", "my-secret-ref"), ("status", "ready")]),
            &grant,
            T0 + 2,
        )
        .await
        .expect("credential written");
    let refused = update_account(
        &rig.host,
        &rig.key,
        made.id,
        with_credential.revision,
        &args(&[("way", "public")]),
        &grant,
        T0 + 3,
    )
    .await
    .expect_err("a way without a credential is refused while one is stored");
    assert_eq!(refused.code(), "account-update-credential-stored");
    let row = rig
        .host
        .get("Account", made.id, &owner)
        .await
        .expect("seen");
    assert_eq!(
        row.revision, with_credential.revision,
        "nothing was written"
    );
    assert_eq!(value(&row.values, "way"), "bot");
}

#[tokio::test]
async fn an_ai_seat_and_another_holder_cannot_update_the_account() {
    let rig = Rig::open(&rig_sheet("update-seats"), 1_000_000, T0)
        .await
        .expect("the sheet loads");
    let owner = me(1);
    let grant = owner.write().expect("a person's own hand");
    let made = create_account(&rig.host, &rig.key, &args(&GOOD), &grant, T0 + 1)
        .await
        .expect("created");
    let change = args(&[("endpoint", "https://other.example.org")]);
    let ai = call(1, Acting::Ai, None, true);
    let ai_grant = ai.write().expect("a grant");
    let refused = update_account(
        &rig.host,
        &rig.key,
        made.id,
        made.revision,
        &change,
        &ai_grant,
        T0 + 2,
    )
    .await
    .expect_err("an AI seat is refused");
    assert_eq!(refused.code(), "actor-not-a-person");
    let stranger = me(2);
    let stranger_grant = stranger.write().expect("a person's own hand");
    let refused = update_account(
        &rig.host,
        &rig.key,
        made.id,
        made.revision,
        &change,
        &stranger_grant,
        T0 + 2,
    )
    .await
    .expect_err("another holder's account is unseen");
    assert_eq!(
        refused.code(),
        "record-unseen",
        "no oracle: unseen and missing answer alike"
    );
}
