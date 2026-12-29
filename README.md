# fs-compositor-component

The components: the building blocks a frontend names. This repository holds the ENGINE-FREE part of each block: a typed name, its slots, parts, states and variants as data (`crates/fs-compositor-component/contract/blocks.toml`), and the plain values a block shows (for example `empty_state::EmptyState`). The drawers live with the engines (`fs-engine-blinc`), found by the block name; nothing here draws.

First light: `empty-state`, `form-field`, `select`, `table`, `detail-page`, `grid`, and for the cases of the first goal `board`, `board-card`, `text` (the blocks the cases draw). More blocks arrive by a move from the old components repository, with thought, only as the cases need them.

Written with AI help (Claude Sonnet 5.5); AI participation is named openly in this repository.

Working version, only lightly tested, may change.
