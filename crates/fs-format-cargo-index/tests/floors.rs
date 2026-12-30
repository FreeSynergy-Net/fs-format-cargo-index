//! Pattern: Arrange-Act-Assert (floor 6 and the data lists: a security name gets no row until a pin names its repo, and only that repo may carry
//! it; the list files parse strictly and name `changed_by`).

#![allow(dead_code)]

mod support;

use std::collections::BTreeMap;

use fs_format_cargo_index::{
    generate, sha256_hex, Asset, Attestations, Lists, PinnedOwner, Release, Releases, RepoFacts,
    SecurityNames, Signer,
};
use support::{crate_bytes, Folder};

struct World(Vec<Release>);
impl Releases for World {
    fn all(&self) -> Vec<Release> {
        self.0.clone()
    }
}
struct AllValid;
impl Attestations for AllValid {
    fn verified(&self, _: &Release, _: &Asset) -> Result<Signer, String> {
        Ok(support::signer())
    }
}
/// Everything that starts with `fs-secret-` is security-listed, and so is every crate of the repo fs-lib-vault.
struct Secret;
impl SecurityNames for Secret {
    fn lists(&self, name: &str, repo_slug: &str) -> bool {
        name.starts_with("fs-secret-") || repo_slug == "FreeSynergy-Net/fs-lib-vault"
    }
}

fn release(repo: &str, name: &str) -> (World, Folder) {
    let bytes = crate_bytes(name, "0.1.0", "");
    let asset = Asset {
        name: name.into(),
        version: "0.1.0".into(),
        sha256: sha256_hex(&bytes),
        attested_at: 1,
        run_uri: "run/1".into(),
    };
    let facts = RepoFacts {
        slug: repo.into(),
        id: 1,
        fork: false,
        archived: false,
    };
    let world = World(vec![Release {
        repo: facts,
        tag: "v0.1.0".into(),
        tag_commit: "0".repeat(40),
        attested_at: 1,
        assets: vec![asset],
    }]);
    (
        world,
        Folder(BTreeMap::from([(
            (name.to_string(), "0.1.0".to_string()),
            bytes,
        )])),
    )
}

fn red(repo: &str, name: &str, lists: &Lists) -> BTreeMap<String, String> {
    let (world, crates) = release(repo, name);
    generate(&world, &AllValid, &crates, &Secret, lists, &BTreeMap::new()).red
}

#[test]
fn f6a_a_security_name_without_a_pin_gets_no_row() {
    let red = red(
        "FreeSynergy-Net/fs-lib-x",
        "fs-secret-vault",
        &support::lists(),
    );
    assert!(
        red["FreeSynergy-Net/fs-lib-x"]
            .contains("until data/crate-owners-pinned.toml names its repo"),
        "{red:?}"
    );
}

#[test]
fn f6b_a_security_name_pinned_to_another_repo_gets_no_row_and_the_pinned_repo_gets_one() {
    let lists = Lists {
        pinned: vec![PinnedOwner {
            name: "fs-secret-vault".into(),
            repo: "FreeSynergy-Net/fs-lib-vault".into(),
        }],
        ..support::lists()
    };
    assert!(
        red("FreeSynergy-Net/fs-lib-x", "fs-secret-vault", &lists)["FreeSynergy-Net/fs-lib-x"]
            .contains("pinned to")
    );
    assert!(red("FreeSynergy-Net/fs-lib-vault", "fs-secret-vault", &lists).is_empty());
}

#[test]
fn f6e_empty_lists_refuse_and_never_open_anything() {
    let lists = Lists::default();
    assert_eq!(
        (
            lists.pinned.len(),
            lists.allowed_registries.len(),
            lists.own_registries.len(),
            lists.transfers.len(),
            lists.skips.len(),
            lists.imports.len(),
            lists.yanks.len(),
        ),
        (0, 0, 0, 0, 0, 0, 0)
    );
    // a security name by its NAME, and a name that is security-listed only through the REPO that carries it: both are refused without a pin
    for (repo, name) in [
        ("FreeSynergy-Net/fs-lib-x", "fs-secret-vault"),
        ("FreeSynergy-Net/fs-lib-vault", "fs-plain-name"),
    ] {
        let red = red(repo, name, &lists);
        assert!(
            red[repo].contains("until data/crate-owners-pinned.toml names its repo"),
            "{repo} {name}: {red:?}"
        );
    }
}

#[test]
fn f6c_a_name_that_is_not_security_listed_needs_no_pin() {
    assert!(red(
        "FreeSynergy-Net/fs-lib-x",
        "fs-lib-plain",
        &support::lists()
    )
    .is_empty());
}

#[test]
fn f7_the_assets_of_one_release_must_come_from_one_workflow_run() {
    let (mut world, crates) = release("FreeSynergy-Net/fs-lib-x", "fs-lib-plain");
    let mut second = world.0[0].assets[0].clone();
    second.name = "fs-lib-plain2".into();
    second.run_uri = "run/2".into();
    world.0[0].assets.push(second);
    let report = generate(
        &world,
        &AllValid,
        &crates,
        &Secret,
        &support::lists(),
        &BTreeMap::new(),
    );
    assert!(
        report.red["FreeSynergy-Net/fs-lib-x"].contains("different workflow runs"),
        "{:?}",
        report.red
    );
    assert!(report.files.is_empty(), "no row from a mixed release");
}

#[test]
fn f6d_a_crate_with_an_unlisted_name_from_a_listed_repo_needs_a_pin_too() {
    let red = red(
        "FreeSynergy-Net/fs-lib-vault",
        "fs-lib-plain",
        &support::lists(),
    );
    assert!(
        red["FreeSynergy-Net/fs-lib-vault"]
            .contains("until data/crate-owners-pinned.toml names its repo"),
        "{red:?}"
    );
}
