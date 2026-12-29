//! The parts the rows of the native words share: the rig sheet and the argument helper.

use std::path::Path;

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
