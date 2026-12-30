//! Pattern: Specification (the floors of the lists: the shape of an accepted signer workflow, a name pinned once, no empty field; the readers of the data files only call these, they decide nothing).
//!
//! A list that breaks a floor makes the whole run red (no file is written), and an empty list opens nothing: no accepted workflow means no signer is accepted, no pin means a security name is refused.

use std::collections::BTreeSet;

use crate::release::{ListedVersion, Lists, PinnedOwner, Signer, Transfer};

/// A release workflow of one of our repos at one commit (tag and the sha it points to) that may sign `.crate` attestations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcceptedWorkflow {
    /// The repo that holds the workflow (`<org>/<name>`).
    pub repo: String,
    /// The path of the workflow file in that repo (`.github/workflows/<name>.yml`).
    pub path: String,
    /// The release tag, or empty when the callers pin the workflow by its commit only.
    pub tag: String,
    /// The 40-hex sha of the commit it points to (the accepted signer ref).
    pub sha: String,
}

fn plain(part: &str) -> bool {
    !part.is_empty()
        && part
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        && part != "."
        && part != ".."
}

/// `.github/workflows/<file>.yml` or `.yaml`: one plain file name directly in the workflows folder.
fn workflow_path(path: &str) -> bool {
    path.strip_prefix(".github/workflows/").is_some_and(|file| {
        let name = std::path::Path::new(file);
        let yaml = name
            .extension()
            .is_some_and(|ext| ext == "yml" || ext == "yaml");
        // a file with a stem that is not hidden: `.yml` alone is no workflow
        let stem = name
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(|stem| !stem.is_empty() && !stem.starts_with('.'));
        plain(file) && yaml && stem
    })
}

impl AcceptedWorkflow {
    /// The workflow with its floors: the repo is `<org>/<one plain name>` (the org is an input and never empty), the path is one plain
    /// `.yml` or `.yaml` file directly in `.github/workflows`, the sha is 40 hex digits (kept in lower case).
    ///
    /// # Errors
    /// The floor that fails, in words.
    pub fn new(org: &str, repo: &str, path: &str, tag: &str, sha: &str) -> Result<Self, String> {
        let label = if tag.is_empty() { sha } else { tag };
        if org.is_empty()
            || !repo
                .split_once('/')
                .is_some_and(|(o, n)| o == org && plain(n))
        {
            return Err(format!("{label}: the repo must be {org}/<name>"));
        }
        if !workflow_path(path) {
            return Err(format!(
                "{label}: the path must be .github/workflows/<file>.yml or .yaml"
            ));
        }
        if sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("{label}: the sha must be 40 hex digits"));
        }
        Ok(Self {
            repo: repo.to_string(),
            path: path.to_string(),
            tag: tag.to_string(),
            sha: sha.to_ascii_lowercase(),
        })
    }

    /// The workflow as `gh attestation verify --signer-workflow` and the signer URI name it: `<repo>/<path>`.
    #[must_use]
    pub fn workflow(&self) -> String {
        format!("{}/{}", self.repo, self.path)
    }
}

impl PinnedOwner {
    /// A pin: both parts are named.
    ///
    /// # Errors
    /// A part is empty.
    pub fn new(name: &str, repo: &str) -> Result<Self, String> {
        if name.is_empty() || repo.is_empty() {
            return Err("a pin names a crate and a repo".into());
        }
        Ok(Self {
            name: name.to_string(),
            repo: repo.to_string(),
        })
    }
}

impl Transfer {
    /// A transfer: every part is named.
    ///
    /// # Errors
    /// A part is empty.
    pub fn new(name: &str, from: &str, to: &str, from_version: &str) -> Result<Self, String> {
        if [name, from, to, from_version].iter().any(|p| p.is_empty()) {
            return Err(format!(
                "{name}: a transfer names the crate, both repos and a version"
            ));
        }
        Ok(Self {
            name: name.to_string(),
            from: from.to_string(),
            to: to.to_string(),
            from_version: from_version.to_string(),
        })
    }
}

impl ListedVersion {
    /// A listed version (a yank or a skip): crate, version and the reason are named.
    ///
    /// # Errors
    /// A part is empty.
    pub fn new(name: &str, version: &str, reason: &str) -> Result<Self, String> {
        if [name, version, reason].iter().any(|p| p.is_empty()) {
            return Err(format!(
                "{name}: a listed version names the crate, the version and the reason"
            ));
        }
        Ok(Self {
            name: name.to_string(),
            version: version.to_string(),
            reason: reason.to_string(),
        })
    }
}

impl Lists {
    /// The floors of the lists, run by `generate` before anything else: every entry has the shape its constructor demands (a value built as a
    /// literal gets no way round), a name is pinned once, an accepted (repo, path, sha) stands once.
    ///
    /// # Errors
    /// The first floor that fails, in words.
    pub fn check(&self) -> Result<(), String> {
        let mut triples = BTreeSet::new();
        for w in &self.accepted {
            AcceptedWorkflow::new(&self.signer_org, &w.repo, &w.path, &w.tag, &w.sha)?;
            if !triples.insert((&w.repo, &w.path, w.sha.to_ascii_lowercase())) {
                return Err(format!(
                    "{}: the repo, path and sha are listed twice",
                    w.sha
                ));
            }
        }
        let mut names = BTreeSet::new();
        for p in &self.pinned {
            PinnedOwner::new(&p.name, &p.repo)?;
            if !names.insert(&p.name) {
                return Err(format!("{}: pinned twice", p.name));
            }
        }
        for t in &self.transfers {
            Transfer::new(&t.name, &t.from, &t.to, &t.from_version)?;
        }
        for v in self.yanks.iter().chain(&self.skips) {
            ListedVersion::new(&v.name, &v.version, &v.reason)?;
        }
        Ok(())
    }

    /// The accepted commit (the list's own lower-case sha) when the signer an attestation names is one of the accepted workflows at exactly
    /// that commit; `None` otherwise. An empty list accepts nobody.
    #[must_use]
    pub fn accepted_commit(&self, signer: &Signer) -> Option<&str> {
        self.accepted
            .iter()
            .find(|w| w.workflow() == signer.workflow && w.sha.eq_ignore_ascii_case(&signer.commit))
            .map(|w| w.sha.as_str())
    }
}
