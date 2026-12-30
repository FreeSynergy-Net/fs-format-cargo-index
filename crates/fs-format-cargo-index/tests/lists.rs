//! Pattern: Specification (the floors of the lists, in code: an accepted signer workflow has the shape of our org, one workflow file and a 40-hex
//! commit; a triple and a pinned name stand once; no field is empty; a signer that is not listed gets no row, however lax the verifier is).

#![allow(dead_code)]

mod support;

use std::collections::BTreeMap;

use fs_format_cargo_index::{
    generate, sha256_hex, AcceptedWorkflow, Asset, Attestations, ListedVersion, Lists, PinnedOwner,
    Release, Releases, RepoFacts, SecurityNames, Signer, Transfer,
};
use support::{crate_bytes, Folder, SIGNER_COMMIT, SIGNER_WORKFLOW};

const ORG: &str = "FreeSynergy-Net";
const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const TOOL: &str = "FreeSynergy-Net/fs-tool-release";
const CI: &str = "FreeSynergy-Net/fs-tool-ci";
const RELEASE: &str = ".github/workflows/release.yml";

fn accepted(repo: &str, path: &str, tag: &str, sha: &str) -> Result<AcceptedWorkflow, String> {
    AcceptedWorkflow::new(ORG, repo, path, tag, sha)
}

#[test]
fn l1_an_accepted_workflow_is_strict() {
    let good = accepted(TOOL, RELEASE, "v0.3.0", SHA).expect("good");
    assert_eq!(good.tag, "v0.3.0");
    assert_eq!(good.workflow(), format!("{TOOL}/{RELEASE}"));
    assert!(accepted(TOOL, RELEASE, "v1", "abc").is_err(), "short sha");
    assert!(accepted("", RELEASE, "v1", SHA).is_err(), "no repo");
    assert!(accepted(TOOL, "", "v1", SHA).is_err(), "no path");
    assert!(
        AcceptedWorkflow::new("", TOOL, RELEASE, "v1", SHA).is_err(),
        "no org given: nothing is accepted"
    );
    assert_eq!(
        accepted(TOOL, RELEASE, "v1", &SHA.to_ascii_uppercase())
            .expect("upper case")
            .sha,
        SHA,
        "the sha is kept in lower case"
    );
}

/// The floors in code: the org, the folder and the shape of the names. A row of the data cannot move a signer out of them.
#[test]
fn l1b_the_repo_and_the_path_have_floors_in_code() {
    for (what, repo, path) in [
        ("another org", "evil/fs-tool-ci", RELEASE),
        ("no repo name", "FreeSynergy-Net/", RELEASE),
        ("a nested repo", "FreeSynergy-Net/a/b", RELEASE),
        ("dot dot repo", "FreeSynergy-Net/..", RELEASE),
        ("outside the workflows folder", CI, "scripts/release.yml"),
        ("a sub folder", CI, ".github/workflows/x/release.yml"),
        ("dot dot", CI, ".github/workflows/../release.yml"),
        ("not a workflow file", CI, ".github/workflows/release.sh"),
        ("an empty name", CI, ".github/workflows/.yml"),
    ] {
        assert!(
            accepted(repo, path, "v1", SHA).is_err(),
            "`{what}` was accepted"
        );
    }
    assert!(
        accepted(CI, ".github/workflows/release.yaml", "v1", SHA).is_ok(),
        "the .yaml form"
    );
}

/// A literal that skips the constructor gets no way round: `generate` runs `Lists::check`.
#[test]
fn l1c_the_triple_stands_once_and_a_literal_is_checked_too() {
    let one = accepted(TOOL, RELEASE, "v0.3.0", SHA).expect("one");
    let other_tag = AcceptedWorkflow {
        tag: "v0.4.0".into(),
        ..one.clone()
    };
    let twice = Lists {
        signer_org: ORG.into(),
        accepted: vec![one.clone(), other_tag],
        ..Lists::default()
    };
    assert!(twice.check().is_err(), "a triple twice");
    let other_path = accepted(TOOL, ".github/workflows/_other.yml", "v0.3.0", SHA).expect("path");
    let other_repo = accepted(CI, RELEASE, "v0.3.0", SHA).expect("repo");
    let ok = Lists {
        signer_org: ORG.into(),
        accepted: vec![one.clone(), other_path, other_repo],
        ..Lists::default()
    };
    assert_eq!(ok.check(), Ok(()));
    let outside = Lists {
        signer_org: ORG.into(),
        accepted: vec![AcceptedWorkflow {
            repo: "evil/x".into(),
            ..one
        }],
        ..Lists::default()
    };
    assert!(outside.check().is_err(), "a literal outside the org");
    let no_org = Lists {
        accepted: vec![accepted(TOOL, RELEASE, "v1", SHA).expect("one")],
        ..Lists::default()
    };
    assert!(no_org.check().is_err(), "no org given");
}

#[test]
fn l2_pins_transfers_and_listed_versions_are_strict() {
    assert!(PinnedOwner::new("a", "o/r").is_ok());
    assert!(PinnedOwner::new("", "o/r").is_err());
    assert!(PinnedOwner::new("a", "").is_err());
    let twice = Lists {
        pinned: vec![
            PinnedOwner::new("a", "o/r").expect("pin"),
            PinnedOwner::new("a", "o/s").expect("pin"),
        ],
        ..Lists::default()
    };
    assert!(twice.check().is_err(), "pinned twice");
    assert_eq!(
        Transfer::new("a", "o/r", "o/s", "0.2.0")
            .expect("transfer")
            .to,
        "o/s"
    );
    assert!(
        Transfer::new("a", "o/r", "", "0.2.0").is_err(),
        "a missing part"
    );
    assert_eq!(
        ListedVersion::new("a", "1.0.0", "r").expect("skip").version,
        "1.0.0"
    );
    assert!(ListedVersion::new("a", "1.0.0", "").is_err(), "no reason");
    let literal = Lists {
        skips: vec![ListedVersion {
            name: "a".into(),
            version: String::new(),
            reason: "r".into(),
        }],
        ..Lists::default()
    };
    assert!(literal.check().is_err(), "a literal without a version");
}

struct World(Vec<Release>);
impl Releases for World {
    fn all(&self) -> Vec<Release> {
        self.0.clone()
    }
}
/// A verifier that is too lax: it says "valid" for any asset and names the signer it was given.
struct Lax(Signer);
impl Attestations for Lax {
    fn verified(&self, _: &Release, _: &Asset) -> Result<Signer, String> {
        Ok(self.0.clone())
    }
}
struct NoSecurity;
impl SecurityNames for NoSecurity {
    fn lists(&self, _: &str, _: &str) -> bool {
        false
    }
}

fn run(signer: Signer, lists: &Lists) -> fs_format_cargo_index::Report {
    let bytes = crate_bytes("fs-lib-a", "0.1.0", "");
    let world = World(vec![Release {
        repo: RepoFacts {
            slug: "FreeSynergy-Net/fs-lib-a".into(),
            id: 1,
            fork: false,
            archived: false,
        },
        tag: "v0.1.0".into(),
        tag_commit: "0".repeat(40),
        attested_at: 1,
        assets: vec![Asset {
            name: "fs-lib-a".into(),
            version: "0.1.0".into(),
            sha256: sha256_hex(&bytes),
            attested_at: 1,
            run_uri: "run/1".into(),
        }],
    }]);
    let crates = Folder(BTreeMap::from([(
        ("fs-lib-a".to_string(), "0.1.0".to_string()),
        bytes,
    )]));
    generate(
        &world,
        &Lax(signer),
        &crates,
        &NoSecurity,
        lists,
        &BTreeMap::new(),
    )
}

/// K1: the generator compares the signer the verifier names with the accepted list itself.
#[test]
fn l3_a_signer_that_is_not_accepted_gets_no_row_however_lax_the_verifier_is() {
    let good = Signer {
        workflow: SIGNER_WORKFLOW.into(),
        commit: SIGNER_COMMIT.into(),
    };
    let report = run(good.clone(), &support::lists());
    assert_eq!(report.red, BTreeMap::new());
    assert_eq!(report.files.len(), 1);
    for (what, signer) in [
        (
            "another commit",
            Signer {
                commit: SHA.into(),
                ..good.clone()
            },
        ),
        (
            "another workflow file",
            Signer {
                workflow: format!("{TOOL}/.github/workflows/other.yml"),
                ..good.clone()
            },
        ),
        (
            "another repo",
            Signer {
                workflow: format!("{CI}/{RELEASE}"),
                ..good.clone()
            },
        ),
    ] {
        let report = run(signer, &support::lists());
        assert!(report.files.is_empty(), "{what}: {report:?}");
        assert!(
            report.red["FreeSynergy-Net/fs-lib-a"].contains("not an accepted release workflow"),
            "{what}: {:?}",
            report.red
        );
    }
}

/// An empty accepted list accepts nobody, and a list that breaks a floor writes nothing at all.
#[test]
fn l4_no_accepted_workflow_means_no_signer_and_a_broken_list_means_no_file() {
    let good = Signer {
        workflow: SIGNER_WORKFLOW.into(),
        commit: SIGNER_COMMIT.into(),
    };
    let none = run(good.clone(), &Lists::default());
    assert!(none.files.is_empty(), "{none:?}");
    assert!(none.red["FreeSynergy-Net/fs-lib-a"].contains("not an accepted release workflow"));
    let broken = Lists {
        pinned: vec![
            PinnedOwner::new("a", "o/r").expect("pin"),
            PinnedOwner::new("a", "o/s").expect("pin"),
        ],
        ..support::lists()
    };
    let report = run(good, &broken);
    assert!(report.files.is_empty(), "{report:?}");
    assert!(report.red["(lists)"].contains("pinned twice"), "{report:?}");
}

/// The commit that goes into the provenance is the list's own lower-case sha, not the spelling the verifier gave (the class file wants lower case).
#[test]
fn l5_the_provenance_holds_the_accepted_lower_case_commit() {
    let upper = Signer {
        workflow: SIGNER_WORKFLOW.into(),
        commit: SIGNER_COMMIT.to_ascii_uppercase().replace('5', "A"),
    };
    let mut lists = support::lists();
    lists.accepted[0].sha = "a".repeat(40);
    let report = run(upper, &lists);
    assert_eq!(report.red, BTreeMap::new());
    let class = report.classes.values().next().expect("a class");
    assert_eq!(
        *class,
        fs_format_cargo_index::Class::Attested {
            repository: "FreeSynergy-Net/fs-lib-a".into(),
            tag: "v0.1.0".into(),
            signer_commit: "a".repeat(40),
        }
    );
}
