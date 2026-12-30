//! Pattern: Derived view (read model) - the releases of the source repos are the only truth; the index is a stateless projection of them.
//!
//! Every function is PURE: the side effects (the GitHub API, the downloads, `gh attestation verify`) sit behind the traits [`Releases`],
//! [`Attestations`] and [`CrateFiles`], so the generator is tested with fixtures. The floors of CUT-release-lines section 17.2 are code here,
//! never data; the data lists ([`Lists`]) only say what the floors let them say.
//! STATE (R2 step 1, head (b)): the import path ([`generate_imports`]) and [`compare`] are real; the attested path ([`generate`]) builds rows
//! from the asset facts only (its `.crate` bytes and the `gh` objects come in step 2); nothing is wired into a command and nothing deploys.

mod accepted;
mod class;
mod combine;
mod compare;
mod crate_dir;
mod gaps;
mod generate;
mod import;
mod manifest;
mod prune;
mod release;
mod row;

pub use accepted::AcceptedWorkflow;
pub use class::{class_file, import_triples, Class};
pub use combine::combine;
pub use compare::{compare, compare_expecting, compare_pruned, Comparison, Expected};
pub use crate_dir::{read_index_dir, CrateDir};
pub use gaps::version_gaps;
pub use generate::{generate, Report};
pub use import::{generate_imports, CrateFiles, ImportReport, ImportRow};
pub use manifest::{row_from_crate, same_registry, sha256_hex};
pub use prune::{prune, Locked};
pub use release::{
    Asset, Attestations, ListedVersion, Lists, PinnedOwner, Release, Releases, RepoFacts,
    SecurityNames, Signer, Transfer,
};
pub use row::{path_of, rows_of_index, valid_name, Dep, Row};
