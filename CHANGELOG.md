# Changelog

Version = tag.

## 0.0.1

- **Added (AI help, Claude Sonnet 5.5): the crate `fs-core-components` (card CP-1, first primitives).** Pure layout primitives, one module each: `fit` (sizes of a panel merged from contract, theme, layout and person, with notes for every clamp) and `flow` (panels in reading order shrink to their smallest width before they wrap; `lines`, `heights`, `side_by_side`). Ported unchanged in logic from the frozen `fs-components-core`, with the hand table, height and merge tests; no dependency. The crate carries its final name inside this repository so the later move to the repository `fs-core-components` is a folder move.
- **Added (AI help, Claude Sonnet 5.5): the crate `fs-core-component`.** Six blocks of the first light are described as data (`crates/fs-core-component/contract/blocks.toml`); the values of `empty-state` are plain data. No drawer here: the engines draw.
- **Added (AI help, Claude Sonnet 5.5): the blocks the first-goal cases draw.** `board`, `board-column`, `board-card` and `text` in `crates/fs-core-component/contract/blocks.toml`, with their displayed values (`board`, `text` modules). The window frame is not a block: only the compositor draws it (trusted layer of `fs-core-engine-contract`).
- **Changed (AI help, Claude Sonnet 5.5): `Slot.kind` is a closed enum `SlotKind`; `BlockName` refuses the `trusted-` prefix.** A contract file with a slot kind outside the set is refused when it is read. The prefix is reserved for the surfaces only the compositor draws, so the catalog fails early on such a name (`NameProblem::Reserved`).
- **Changed (AI help, Claude Sonnet 5.5): the `toml` dependency moves from 0.8 to 1.** The contract file reads the same; the tests pass unchanged.
- **Changed (AI help, Claude Sonnet 5.5): the crate can be published.** The contract file lives inside the crate (`crates/fs-core-component/contract/blocks.toml`), so the package built from its tarball compiles; the crate says `publish = ["freesynergy"]`.

