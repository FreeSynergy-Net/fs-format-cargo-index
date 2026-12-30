# fs-format-cargo-index

The sparse cargo registry index as a pure function of the releases: releases in (through the traits `Releases`, `Attestations`, `CrateFiles`), index files out, byte-equal to what the old index held. The floors of the release rules are code here; the data lists only say what the floors let them say. Nothing here touches GitHub, a disk of its own or a clock: the adapters (the GitHub calls, the downloads, `gh attestation verify`) live in the host kinds (`fs-git-host-github`), the command and the tool data stay in `fs-tool-release` until the switch.

**State: first slice (local).** The library of `fs-tool-index-generator` (`crates/fs-tool-index-generator` of `fs-tool-release`) moved here unchanged except the crate name; its equality-proof tests came with it. Not published, not used by anything yet.

Written with the help of an AI assistant (Claude).

Dual licensed `MIT OR Apache-2.0`.
