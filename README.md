# fs-format-cargo-index

The sparse cargo registry index as a pure function of the releases: releases in (through the traits `Releases`, `Attestations`, `CrateFiles`), index files out, byte-equal to what the old index held. The floors of the release rules are code here; the data lists only say what the floors let them say. Nothing here touches GitHub, a disk of its own or a clock: the adapters (the GitHub calls, the downloads, `gh attestation verify`) live in the host kinds (`fs-git-host-github`), the command and the tool data stay in `fs-tool-release` until the switch.

**State: first slices.** The library of `fs-tool-index-generator` (`crates/fs-tool-index-generator` of `fs-tool-release`) moved here; its equality-proof tests came with it. The FLOORS are code in this package (an attestation that holds, the `.crate` hash equal to the attested one, one name one owner repo, a security name refused until it is pinned, no version rewritten); the lists they read (security names, pinned owners, our registries, skips, transfers) are plain values given by the caller, and a missing or empty value always means the stricter answer. The readers of the data files are not here. Not published, not used by anything yet.

Written with the help of an AI assistant (Claude).

Dual licensed `MIT OR Apache-2.0`.
