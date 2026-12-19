# vendor

Patched copies of dependencies, used through `[patch.crates-io]` in the workspace `Cargo.toml`. They are not workspace members, so the workspace's checks and lints skip them.

## gpui 0.3.0

gpui itself, as published on crates.io (the official release, from zed-industries/gpui), without its `examples/` (and their `[[example]]` entries in `Cargo.toml`), with two files changed: `src/text_system/line_layout.rs`, and `src/text_system/line.rs` for the last point below.

A shaped line holds its glyphs from left to right, each with the index of its character in the text. In right-to-left text those indices go down along the line. The published `x_for_index` and `closest_index_for_x` took them to go up, so in Persian or Arabic every caret was drawn at the left end of the run and a press landed on the wrong character: the text could not be selected with the mouse, and the caret did not seem to move. The patched file:

- `x_for_index` finds the character by its index, wherever its glyph is, and gives its right edge when it is part of a right-to-left run (a run is right-to-left where the text goes on to the left)
- `closest_index_for_x` finds the glyph under the press and gives the boundary on the nearer side of it, which in a right-to-left run is the later one on the left
- inside a right-to-left ligature ("لا") a caret has its share of the glyph
- a right-to-left letter alone in a line, or between two spaces, has no neighbor whose index shows the direction: `ShapedLine`, which has the text, has its own `x_for_index`, `closest_index_for_x` and `index_beside` that tell it by the letter (`is_rtl_letter`)
- adds `index_beside`: the character boundary one step to the left or right of another on screen, for the arrow keys; `None` for a line that is all left to right
- a glyph placed right of the one after it in the line, as DirectWrite places the zero-width non-joiner of "می‌خواهم" inside the ی before it, counts as a character of no width where that next glyph starts: the carets before and after it are both drawn between its two neighbors, and Left and Right step from one to the other without the caret moving, in the order of the text

The published 0.3.0 has none of this: it records whether a run's indices go up or down (`ShapedGlyphs`), but uses that only to split a run, and `x_for_index` and `closest_index_for_x` are as they were in gpui-pre 0.3.15, where these changes were first made. They applied to 0.3.0 unchanged.

This relies on the platform handing on a right-to-left run's glyphs with their indices going down along the line. CoreText on macOS does; on Windows that takes the patch to gpui_platform_windows below.

Left-to-right lines give what they gave before, except that a press on the left half of a line's last glyph now lands before it and not after it.

## gpui-base 1.0.0

gpui-component's editing engine, as published, with Left and Right (and with Shift) changed to move on screen in a row that has right-to-left text. The published ones move in the order of the text, which in Persian is the other way from the key. The changes, each marked "for Reroute" in the source:

- `src/input/base/movement.rs`: `left` and `right` try `move_beside` first; `offset_beside` asks the row for the boundary beside the caret, and at the edge of the row goes on to the row the text continues on
- `src/input/base/state.rs`: `select_left` and `select_right` use `offset_beside`
- `src/input/editor/display_map/text_wrapper.rs` and `inline_line.rs`: `index_beside`, which finds the visual row and hands on to gpui's
- `src/input/editor/display_map/text_wrapper.rs`: `closest_index_for_x`, which a single-line field uses for a press, asks the line for a press beyond its right end too. The published one gave the end of the text there, so a press in the empty field right of a Persian word put the caret at the word's left end, not at its start

Rows that are all left to right take the published path. Not changed: ⌥ with the arrows still moves by word in the order of the text, and a selection that spans a left-to-right and a right-to-left run is drawn as one box between its two ends.

## gpui_platform_windows 0.3.0

gpui's Windows platform, as published on crates.io, with one change in `src/direct_write.rs`, marked "for Reroute": `DrawGlyphRun` hands on the glyphs of a right-to-left run in reverse reading order, where the published one sorts them by x.

DirectWrite gives the glyphs of a right-to-left run in reading order, and gpui places each one leftwards from the run's right edge, moved by its advance offset. Reversed, they run left to right with their indices going down, which is what gpui's line layout above expects. Sorted by x, a glyph with no advance and an advance offset can land on the wrong side of its neighbor. In Segoe UI the zero-width non-joiner of "می‌خواهم" has an advance offset of −4.38 px, which puts it inside the ی before it, so the indices along the line went 7, 2, 4, 0. The line layout then drew the caret before ی and the caret before the non-joiner on the same spot inside ی, and Left skipped the second. Reversed, they go 7, 4, 2, 0, and the caret before ی is between it and م.

Glyph x positions are as published; only their order changes. Where a glyph is moved by its advance offset, its x is out of step with its neighbors: this non-joiner's is 4.4 px inside the ی. gpui's line layout above takes such a glyph to have no width, on the edge of that neighbor.

Run its own tests, upstream's right-to-left tests among them, with `cargo test -p gpui_platform_windows --lib` (Windows only; they also write to the clipboard and to Windows' credential store, and delete the credential again).

## Tests

The tests of gpui and gpui-base are in the app, where they can run (those published crates do not build their own): `widgets/text_input.rs` shapes real Persian with CoreText and walks it with the keys and the mouse, and checks the layout maths on lines made by hand. On Windows, its `direct_write_tests` do the same with DirectWrite, in Segoe UI and in Consolas, so they check all three patches together; the Windows workflow runs them before it builds.

Each applies to exactly these versions: when the pinned gpui, gpui-component or gpui_platform_windows version changes, copy the new crate here and make the same changes again, or drop the folder and its `[patch.crates-io]` entry if the release has the fix.
