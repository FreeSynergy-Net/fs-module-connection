//! The parts the rows of the native words share: the rig sheet and the argument helper.

use std::path::Path;
use std::sync::Mutex;

use fs_connection_contract::LeaseRef;
use fs_module_connection::Vault;
use fs_object_kit::Rig;

/// The sheet of the module with the two keys the blueprint tool does not know yet (`computed = "actor"` on the holder, `word_written` on
/// the kind) and a stand-in `Person` kind (another module's), written into a directory of the test.
pub fn rig_sheet(test: &str) -> std::path::PathBuf {
    let sheet =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../commands.toml"))
            .expect("the sheet is readable");
    // The host of this head holds no basic type `key` (the sheet uses it for name, service and way): the rig reads them as text.
    let sheet = sheet
        .replace("\r\n", "\n")
        .replace("basic = \"key\"", "basic = \"text\"")
        // The rig holds no base kind `Object` (the host of this head answers `parent-unknown`): the kind stands alone here.
        .replace("extends = [\"Object\"]\n", "")
        .replace(
            "{ name = \"holder\", basic = \"reference\", target = \"Person\", required = true, read_only = true,",
            "{ name = \"holder\", basic = \"text\", required = true, read_only = true, computed = \"actor\",",
        )
        .replace(
            "{ name = \"credential\", basic = \"text\", label",
            "{ name = \"credential\", basic = \"text\", read_only = true, label",
        )
        .replace(
            "names = \"name\"\n",
            "names = \"name\"\nword_written = [\"holder\", \"status\", \"penalised-until\", \"credential\"]\n",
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

pub fn args(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()))
        .collect()
}

/// A vault that confirms one lease for the holders it is told about, and remembers which holder it was asked for.
pub struct Confirms {
    pub lease: &'static str,
    pub asked_for: Mutex<Vec<String>>,
}

impl Confirms {
    pub fn only(lease: &'static str) -> Self {
        Self {
            lease,
            asked_for: Mutex::new(Vec::new()),
        }
    }
}

/// A vault that holds one lease for ONE holder only (another person's reference), or none at all (an expired lease).
pub struct Holds {
    pub lease: &'static str,
    pub holder: &'static str,
}

impl Vault for Holds {
    fn resolves(&self, lease: &LeaseRef, holder: &str) -> bool {
        lease.as_str() == self.lease && holder == self.holder
    }
}

impl Vault for Confirms {
    fn resolves(&self, lease: &LeaseRef, holder: &str) -> bool {
        self.asked_for.lock().unwrap().push(holder.to_owned());
        lease.as_str() == self.lease
    }
}

pub const BOT: [(&str, &str); 4] = [
    ("name", "my-matrix"),
    ("service", "matrix"),
    ("endpoint", "https://matrix.example.org"),
    ("way", "bot"),
];

pub const PUBLIC: [(&str, &str); 4] = [
    ("name", "my-source"),
    ("service", "matrix"),
    ("endpoint", "https://source.example.org"),
    ("way", "public"),
];

pub async fn status_and_credential(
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

/// The clock of the rows (milliseconds).
pub const T0: i64 = 1_794_823_200_000;
