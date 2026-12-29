//! The rig of the account rows: the sheet of the module with the keys the blueprint tool does not know yet, written into a directory of the
//! test, and the arguments of a good account.

use std::path::Path;

pub const T0: i64 = 1_794_823_200_000;

/// The sheet of the module with the two keys the blueprint tool does not know yet (`computed = "actor"` on the holder, `word_written` on
/// the kind) and a stand-in `Person` kind (another module's), written into a directory of the test.
pub fn rig_sheet(test: &str) -> std::path::PathBuf {
    let sheet =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../commands.toml"))
            .expect("the sheet is readable");
    let sheet = sheet
        .replace("\r\n", "\n")
        // The holder is filled by the host with the caller's id (`computed = "actor"`): the sheet gets the key with the native word's head.
        .replace(
            "{ name = \"holder\", basic = \"name\", required = true, read_only = true,",
            "{ name = \"holder\", basic = \"name\", required = true, read_only = true, computed = \"actor\",",
        )
        .replace(
            "names = \"name\"\n",
            "names = \"name\"\nword_written = [\"holder\", \"status\", \"penalised-until\", \"service\", \"endpoint\", \"way\", \"credential\"]\n",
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

pub const GOOD: [(&str, &str); 4] = [
    ("name", "my-matrix"),
    ("service", "matrix"),
    ("endpoint", "https://matrix.example.org"),
    ("way", "bot"),
];
