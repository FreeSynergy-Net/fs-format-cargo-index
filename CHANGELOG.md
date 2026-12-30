# Changelog

Version = tag.

## 0.0.1

- Working version, only lightly tested, may change. Written with AI help (Claude Sonnet 5.5).
- First slice (AI-assisted by Claude Sonnet 5.5; Added): the library of `fs-tool-index-generator` of `fs-tool-release` (`src/*.rs` without `main.rs`; every function pure, the effects behind the traits `Releases`, `Attestations` and `CrateFiles`) with its tests (121 rows, the equality proof against the old index: `compare`, `combine`, `prune`, `imports`, `attested`, the floors). Moved unchanged apart from the crate name (`fs_format_cargo_index`). Left in the tool: the command (`main.rs`) and the tests that read the tool's own data files (`real_additions`, `real_index`, `command`).
- (30.12.) Fix found by the Windows check of the first push (AI-assisted by Claude Sonnet 5.5; Fixed): `read_index_dir` named the files of a site tree with the system separator (`fs\-l\fs-lib-a` on Windows); the file names of an index are always joined with `/`. `cargo fmt` applied to one test file (the crate rename made a line longer). Nothing else differs from the code of `fs-tool-index-generator`.
