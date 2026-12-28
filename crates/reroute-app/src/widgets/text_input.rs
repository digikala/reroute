//! `TextInput` of `src/components/ui.tsx`, on gpui-component's `Input` (IME, selection,
//! undo and the clipboard come with it). `fieldClass`: `rounded-[5px] border
//! border-strong bg-field font-mono text-fg placeholder:text-faint focus:border-wire
//! focus:outline-none disabled:opacity-50`; `small` is the 24px size of a top bar row.
//!
//! The focused border is the theme's `ring` (wire) and the placeholder its
//! `muted_foreground` (faint), both set in `theme::map_colors`.

use gpui::{px, App, Context, Entity, Focusable as _, SharedString, Styled, Window};
use gpui_component::input::{Input, InputState};
use gpui_component::{Sizable as _, Size};

use super::reveal::{reveal, Reveal};
use crate::assets;
use crate::theme::ActiveTokens as _;

/// The field's state, made once by the view that owns the field. The web UI's
/// `spellCheck={false} autoComplete="off" autoCorrect="off"` are the defaults here.
pub fn input_state(
    placeholder: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut Context<InputState>,
) -> InputState {
    InputState::new(window, cx).placeholder(placeholder)
}

/// The field, styled as `TextInput`: `h-[30px] text-[12px] px-2.5`, or small `h-6
/// text-[11px] px-2`. A scroll container around it brings it into view when the
/// keyboard focuses it (`widgets::reveal`).
pub fn text_input(
    state: &Entity<InputState>,
    small: bool,
    disabled: bool,
    cx: &App,
) -> Reveal<Input> {
    let t = cx.tokens();
    let input = Input::new(state)
        .with_size(if small { Size::Small } else { Size::Medium })
        .disabled(disabled);
    // `Input::h` sets a multi-line editor's height; the frame's is `Styled::h`.
    let input = Styled::h(input, px(if small { 24. } else { 30. }))
        .px(px(if small { 8. } else { 10. }))
        .py(px(0.))
        .rounded(px(5.))
        .border_color(t.strong)
        .bg(t.field)
        .text_color(t.fg)
        .font_family(assets::MONO)
        .text_size(px(if small { 11. } else { 12. }))
        // `disabled:opacity-50`
        .opacity(if disabled { 0.5 } else { 1. });
    reveal(&state.read(cx).focus_handle(cx), input)
}

impl Reveal<Input> {
    /// `aria-label`.
    pub fn aria_label(self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.inner(|input| input.aria_label(label))
    }
}

/// On macOS only: the tests shape real Persian, and CoreText is the shaper they were
/// written against.
#[cfg(all(test, target_os = "macos"))]
mod tests {
    use gpui::{
        div, point, px, AppContext as _, IntoElement, Modifiers, MouseButton, ParentElement as _,
        Pixels, Render, TestAppContext, TestDispatcher, VisualTestContext,
    };

    use super::*;

    struct Field {
        input: Entity<InputState>,
    }

    impl Render for Field {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .child(text_input(&self.input, false, false, cx))
        }
    }

    /// A test's app with the platform's own text system. `#[gpui::test]` gives one that
    /// lays every line out left to right, a glyph per character, where right-to-left
    /// text is like any other.
    fn shaping(test: impl FnOnce(&mut TestAppContext)) {
        let text_system = std::sync::Arc::new(gpui_apple::AppleTextSystem::new());
        let mut cx =
            TestAppContext::build_with_text_system(TestDispatcher::new(0), None, text_system);
        test(&mut cx);
        cx.run_until_parked();
        cx.quit();
    }

    /// A focused field holding `text`, the caret before its first character.
    fn field<'a>(
        cx: &'a mut TestAppContext,
        text: &str,
    ) -> (Entity<InputState>, &'a mut VisualTestContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            crate::theme::apply(
                crate::theme::ThemeChoice::Theme(crate::theme::ThemeId::Dark),
                cx,
            );
        });
        let text = text.to_string();
        let mut made = None;
        let (_root, cx) = cx.add_window_view(|window, cx| {
            let input = cx.new(|cx| input_state("", window, cx));
            input.update(cx, |input, cx| {
                input.set_value(text, window, cx);
                input.set_cursor_position(gpui_component::input::Position::new(0, 0), window, cx);
                input.focus(window, cx);
            });
            made = Some(input.clone());
            let field = cx.new(|_| Field { input });
            gpui_component::Root::new(field, window, cx)
        });
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        (made.expect("made with the window"), cx)
    }

    /// Where the caret is: its place in the text, and on screen.
    fn caret(input: &Entity<InputState>, cx: &mut VisualTestContext) -> (usize, Pixels) {
        cx.run_until_parked();
        input.read_with(cx, |input, _| {
            let at = input.cursor();
            let bounds = input
                .range_to_bounds(&(at..at))
                .expect("the caret is laid out");
            (at, bounds.origin.x)
        })
    }

    /// Persian reads from the right: its first letter is the rightmost one, so the text
    /// goes on to the left. The arrow keys move the caret the way they point, the caret
    /// is drawn where it is, and the mouse lands on the letter under it. gpui does none
    /// of this as published (vendor/README.md).
    #[test]
    fn the_caret_and_the_mouse_follow_persian_text_as_it_is_shown() {
        shaping(persian_text);
    }

    fn persian_text(cx: &mut TestAppContext) {
        // Four letters of two bytes each.
        let (input, cx) = field(cx, "سلام");
        let (at, start_x) = caret(&input, cx);
        assert_eq!(at, 0);

        // Left goes on through the text, and the caret goes left with it.
        let mut xs = vec![start_x];
        for expected in [2, 4, 6, 8] {
            cx.simulate_keystrokes("left");
            let (at, x) = caret(&input, cx);
            assert_eq!(at, expected);
            assert!(
                x < *xs.last().unwrap(),
                "the caret moved left: {xs:?} then {x:?}"
            );
            xs.push(x);
        }
        let end_x = *xs.last().unwrap();

        // Right comes back, and Shift selects on the way.
        cx.simulate_keystrokes("right");
        assert_eq!(caret(&input, cx), (6, xs[3]));
        cx.simulate_keystrokes("shift-right");
        assert_eq!(input.read_with(cx, |input, _| input.selected_range()), 4..6);

        // A press on the right end of the word is at the start of the text, one on the
        // left end at its end, and a drag from one to the other selects it all.
        let y = input.read_with(cx, |input, _| {
            let bounds = input
                .range_to_bounds(&(0..0))
                .expect("the text is laid out");
            bounds.center().y
        });
        cx.simulate_click(point(start_x - px(1.), y), Modifiers::none());
        assert_eq!(caret(&input, cx).0, 0);
        cx.simulate_click(point(end_x + px(1.), y), Modifiers::none());
        assert_eq!(caret(&input, cx).0, 8);
        // A press in the empty field beyond the right end is at the start of the text
        // too: as published, it was at its end.
        cx.simulate_click(point(start_x + px(20.), y), Modifiers::none());
        assert_eq!(caret(&input, cx).0, 0);
        cx.simulate_mouse_down(point(start_x, y), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(point(end_x, y), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(point(end_x, y), MouseButton::Left, Modifiers::none());
        assert_eq!(input.read_with(cx, |input, _| input.selected_range()), 0..8);
    }

    /// Text that is only read and selected, as in the script console.
    struct Selectable {
        text: SharedString,
        width: Pixels,
    }

    const SELECTED: gpui::Hsla = gpui::Hsla {
        h: 0.3,
        s: 1.,
        l: 0.4,
        a: 1.,
    };

    impl Render for Selectable {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let text = gpui_base::SelectableText::new("text", self.text.clone());
            div()
                .size_full()
                .child(div().w(self.width).child(text.selection_color(SELECTED)))
        }
    }

    /// `text` in a column of `width`, and the same text shaped as one line.
    fn selectable<'a>(
        cx: &'a mut TestAppContext,
        text: &str,
        width: Pixels,
    ) -> (gpui::ShapedLine, &'a mut VisualTestContext) {
        cx.update(gpui_component::init);
        let text = SharedString::from(text.to_string());
        let shown = text.clone();
        let (_, cx) = cx.add_window_view(|window, cx| {
            let view = cx.new(|_| Selectable { text: shown, width });
            gpui_component::Root::new(view, window, cx)
        });
        cx.update(|window, _| window.activate_window());
        cx.run_until_parked();
        let line = cx.update(|window, _| {
            let style = window.text_style();
            let size = style.font_size.to_pixels(window.rem_size());
            let run = style.to_run(text.len());
            window.text_system().shape_line(text, size, &[run], None)
        });
        (line, cx)
    }

    /// Drags from one point to the other: the boxes the selection is drawn as.
    fn drag(
        from: gpui::Point<Pixels>,
        to: gpui::Point<Pixels>,
        cx: &mut VisualTestContext,
    ) -> Vec<gpui::Bounds<Pixels>> {
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        cx.update(|window, _| {
            let scale = window.scale_factor();
            let quads = window.painted_quads();
            let selected = quads
                .iter()
                .filter(|quad| quad.background == SELECTED.into());
            selected
                .map(|quad| quad.bounds.map(|length| px(length.as_f32() / scale)))
                .collect()
        })
    }

    /// A drag over the last Persian word before a quote selects it, and is drawn on it.
    #[test]
    fn selectable_persian_text_is_marked_where_it_is_selected() {
        shaping(|cx| {
            let text = "ab: \"بند درب\", cd";
            let (line, cx) = selectable(cx, text, px(400.));
            // The Persian starts on the right, so its last word is beside the first quote.
            let word = text.find("درب").unwrap();
            let glyphs = line.runs.iter().flat_map(|run| run.glyphs.iter());
            let left = glyphs
                .filter(|glyph| (word..word + "درب".len()).contains(&glyph.index))
                .map(|glyph| glyph.position.x)
                .min()
                .unwrap();
            let right = line.x_for_index(word);
            assert!(left > px(0.) && left < right);
            let y = px(8.);
            let boxes = drag(point(right - px(1.), y), point(left + px(1.), y), cx);
            let near = |a: Pixels, b: Pixels| (a - b).abs() <= px(1.);
            assert!(
                matches!(boxes[..], [word] if near(word.left(), left) && near(word.right(), right)),
                "painted {boxes:?}, the word is {left:?} to {right:?}"
            );
        });
    }

    /// Text that wraps is marked on each of its rows, all of it and no more.
    #[test]
    fn selectable_persian_text_that_wraps_is_marked_on_every_row() {
        shaping(|cx| {
            let width = px(100.);
            let (line, cx) = selectable(cx, "one two بند درب قوری مدل three four", width);
            let boxes = drag(point(px(0.), px(1.)), point(width, px(500.)), cx);
            let mut tops: Vec<Pixels> = boxes.iter().map(|row| row.top()).collect();
            tops.dedup();
            assert!(tops.len() >= 2, "{boxes:?}");
            assert_eq!(tops.len(), boxes.len(), "one box a row: {boxes:?}");
            let height = boxes[0].size.height;
            for (row, bounds) in boxes.iter().enumerate() {
                assert!((bounds.top() - height * row as f32).abs() <= px(1.));
                assert!(bounds.left().abs() <= px(1.) && bounds.right() <= width + px(1.));
            }
            let marked = boxes.iter().fold(px(0.), |sum, row| sum + row.size.width);
            let slack = px(boxes.len() as f32);
            assert!(
                (marked - line.width).abs() <= slack,
                "{marked:?} of {:?}",
                line.width
            );
        });
    }

    /// One Persian letter, alone or between spaces, has no neighbor that shows which
    /// way it reads: the letter itself does. Its start is still on its right.
    #[test]
    fn a_single_persian_letter_starts_on_its_right() {
        shaping(|cx| {
            let (input, cx) = field(cx, "ب");
            let (_, start_x) = caret(&input, cx);
            cx.simulate_keystrokes("right");
            assert_eq!(caret(&input, cx), (0, start_x));
            cx.simulate_keystrokes("left");
            let (at, end_x) = caret(&input, cx);
            assert_eq!(at, 2);
            assert!(end_x < start_x, "{end_x:?} is left of {start_x:?}");
        });
        shaping(|cx| {
            // a(0) space(1) ب(2..4) space(4) c(5)
            let (input, cx) = field(cx, "a ب c");
            let x_at = |at: usize, cx: &mut VisualTestContext| {
                input.read_with(cx, |input, _| {
                    let bounds = input.range_to_bounds(&(at..at)).expect("laid out");
                    bounds.origin.x
                })
            };
            assert!(x_at(2, cx) > x_at(1, cx));
            assert_eq!(x_at(2, cx), x_at(4, cx));
        });
    }

    /// A Persian word inside left-to-right text: the keys still go the way they point,
    /// through the word and out of it, without getting stuck at its ends.
    #[test]
    fn the_arrows_cross_a_persian_word_in_left_to_right_text() {
        shaping(a_persian_word);
    }

    fn a_persian_word(cx: &mut TestAppContext) {
        let (input, cx) = field(cx, "ab سلام cd");
        let mut places = vec![caret(&input, cx)];
        for _ in 0..12 {
            cx.simulate_keystrokes("right");
            let place = caret(&input, cx);
            if place == *places.last().unwrap() {
                break;
            }
            places.push(place);
        }
        // Every caret position of the line was visited once, each right of the last.
        assert!(
            places.windows(2).all(|pair| pair[0].1 < pair[1].1),
            "{places:?}"
        );
        assert_eq!(places.last().unwrap().0, "ab سلام cd".len(), "{places:?}");
        assert!(places.len() >= 10, "{places:?}");
    }
}

/// On Windows only: Persian as DirectWrite shapes it. gpui's Windows platform places a
/// right-to-left run and its glyphs right to left, the patched one hands the glyphs on with
/// their indices going down (vendor/README.md), and the patched line layout puts the caret
/// and a press where the text is shown. Each is checked
/// in Segoe UI, which has the Persian letters, and in Consolas, which has not: each word
/// is then a run of its own in a fallback font, with the spaces between them in Consolas.
#[cfg(all(test, target_os = "windows"))]
mod direct_write_tests {
    use std::sync::Arc;

    use gpui::{px, Font, PlatformTextSystem, TextRun, TextSystem, WindowTextSystem};

    /// The text system of the app on Windows: DirectWrite. gpui keeps the type to itself,
    /// and its headless platform has a text system that shapes nothing, so this is the
    /// windowed platform's, with no window opened. One for each test's thread.
    fn direct_write() -> Arc<dyn PlatformTextSystem> {
        thread_local! {
            static TEXT_SYSTEM: Arc<dyn PlatformTextSystem> =
                gpui_platform::current_platform(false).text_system();
        }
        TEXT_SYSTEM.with(Arc::clone)
    }

    #[test]
    fn right_to_left_runs_are_placed_right_to_left() {
        check_right_to_left("Segoe UI");
        check_right_to_left("Consolas");
    }

    #[test]
    fn carets_follow_right_to_left_text_as_it_is_shown() {
        check_carets("Segoe UI");
        check_carets("Consolas");
    }

    fn check_right_to_left(family: &'static str) {
        let platform_text_system = direct_write();
        let font_id = platform_text_system.font_id(&Font {
            family: family.into(),
            ..Default::default()
        });
        let font_id = font_id.unwrap_or_else(|error| panic!("{family}: {error}"));
        let layout_of = |text: &str| {
            platform_text_system.layout_line(
                text,
                px(16.0),
                &[gpui::FontRun {
                    len: text.len(),
                    font_id,
                }],
            )
        };
        let persian = "\u{646}\u{627}\u{645}"; // نام
        let mixed = format!("ab {persian} cd");
        let two_words = "\u{646}\u{627}\u{645} \u{62e}\u{627}\u{646}"; // نام خان
        for text in [persian, mixed.as_str(), two_words] {
            let layout = layout_of(text);
            let mut glyphs: Vec<(usize, f32)> = layout
                .runs
                .iter()
                .flat_map(|run| run.glyphs.iter())
                .map(|glyph| (glyph.index, glyph.position.x.as_f32()))
                .collect();
            assert!(!glyphs.is_empty());
            // Every glyph is inside the line.
            for &(index, x) in &glyphs {
                assert!(
                    x >= -0.01 && x < layout.width.as_f32(),
                    "{text:?}: glyph of byte {index} at {x}, line width {}",
                    layout.width
                );
            }
            // Glyphs come left to right, whatever their direction.
            assert!(
                glyphs.windows(2).all(|pair| pair[0].1 <= pair[1].1),
                "{text:?}: not in visual order: {glyphs:?}"
            );
            // In byte order, Latin letters move right and Persian letters move left.
            glyphs.sort_by_key(|&(index, _)| index);
            let is_persian =
                |index: usize| text[index..].chars().next().is_some_and(|c| c > '\u{5ff}');
            for pair in glyphs.windows(2) {
                let ((first, first_x), (second, second_x)) = (pair[0], pair[1]);
                if is_persian(first) && is_persian(second) {
                    assert!(second_x < first_x, "{text:?}: {glyphs:?}");
                } else if text[first..second].is_ascii() && text.as_bytes()[second].is_ascii() {
                    assert!(second_x > first_x, "{text:?}: {glyphs:?}");
                }
            }
        }
        // Two Persian words: the first is on the right, and the space between them goes
        // right to left as they do.
        let layout = layout_of(two_words);
        let mut glyphs: Vec<(usize, f32)> = layout
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter())
            .map(|glyph| (glyph.index, glyph.position.x.as_f32()))
            .collect();
        glyphs.sort_by_key(|&(index, _)| index);
        assert!(
            glyphs.windows(2).all(|pair| pair[1].1 < pair[0].1),
            "{family}: {glyphs:?}"
        );
        // In "ab نام cd" the Persian word is between the Latin ones.
        let layout = layout_of(&mixed);
        let x_of = |index: usize| {
            layout
                .runs
                .iter()
                .flat_map(|run| run.glyphs.iter())
                .find(|glyph| glyph.index == index)
                .map(|glyph| glyph.position.x.as_f32())
                .unwrap()
        };
        let (b, noon, c) = (x_of(1), x_of(3), x_of(mixed.len() - 2));
        assert!(b < noon && noon < c, "b {b}, noon {noon}, c {c}");
    }

    fn check_carets(family: &'static str) {
        let platform_text_system = direct_write();
        let font = Font {
            family: family.into(),
            ..Default::default()
        };
        platform_text_system
            .font_id(&font)
            .unwrap_or_else(|error| panic!("{family}: {error}"));
        let text_system = WindowTextSystem::new(Arc::new(TextSystem::new(platform_text_system)));
        let shape = |text: &str| {
            let run = TextRun {
                len: text.len(),
                font: font.clone(),
                ..Default::default()
            };
            text_system.shape_line(text.to_string().into(), px(16.0), &[run], None)
        };
        // Every caret position from the start of the text, by one key at a time.
        let walk = |text: &str, left: bool| {
            let line = shape(text);
            let mut places = vec![(0, line.x_for_index(0).as_f32())];
            for _ in 0..text.len() {
                let at = places.last().unwrap().0;
                let next = line
                    .index_beside(at, left, |index| text.is_char_boundary(index))
                    .unwrap_or_else(|| panic!("{family}, {text:?}: a line with Persian in it"));
                if next == at {
                    break;
                }
                places.push((next, line.x_for_index(next).as_f32()));
            }
            places
        };

        // Four letters of two bytes each: the first is the rightmost.
        let word = "\u{633}\u{644}\u{627}\u{645}"; // سلام
        let line = shape(word);
        let width = line.width.as_f32();
        let places = walk(word, true);
        assert_eq!(
            places.iter().map(|place| place.0).collect::<Vec<_>>(),
            [0, 2, 4, 6, 8],
            "{family}: {places:?}"
        );
        assert!(
            places.windows(2).all(|pair| pair[1].1 < pair[0].1),
            "{family}: {places:?}"
        );
        assert!((places[0].1 - width).abs() < 0.01, "{family}: {places:?}");
        assert!(places[4].1.abs() < 0.01, "{family}: {places:?}");
        // Right comes back, and stays at the start of the text.
        let is_boundary = |index: usize| word.is_char_boundary(index);
        assert_eq!(
            line.index_beside(8, false, is_boundary),
            Some(6),
            "{family}"
        );
        assert_eq!(
            line.index_beside(0, false, is_boundary),
            Some(0),
            "{family}"
        );
        // A press on the right end is at the start of the text, one on the left at its end.
        assert_eq!(line.closest_index_for_x(px(width - 1.0)), 0, "{family}");
        assert_eq!(line.closest_index_for_x(px(1.0)), 8, "{family}");
        // A press just beside a caret lands on it.
        for &(index, x) in &places[1..4] {
            assert_eq!(line.closest_index_for_x(px(x + 0.5)), index, "{family}");
            assert_eq!(line.closest_index_for_x(px(x - 0.5)), index, "{family}");
        }

        // One letter, alone and between spaces: its start is still on its right.
        let letter = shape("\u{628}"); // ب
        assert!(letter.x_for_index(2) < letter.x_for_index(0), "{family}");
        let is_boundary = |index: usize| index.is_multiple_of(2);
        assert_eq!(
            letter.index_beside(0, true, is_boundary),
            Some(2),
            "{family}"
        );
        assert_eq!(
            letter.index_beside(0, false, is_boundary),
            Some(0),
            "{family}"
        );
        // a(0) space(1) ب(2..4) space(4) c(5)
        let spaced = shape("a \u{628} c");
        assert!(spaced.x_for_index(2) > spaced.x_for_index(1), "{family}");
        assert!(
            (spaced.x_for_index(2) - spaced.x_for_index(4)).abs() < px(0.01),
            "{family}"
        );

        // A Persian word in left-to-right text, two Persian words, and one with a
        // ligature (لا) and a zero-width non-joiner: Right, or Left where the line starts
        // on the right, visits every caret position once, each further on than the last
        // (the two beside the non-joiner are on one spot).
        // The word in left-to-right text has one position fewer: the caret after its
        // last letter is drawn where the one before its first letter is, as on macOS.
        for (text, left, shared) in [
            ("ab \u{633}\u{644}\u{627}\u{645} cd", false, 1),
            ("\u{646}\u{627}\u{645} \u{62e}\u{627}\u{646}", true, 0),
            ("\u{633}\u{644}\u{627}\u{645}", true, 0),
            (
                "\u{645}\u{6cc}\u{200c}\u{62e}\u{648}\u{627}\u{647}\u{645}",
                true,
                0,
            ),
        ] {
            let places = walk(text, left);
            // The non-joiner has no width: the carets before and after it are on one
            // spot, and the key steps from one to the other.
            let over_a_non_joiner = |pair: &[(usize, f32)]| {
                let (from, to) = (pair[0].0.min(pair[1].0), pair[0].0.max(pair[1].0));
                &text[from..to] == "\u{200c}"
            };
            assert!(
                places.windows(2).all(|pair| if over_a_non_joiner(pair) {
                    pair[0].1 == pair[1].1
                } else if left {
                    pair[1].1 < pair[0].1
                } else {
                    pair[0].1 < pair[1].1
                }),
                "{family}, {text:?}: {places:?}"
            );
            assert_eq!(
                places.len(),
                text.chars().count() + 1 - shared,
                "{family}, {text:?}: {places:?}"
            );
            assert_eq!(places.last().unwrap().0, text.len(), "{family}, {text:?}");
        }

        // می‌خواهم: Left goes through the word in the order of its text, and Right comes
        // back the same way. The carets beside the non-joiner (4 and 7) are between ی
        // and خ, not inside either.
        let word = "\u{645}\u{6cc}\u{200c}\u{62e}\u{648}\u{627}\u{647}\u{645}";
        let boundaries: Vec<usize> = word
            .char_indices()
            .map(|(index, _)| index)
            .chain([word.len()])
            .collect();
        let places = walk(word, true);
        let indices: Vec<usize> = places.iter().map(|place| place.0).collect();
        assert_eq!(indices, boundaries, "{family}: {places:?}");
        let line = shape(word);
        let mut back = vec![word.len()];
        while let Some(next) = line
            .index_beside(*back.last().unwrap(), false, |index| {
                word.is_char_boundary(index)
            })
            .filter(|next| next != back.last().unwrap())
        {
            back.push(next);
        }
        back.reverse();
        assert_eq!(back, boundaries, "{family}");
        let x_of = |index: usize| {
            let glyph = line.runs.iter().flat_map(|run| run.glyphs.iter());
            let mut glyph = glyph.filter(|glyph| glyph.index == index);
            glyph.next().unwrap().position.x
        };
        assert_eq!(line.x_for_index(4), x_of(2), "{family}");
        assert_eq!(line.x_for_index(7), x_of(2), "{family}");
        // A press on either side of that spot lands beside the non-joiner.
        let spot = line.x_for_index(4);
        assert_eq!(line.closest_index_for_x(spot + px(0.5)), 4, "{family}");
        assert_eq!(line.closest_index_for_x(spot - px(0.5)), 7, "{family}");
    }
}

/// The patched maths of gpui's line layout (vendor/README.md), on lines made by hand: a
/// glyph every 10px, each with the index of its character in the text.
#[cfg(test)]
mod line_layout_tests {
    use gpui::{point, px, FontId, GlyphId, LineLayout, ShapedGlyph, ShapedGlyphs, ShapedRun};

    fn glyph_at(x: f32, index: usize) -> ShapedGlyph {
        ShapedGlyph {
            id: GlyphId(0),
            position: point(px(x), px(0.)),
            index,
            is_emoji: false,
        }
    }

    fn make_layout(glyphs: Vec<ShapedGlyph>) -> LineLayout {
        LineLayout {
            font_size: px(16.),
            width: px(100.),
            ascent: px(12.),
            descent: px(4.),
            runs: vec![ShapedRun {
                font_id: FontId(0),
                glyphs: ShapedGlyphs::from_vec(glyphs),
            }],
            len: 0,
        }
    }

    /// "ab" then three right-to-left characters of two bytes each, as a left-to-right
    /// line shows them: a(0) b(1) then the characters at 6, 4 and 2, last one first.
    fn mixed_layout() -> LineLayout {
        let mut layout = make_layout(vec![
            glyph_at(0., 0),
            glyph_at(10., 1),
            glyph_at(20., 6),
            glyph_at(30., 4),
            glyph_at(40., 2),
        ]);
        layout.width = px(50.);
        layout.len = 8;
        layout
    }

    #[test]
    fn a_caret_in_right_to_left_text_is_where_the_character_starts() {
        let mut layout = make_layout(vec![glyph_at(0., 4), glyph_at(10., 2), glyph_at(20., 0)]);
        layout.width = px(30.);
        layout.len = 6;
        // The text starts at the right and ends at the left.
        let xs: Vec<f32> = [0, 2, 4, 6]
            .iter()
            .map(|&index| layout.x_for_index(index).into())
            .collect();
        assert_eq!(xs, [30., 20., 10., 0.]);

        let layout = mixed_layout();
        let xs: Vec<f32> = [0, 1, 2, 4, 6, 8]
            .iter()
            .map(|&index| layout.x_for_index(index).into())
            .collect();
        assert_eq!(xs, [0., 10., 50., 40., 30., 20.]);
    }

    #[test]
    fn a_press_in_right_to_left_text_lands_on_the_nearest_boundary() {
        let layout = mixed_layout();
        let indices: Vec<usize> = [-5., 2., 8., 12., 22., 28., 33., 44., 48., 60.]
            .iter()
            .map(|&x| layout.closest_index_for_x(px(x)))
            .collect();
        assert_eq!(indices, [0, 0, 1, 1, 8, 6, 6, 4, 2, 2]);
        // Every boundary is where a press on it lands.
        for index in [0, 1, 4, 6, 8] {
            assert_eq!(layout.closest_index_for_x(layout.x_for_index(index)), index);
        }
    }

    #[test]
    fn the_boundary_beside_one_is_the_next_on_screen() {
        let layout = mixed_layout();
        // The characters after "ab" are two bytes each.
        let boundary = |index: usize| index < 2 || index.is_multiple_of(2);
        let walk = |from: usize, left: bool| {
            let mut indices = vec![from];
            loop {
                let at = *indices.last().unwrap();
                let next = layout.index_beside(at, left, boundary).unwrap();
                if next == at {
                    return indices;
                }
                indices.push(next);
            }
        };
        // The carets from left to right are at 0, 1, 8 (x 20), 6, 4 and 2 (x 50).
        assert_eq!(walk(2, true), [2, 4, 6, 8, 1, 0]);
        assert_eq!(walk(0, false), [0, 1, 8, 6, 4, 2]);
        // A ligature of two characters, at 2 and 4, has a caret in its middle.
        let mut ligature = make_layout(vec![glyph_at(0., 6), glyph_at(10., 2), glyph_at(30., 0)]);
        ligature.width = px(40.);
        ligature.len = 8;
        assert_eq!(f32::from(ligature.x_for_index(4)), 20.);
        assert_eq!(
            ligature.index_beside(2, true, |index| index.is_multiple_of(2)),
            Some(4)
        );
        assert_eq!(
            ligature.index_beside(6, false, |index| index.is_multiple_of(2)),
            Some(4)
        );

        // A boundary the owner refuses is stepped over.
        assert_eq!(
            layout.index_beside(2, true, |index| boundary(index) && index != 4),
            Some(6)
        );

        let mut plain = make_layout(vec![glyph_at(0., 0), glyph_at(10., 1)]);
        plain.len = 2;
        assert_eq!(plain.index_beside(1, true, |_| true), None);
    }

    /// Three right-to-left letters at 0, 2 and 7 with a zero-width non-joiner at 4, as
    /// DirectWrite places it in Segoe UI: with no advance, moved 4px into the letter
    /// before it in the text, the one on its right.
    #[test]
    fn a_character_of_no_width_has_both_its_carets_between_its_neighbors() {
        let mut layout = make_layout(vec![
            glyph_at(0., 7),
            glyph_at(14., 4),
            glyph_at(10., 2),
            glyph_at(20., 0),
        ]);
        layout.width = px(30.);
        layout.len = 9;
        let xs: Vec<f32> = [0, 2, 4, 7, 9]
            .iter()
            .map(|&index| layout.x_for_index(index).into())
            .collect();
        assert_eq!(xs, [30., 20., 10., 10., 0.]);

        // The keys still stop on each side of it, in the order of the text.
        let boundary = |index: usize| [0, 2, 4, 7, 9].contains(&index);
        let walk = |from: usize, left: bool| {
            let mut indices = vec![from];
            loop {
                let at = *indices.last().unwrap();
                let next = layout.index_beside(at, left, boundary).unwrap();
                if next == at {
                    return indices;
                }
                indices.push(next);
            }
        };
        assert_eq!(walk(0, true), [0, 2, 4, 7, 9]);
        assert_eq!(walk(9, false), [9, 7, 4, 2, 0]);

        // A press lands on the nearer side of the letter under it.
        let indices: Vec<usize> = [2., 8., 12., 18., 22.]
            .iter()
            .map(|&x| layout.closest_index_for_x(px(x)))
            .collect();
        assert_eq!(indices, [9, 7, 4, 2, 2]);
    }

    #[test]
    fn left_to_right_text_keeps_its_positions() {
        let mut layout = make_layout(vec![glyph_at(0., 0), glyph_at(10., 1), glyph_at(20., 3)]);
        layout.width = px(30.);
        layout.len = 4;
        let xs: Vec<f32> = (0..=4)
            .map(|index| layout.x_for_index(index).into())
            .collect();
        assert_eq!(xs, [0., 10., 20., 20., 30.]);
        let indices: Vec<usize> = [-1., 4., 6., 14., 16., 24., 26., 99.]
            .iter()
            .map(|&x| layout.closest_index_for_x(px(x)))
            .collect();
        assert_eq!(indices, [0, 0, 1, 1, 3, 3, 4, 4]);
    }

    /// Where the characters of a range are, on the same kind of line: "ab", then a letter
    /// (2), a ligature of two letters (4 and 6) and a letter with a mark on it (8 and 10),
    /// from right to left, then "c" (12).
    #[test]
    fn the_characters_of_a_range_are_where_they_are_shown() {
        let text = "ab\u{633}\u{644}\u{627}\u{628}\u{650}c"; // سلابِ
        let line = LineLayout {
            len: text.len(),
            ..make_layout(vec![
                glyph_at(0., 0),
                glyph_at(10., 1),
                glyph_at(20., 8),
                glyph_at(30., 4),
                glyph_at(50., 2),
                glyph_at(60., 12),
            ])
        };
        let spans = |range: std::ops::Range<usize>| {
            let spans = line.spans(range, text).expect("a right-to-left line");
            spans
                .iter()
                .map(|(left, right)| (left.as_f32(), right.as_f32()))
                .collect::<Vec<_>>()
        };
        // Each letter, and the last one, whose end is on its left.
        assert_eq!(spans(2..4), [(50., 60.)]);
        assert_eq!(spans(8..12), [(20., 30.)]);
        // Half of the ligature each.
        assert_eq!(spans(4..6), [(40., 50.)]);
        assert_eq!(spans(6..8), [(30., 40.)]);
        // A letter without its mark is the whole letter; the mark alone has no place.
        assert_eq!(spans(8..10), [(20., 30.)]);
        assert_eq!(spans(10..12), []);
        // Over the edges of the right-to-left text, in two places until it is all there.
        assert_eq!(spans(0..4), [(0., 20.), (50., 60.)]);
        assert_eq!(spans(6..13), [(20., 40.), (60., 100.)]);
        assert_eq!(spans(0..13), [(0., 100.)]);
        assert_eq!(spans(3..3), []);

        // A line that all reads left to right answers with its carets.
        let line = LineLayout {
            len: 2,
            ..make_layout(vec![glyph_at(0., 0), glyph_at(10., 1)])
        };
        assert_eq!(line.spans(0..1, "ab"), None);
    }
}
