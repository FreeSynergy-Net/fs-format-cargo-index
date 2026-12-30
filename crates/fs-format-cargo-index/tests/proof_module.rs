//! Pattern: Arrange-Act-Assert (the proof module of the new release tool, `fs-object-commit-id`: one release in, the index files of a TEST index
//! folder out; the same release twice gives byte-equal files, the files read back from the folder are exactly the files written).

#![allow(dead_code)]

mod support;

use std::collections::BTreeMap;

use fs_format_cargo_index::{
    generate, path_of, read_index_dir, sha256_hex, Asset, Attestations, Release, Releases,
    RepoFacts, SecurityNames, Signer,
};
use support::{crate_bytes, Folder};

const NAME: &str = "fs-object-commit-id";
const REPO: &str = "FreeSynergy-Net/fs-object-commit-id";

struct World(Vec<Release>);
impl Releases for World {
    fn all(&self) -> Vec<Release> {
        self.0.clone()
    }
}
struct Attested;
impl Attestations for Attested {
    fn verified(&self, _: &Release, _: &Asset) -> Result<Signer, String> {
        Ok(support::signer())
    }
}
struct NoSecurityNames;
impl SecurityNames for NoSecurityNames {
    fn lists(&self, _: &str, _: &str) -> bool {
        false
    }
}

fn release_of(bytes: &[u8]) -> World {
    World(vec![Release {
        repo: RepoFacts {
            slug: REPO.into(),
            id: 7,
            fork: false,
            archived: false,
        },
        tag: "v0.1.0".into(),
        tag_commit: "1".repeat(40),
        attested_at: 1,
        assets: vec![Asset {
            name: NAME.into(),
            version: "0.1.0".into(),
            sha256: sha256_hex(bytes),
            attested_at: 1,
            run_uri: "run/1".into(),
        }],
    }])
}

fn files_of(bytes: &[u8]) -> BTreeMap<String, String> {
    let crates = Folder(BTreeMap::from([(
        (NAME.to_string(), "0.1.0".to_string()),
        bytes.to_vec(),
    )]));
    let report = generate(
        &release_of(bytes),
        &Attested,
        &crates,
        &NoSecurityNames,
        &support::lists(),
        &BTreeMap::new(),
    );
    assert_eq!(report.red, BTreeMap::new(), "no repo is red");
    report.files
}

#[test]
fn a_release_of_the_proof_module_becomes_exactly_one_index_file_and_the_same_release_twice_is_byte_equal(
) {
    let bytes = crate_bytes(NAME, "0.1.0", "");
    let first = files_of(&bytes);
    assert_eq!(first.keys().collect::<Vec<_>>(), [&path_of(NAME)]);
    assert!(first[&path_of(NAME)].contains(&format!("\"cksum\":\"{}\"", sha256_hex(&bytes))));
    assert_eq!(first, files_of(&bytes), "same release in, same files out");
}

#[test]
fn the_files_written_to_a_test_index_folder_read_back_as_exactly_the_files() {
    let files = files_of(&crate_bytes(NAME, "0.1.0", ""));
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("proof-module-test-index");
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in &files {
        let target = dir.join(path);
        std::fs::create_dir_all(target.parent().expect("parent")).expect("mkdir");
        std::fs::write(&target, text).expect("write");
    }
    assert_eq!(read_index_dir(&dir).expect("reads"), files);
}
