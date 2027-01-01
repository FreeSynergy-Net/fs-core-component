# Checklist

- [ ] 28.12. `grid`: the row keys are unique, or say who guarantees it (the scene builder? the drawer?): today a second row with the same key is taken as is; decide the owner and add the row that proves it.
- [ ] 28.12. CP-1 flow (core line, S 28.12.): the crate `fs-core-components` (modules `fit`, `flow`) is in; open: (1) the proptest property and the taffy oracle tests of the old `flow` (dev-dependencies, port when a dependency list is allowed here); (2) the word `Flow` in `PlaceFrame` of `fs-core-compositor` and the frame run over `flow::lines` (card for the compositor owner); (3) the sizes of a block (`min-width`, `width`, `max-width` of the contract key `defaults`) read into `fit::SizeSpec` (a reader, not a second size language); (4) when the repository `fs-core-components` exists, move the folder with its history, no rename.
- [x] 26.12. The crate `fs-core-component`: block names, the catalog of the six first-light blocks read from `crates/fs-core-component/contract/blocks.toml`, the values of `empty-state`.
- [x] 26.12. The blocks of the cases: `board`, `board-card`, `text` (engine-free values); no block for the window frame (trusted layer of the compositor).
- [x] 29.12. The values of `form-field` (`form_field::FormField`: label, value, placeholder, choices, hint, problem and the flags of the states; the old per-type field kinds are NOT moved here: a kind decides the text a value shows before the scene, in the module that owns the type).
- [ ] 26.12. The values of `select`, `table`, `detail-page` and `grid` are in; open: check that nothing of the old components is missing for them.
- [ ] 26.12. The theme contract (std only) moves in; it comes from the old components repository.
- [ ] 26.12. The graph block (model) and the `fs:` link chip (model) move in from the old components repository.
- [ ] 26.12. Card: the words of a block (summary and the like) in another language are text objects with translations, not fields of the contract file.
- [ ] 26.12. Card: the moved blocks leave the contract of the old `fs-kernel-components` in its next head (one home).
- [ ] 26.12. Card: one `BlockName` type, defined once, when this crate and `fs-core-engine-contract` meet.

## Themes: the move out of the old catalogs crate (plan, no code before it is read)

What the old `themes/` part is (about 580 lines): the names (`ThemeName`, `ThemeRef` with `@system` and `@user`), the closed kinds (`ThemeKind`: style, icon set, font, motion, sound, each with folder, index file, bottom set and resolution), the rule how sets combine (`Resolution`: merge or first hit), and a registry (`ThemeRegistry`, `Layered`, `MemoryRegistry`). It reads no CSS and no folder.

1. [ ] Home: a crate `fs-core-theme` in this repository (std only plus `fs-core-value` for names and `fs-core-code` for refusals), engine-free and file-free. It holds the names, the refs, the kinds and the resolution rule. It does NOT take the deprecated adapters (`key`, `from_key`) and does not keep `fs-types`.
2. [ ] The registry is the one registry pattern of `fs-core-registry` (an instance in this crate), not a second trait: `Layered` and `MemoryRegistry` are replaced by it, so a theme list has a revision and a live view like every other list.
3. [ ] A theme CSS is a FORMAT (the format family reads and writes it, no part reads a file itself). The CSS reading of the old themes crate (the `theme_css` part, about 240 lines) becomes a format of that family that turns CSS text into theme values and back, under bounds. The engine gets the resolved look as data in the scene (`LookName`), never a file.
4. [ ] The person's choice is an ORDERED LIST of `ThemeRef` per kind (style, icon set, font, motion, sound), a field of the "me" object whose owner defines it: themes are stacked, each one above overrides only what it sets, and the bottom must be a complete theme. The resolution takes the list; a row: a stack without a complete bottom is refused.
5. [ ] The kind `Theme` is an object kind with a kind crate of its own in its own kind repository (like every object kind), taking its names from `fs-core-theme`; it is not defined a second time here. The shape is sent to the object-host owners once `fs-core-theme` has its head.
6. [ ] Order, each a head with rows: (a) this plan read; (b) `fs-core-theme` with names, refs, kinds, resolution; (c) the registry instance; (d) the CSS format together with the format family; (e) the field in the me object and the kind crate for `Theme`; (f) the old crates switch to these in one wave, the old part is deleted at zero consumers.
7. [ ] Not here and not decided: icon, font, motion and sound content (only the kinds and the rule are moved), and the look of any block.

- [ ] 28.12. Block `gantt` (renamed from `timeline`; landed 2e17870a, follow-ups in the next head: no state `critical` (a bar flag), link kind words as in the task sheet (RFC 9253), self link and cycle problems): `fs-plannings` computes the schedule (times, slack, critical) and never depends on this crate; the bar geometry is the drawer's. Open: the drawer in fs-engine-blinc (axis, rows, bars, diamond for a milestone, progress fill, critical mark that is not colour alone, arrows by link kind and lag), the bar layout (time to x) as a crate of fs-plannings, the link kind words as text objects.
- [ ] 29.12. `code-editor`: the engine keeps ONE live editor state per (draw target, node id) (a store in the engine, dropped for nodes that are gone after a frame); the text is pushed in only when it differs from the editor's own; the person's typing leaves as an event with the whole new text, the cursor and the selection. A mark is drawn with a glyph and its words, never by colour alone.

- [ ] code-editor block values (parked card 1 of the code editor, half-finished): branch is based on an old main (41 commits behind): rebase on main, check the contract block entry, clippy/tests in CI, then rows; the engine side is fs-engine-blinc unreviewed/c8-code-editor.
