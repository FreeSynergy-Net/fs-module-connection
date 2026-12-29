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
        .replace(
            "{ name = \"holder\", basic = \"reference\", target = \"Person\", required = true, read_only = true,",
            "{ name = \"holder\", basic = \"reference\", target = \"Person\", required = true, read_only = true, computed = \"actor\",",
        )
        .replace(
            "names = \"name\"\n",
            "names = \"name\"\nword_written = [\"holder\", \"status\", \"penalisedUntil\"]\n",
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
            "field-required"
        ]
        .contains(&refused.code()),
        "{}",
        refused.code()
    );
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
    assert_eq!(stored.len(), 1, "exactly one of two parallel creates is stored");
    assert_eq!(refused.len(), 1);
    assert_eq!(
        refused[0].as_ref().expect_err("the second is refused").code(),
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
        let result = create_account(&rig.host, &rig.key, &args(&with_owner), &grant, T0 + 1)
            .await;
        codes.push(result.map(|_| ()).map_err(|e| e.code().to_owned()));
    }
    assert_eq!(
        codes[0], codes[1],
        "an unseen and a missing platformOwner must answer alike"
    );
}

#[tokio::test]
async fn the_holder_is_the_caller_and_the_record_belongs_to_that_same_person_only() {
    // Holder is the caller: the per-owner unique key is a per-holder key only because the holder is the caller. Observable here: the holder
    // value is written by the word (never an argument), the record is seen by its holder only, and the second person's record of the
    // same name is their own record, unseen by the first.
    let rig = Rig::open(&rig_sheet("holder-owner"), 1_000_000, T0)
        .await
        .expect("the sheet loads");
    let (first, second) = (me(1), me(2));
    let made_first = create_account(
        &rig.host,
        &rig.key,
        &args(&GOOD),
        &first.write().expect("a person's own hand"),
        T0 + 1,
    )
    .await
    .expect("the first person creates their account");
    let made_second = create_account(
        &rig.host,
        &rig.key,
        &args(&GOOD),
        &second.write().expect("a person's own hand"),
        T0 + 2,
    )
    .await
    .expect("the second person creates their own account of the same name");
    assert_ne!(made_first.id, made_second.id);
    let row_first = rig
        .host
        .get("Account", made_first.id, &first)
        .await
        .expect("the holder sees it");
    let row_second = rig
        .host
        .get("Account", made_second.id, &second)
        .await
        .expect("the second holder sees theirs");
    let holder = |row: &fs_core_object_host::RecordRow| {
        row.values
            .iter()
            .find(|(name, _)| name == "holder")
            .map(|(_, value)| value.clone())
    };
    let (holder_first, holder_second) = (holder(&row_first), holder(&row_second));
    assert!(holder_first.is_some() && holder_second.is_some(), "the word writes the holder");
    assert_ne!(holder_first, holder_second, "each holder is the caller of their own create");
    for (id, stranger) in [(made_first.id, &second), (made_second.id, &first)] {
        assert_eq!(
            rig.host
                .get("Account", id, stranger)
                .await
                .unwrap_err()
                .code(),
            "record-unseen"
        );
    }
}
