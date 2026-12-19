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

The published 0.3.0 has none of this: it records whether a run's indices go up or down (`ShapedGlyphs`), but uses that only to split a run, and `x_for_index` and `closest_index_for_x` are as they were in gpui-pre 0.3.15, where these changes were first made. They applied to 0.3.0 unchanged.

Drawing right-to-left text on Windows needed a third patch (to gpui-pre-windows 0.3.15, `DrawGlyphRun` in `src/direct_write.rs`). gpui_platform_windows 0.3.0 places right-to-left runs and their glyphs itself, so that one is gone.

Left-to-right lines give what they gave before, except that a press on the left half of a line's last glyph now lands before it and not after it.

## gpui-base 1.0.0

gpui-component's editing engine, as published, with Left and Right (and with Shift) changed to move on screen in a row that has right-to-left text. The published ones move in the order of the text, which in Persian is the other way from the key. The changes, each marked "for Reroute" in the source:

- `src/input/base/movement.rs`: `left` and `right` try `move_beside` first; `offset_beside` asks the row for the boundary beside the caret, and at the edge of the row goes on to the row the text continues on
- `src/input/base/state.rs`: `select_left` and `select_right` use `offset_beside`
- `src/input/editor/display_map/text_wrapper.rs` and `inline_line.rs`: `index_beside`, which finds the visual row and hands on to gpui's

Rows that are all left to right take the published path. Not changed: ⌥ with the arrows still moves by word in the order of the text, and a selection that spans a left-to-right and a right-to-left run is drawn as one box between its two ends.

The tests of both are in the app, where they can run (the published crates do not build their own): `widgets/text_input.rs` shapes real Persian with CoreText and walks it with the keys and the mouse, and checks the layout maths on lines made by hand.

Both apply to exactly these versions: when the pinned gpui or gpui-component version changes, copy the new crate here and make the same changes again, or drop the folder and its `[patch.crates-io]` entry if the release has the fix.
