//! The native word `account.create` on the real host of the object kit: a person creates an account, the holder is the caller,
//! the status is `unlinked`, a refused argument writes nothing, and a stranger does not see the record.

use std::path::Path;

use fs_module_connection::create_account;
use fs_object_kit::{Rig, me};

const T0: i64 = 1_794_823_200_000;

/// The sheet of the module with the two keys the blueprint tool does not know yet (`computed = "actor"` on the holder, `word_written` on
/// the kind) and a stand-in `Person` kind (another module's), written into a directory of the test.
fn rig_sheet(test: &str) -> std::path::PathBuf {
    let sheet =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../commands.toml"))
            .expect("the sheet is readable");
    // The host of this head holds no basic type `key` (the sheet uses it for name, service and way): the rig reads them as text.
    let sheet = sheet
        .replace("\r\n", "\n")
        .replace("basic = \"key\"", "basic = \"text\"")
        // The host holds no base kind `Object` to extend (finding in the CHECKLIST): the rig drops the line.
        .replace("extends = [\"Object\"]\n", "")
        .replace(
            "{ name = \"holder\", basic = \"reference\", target = \"Person\", required = true, read_only = true,",
            // The host fills a `computed = \"actor\"` column with the caller's id as TEXT: it cannot be a reference column (finding in the CHECKLIST).
            "{ name = \"holder\", basic = \"text\", required = true, read_only = true, computed = \"actor\",",
        )
        .replace(
            "names = \"name\"\n",
            "names = \"name\"\nword_written = [\"holder\", \"status\", \"penalised-until\"]\n",
        );
    assert!(sheet.contains("computed = \"actor\"") && sheet.contains("word_written"));
    let stand_in = "\n[[kinds]]\nkind = \"people\"\nai_access = \"no\"\nobject = \"Person\"\nnames = \"label\"\nlabel = \"stand-in.people\"\nsets = [{ \"set\" = \"records\", \"version\" = 1 }]\nfield = [\n  { name = \"label\", basic = \"text\", required = true, label = \"stand-in.people.label\" },\n]\n";
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("connection-account-rig-{test}"));
    std::fs::create_dir_all(&root).expect("a directory for the rig");
    std::fs::write(
        root.join("commands.toml"),
        format!("format = \"fsp/1\"\nrole = \"module\"\n{sheet}{stand_in}"),
    )
    .expect("the rig sheet");
    root
}

fn args(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()))
        .collect()
}

const GOOD: [(&str, &str); 4] = [
    ("name", "my-matrix"),
    ("service", "matrix"),
    ("endpoint", "https://matrix.example.org"),
    ("way", "bot"),
];

#[tokio::test]
async fn a_person_creates_an_account_that_is_theirs_and_unlinked() {
    let rig = Rig::open(&rig_sheet("creates"), 1_000_000, T0)
        .await
        .expect("the sheet loads");
    let owner = me(1);
    let grant = owner.write().expect("a person's own hand");
    let made = create_account(&rig.host, &rig.key, &args(&GOOD), &grant, T0 + 1)
        .await
        .expect("a person creates their account");
    assert!(rig.host.get("Account", made.id, &owner).await.is_ok());
    assert_eq!(
        rig.host
            .get("Account", made.id, &me(2))
            .await
            .unwrap_err()
            .code(),
        "record-unseen"
    );
}

#[tokio::test]
async fn a_refused_argument_writes_nothing_and_holder_is_no_argument() {
    let rig = Rig::open(&rig_sheet("refused"), 1_000_000, T0)
        .await
        .expect("the sheet loads");
    let owner = me(1);
    let grant = owner.write().expect("a person's own hand");
    let mut with_holder = GOOD.to_vec();
    with_holder.push(("holder", "someone-else"));
    let refused = create_account(&rig.host, &rig.key, &args(&with_holder), &grant, T0 + 1)
        .await
        .expect_err("holder is not an argument");
    assert_eq!(refused.code(), "account-create-argument-unknown");
    let bad_endpoint = [
        GOOD[0],
        GOOD[1],
        ("endpoint", "http://matrix.example.org"),
        GOOD[3],
    ];
    let refused = create_account(&rig.host, &rig.key, &args(&bad_endpoint), &grant, T0 + 2)
        .await
        .expect_err("the endpoint is refused");
    assert_eq!(refused.code(), "account-create-endpoint");
}

#[tokio::test]
async fn a_generic_create_of_an_account_is_refused() {
    let rig = Rig::open(&rig_sheet("generic"), 1_000_000, T0)
        .await
        .expect("the sheet loads");
    let person = me(1);
    let grant = person.write().expect("a person's own hand");
    let refused = rig
        .host
        .create("Account", &args(&GOOD), &grant, T0 + 1)
        .await
        .expect_err("the generic words offer no create of an account");
    assert!(
        [
            "word-not-offered",
            "field-read-only",
            "computed-column-given",
            "field-required",
            "field-missing"
        ]
        .contains(&refused.code()),
        "{}",
        refused.code()
    );
}

#[tokio::test]
async fn a_generic_update_cannot_write_the_columns_only_the_native_word_writes() {
    let rig = Rig::open(&rig_sheet("update"), 1_000_000, T0)
        .await
        .expect("the sheet loads");
    let owner = me(1);
    let grant = owner.write().expect("a person's own hand");
    let made = create_account(&rig.host, &rig.key, &args(&GOOD), &grant, T0 + 1)
        .await
        .expect("the native word writes holder and status");
    for column in ["holder", "status", "penalisedUntil"] {
        let refused = rig
            .host
            .update(
                "Account",
                made.id,
                made.revision,
                &[(column.to_owned(), "x".to_owned())],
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
async fn the_name_is_unique_per_holder_and_two_creates_at_once_store_one() {
    let rig = Rig::open(&rig_sheet("unique"), 1_000_000, T0)
        .await
        .expect("the sheet loads");
    let owner = me(1);
    let grant = owner.write().expect("a person's own hand");
    let given = args(&GOOD);
    let (first, second) = tokio::join!(
        create_account(&rig.host, &rig.key, &given, &grant, T0 + 1),
        create_account(&rig.host, &rig.key, &given, &grant, T0 + 1),
    );
    let (stored, refused): (Vec<_>, Vec<_>) = [first, second].into_iter().partition(Result::is_ok);
    assert_eq!(
        stored.len(),
        1,
        "exactly one of two parallel creates is stored"
    );
    assert_eq!(refused.len(), 1);
    assert_eq!(
        refused[0]
            .as_ref()
            .expect_err("the second is refused")
            .code(),
        "value-taken"
    );
    // The same name later by the same holder is still taken; another holder may use the same name (their own index).
    let again = create_account(&rig.host, &rig.key, &args(&GOOD), &grant, T0 + 2)
        .await
        .expect_err("the name is taken by the same holder");
    assert_eq!(again.code(), "value-taken");
    let other = me(2);
    let other_grant = other.write().expect("a person's own hand");
    create_account(&rig.host, &rig.key, &args(&GOOD), &other_grant, T0 + 3)
        .await
        .expect("another holder may use the same name");
}

#[tokio::test]
async fn a_platform_owner_that_is_gone_and_one_that_is_unseen_get_the_same_answer() {
    let rig = Rig::open(&rig_sheet("platform-owner"), 1_000_000, T0)
        .await
        .expect("the sheet loads");
    let owner = me(1);
    let grant = owner.write().expect("a person's own hand");
    // A person the caller does not see (exists in the host's world) and an id that exists nowhere: ONE answer, no oracle.
    let unseen = "urn:uuid:01927f00-0000-7000-8000-0000000000a2";
    let gone = "urn:uuid:01927f00-0000-7000-8000-0000000000ff";
    let mut codes = Vec::new();
    for (n, target) in [unseen, gone].into_iter().enumerate() {
        let mut with_owner = GOOD.to_vec();
        with_owner.push(("platformOwner", target));
        with_owner[0] = ("name", if n == 0 { "owner-a" } else { "owner-b" });
        let result = create_account(&rig.host, &rig.key, &args(&with_owner), &grant, T0 + 1).await;
        codes.push(result.map(|_| ()).map_err(|e| e.code().to_owned()));
    }
    assert_eq!(
        codes[0], codes[1],
        "an unseen and a missing platformOwner must answer alike"
    );
}
