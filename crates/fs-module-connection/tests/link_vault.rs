//! The vault rows of the native word `account.link`: `ready` is written only when the vault confirms the reference for the holder.

#[allow(
    dead_code,
    reason = "each rows file uses its part of the shared helpers"
)]
mod support;

use fs_module_connection::{Vault, create_account, link_account};
use fs_object_kit::{Rig, me};
use support::{BOT, Confirms, Holds, T0, args, rig_sheet, status_and_credential};

#[tokio::test]
async fn ready_is_written_only_when_the_vault_confirms_the_lease_for_this_holder() {
    let rig = Rig::open(&rig_sheet("link-vault"), 1_000_000, T0)
        .await
        .unwrap();
    let owner = me(1);
    let vault = Confirms::only("lease-1");
    let grant = owner.write().unwrap();
    let made = create_account(&rig.host, &rig.key, &args(&BOT), &grant, T0 + 1)
        .await
        .unwrap();
    let unknown = link_account(
        &rig.host,
        &rig.key,
        &vault,
        made.id,
        &args(&[("credential", "lease-9")]),
        &grant,
        T0 + 2,
    )
    .await
    .unwrap_err();
    assert_eq!(unknown.code(), "account-link-credential-unconfirmed");
    assert_eq!(
        status_and_credential(&rig, made.id, &owner).await,
        ("unlinked".to_owned(), String::new())
    );
    link_account(
        &rig.host,
        &rig.key,
        &vault,
        made.id,
        &args(&[("credential", "lease-1")]),
        &grant,
        T0 + 3,
    )
    .await
    .unwrap();
    let row = rig.host.get("Account", made.id, &owner).await.unwrap();
    let holder = row
        .values
        .iter()
        .find(|(n, _)| n == "holder")
        .map(|(_, v)| v.clone())
        .unwrap();
    assert_ne!(holder, "");
    assert!(
        vault
            .asked_for
            .lock()
            .unwrap()
            .iter()
            .all(|asked| *asked == holder),
        "the vault is asked for the holder of the record"
    );
}

#[tokio::test]
async fn another_holders_reference_an_expired_lease_and_an_unknown_one_each_refuse_and_write_nothing()
 {
    let rig = Rig::open(&rig_sheet("link-refused"), 1_000_000, T0)
        .await
        .unwrap();
    let owner = me(1);
    let grant = owner.write().unwrap();
    let made = create_account(&rig.host, &rig.key, &args(&BOT), &grant, T0 + 1)
        .await
        .unwrap();
    let given = args(&[("credential", "lease-1")]);
    let others: [(&str, Box<dyn Vault>); 3] = [
        (
            "another holder's reference",
            Box::new(Holds {
                lease: "lease-1",
                holder: "someone-else",
            }),
        ),
        (
            "an expired lease",
            Box::new(Holds {
                lease: "lease-0",
                holder: "nobody",
            }),
        ),
        ("an unknown lease", Box::new(Confirms::only("lease-9"))),
    ];
    for (what, vault) in &others {
        let refused = link_account(
            &rig.host,
            &rig.key,
            vault.as_ref(),
            made.id,
            &given,
            &grant,
            T0 + 2,
        )
        .await
        .unwrap_err();
        assert_eq!(
            refused.code(),
            "account-link-credential-unconfirmed",
            "{what}"
        );
    }
    assert_eq!(
        status_and_credential(&rig, made.id, &owner).await,
        ("unlinked".to_owned(), String::new())
    );
}
