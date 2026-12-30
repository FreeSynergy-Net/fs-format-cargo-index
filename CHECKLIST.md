# fs-format-cargo-index checklist

What is left to complete this repo (English; public, no internal notes).

- [ ] first landing: the branch is reviewed and landed
- [ ] 30.12. Edition: the code is edition 2021 and has no `rust-version` (as it was in the tool); move to edition 2024 and the org MSRV (collapse the `if` statements, replace `map_or_default` and the other items stable since 1.98) in a small head of its own
- [ ] 30.12. Cut the policy from the format, the very next head and before any tag or index entry of this package: the registry rules (floors, additions, class, dropped, extra, import and yank files, the data list readers: `generate` floors, `additions_file`, `class`, `dropped`, `extra_file`, `import_file`, `data_lists`) go to `fs-module-repositories` with their data and use this package; `former_names` is migration data and is deleted, not moved; the format core stays here (`row`, `manifest`, `crate_dir`, `compare`, `prune`, `gaps`, `release`, `generate`)
- [ ] 30.12. The files over 200 lines (`additions_file`, `compare`, `data_lists`, `import_file`, `manifest`, `generate`) and the tests over 200 lines: split when the policy cut is done
- [ ] 30.12. The tool switches to this package (its `crates/fs-tool-index-generator` library part is deleted in the switch wave, one wave with the release switch, pins last, so no two copies remain); the three tests that read the tool's data stay with the tool
- [ ] 30.12. The GitHub adapter (`fs-tool-index-github`) goes to `fs-git-host-github` (a card for the host kinds)
