//! Where the items the command bar finds (`logic::settings_search`) are on the page. Each
//! has a spot: it knows where it was laid out, and lights up when it is gone to. Going to
//! an item brings its spot to the middle of the screen and focuses its control.

use std::collections::HashMap;
use std::time::Duration;

use gpui::{
    canvas, div, point, prelude::*, px, AnyElement, App, Context, Div, FocusHandle, Focusable as _,
    Pixels, Task, Window,
};
use reroute_logic::settings_search::{settings_items, SettingsItem};

use super::parts::BoundsCell;
use super::ConnectScreen;
use crate::commands::connect_part;
use crate::model::ui::ConnectPart;
use crate::theme::Tokens;

/// How long an item stays lit after it was gone to.
const LIT: Duration = Duration::from_millis(1600);

struct Spot {
    /// Where the item is on the page when it is not scrolled. Kept free of the scroll
    /// offset, which can change more than once before the next frame draws it.
    place: BoundsCell,
    /// The focus of the item's button or switch. A field has its own.
    control: FocusHandle,
}

/// The item gone to last. It stays in the middle while the answers that arrive after it
/// (the certificate, the devices) grow the cards above it, until the page is scrolled or
/// the focus moves.
struct Held {
    item: SettingsItem,
    focus: FocusHandle,
    offset: Pixels,
}

pub(super) struct Spots {
    spots: HashMap<SettingsItem, Spot>,
    lit: Option<SettingsItem>,
    unlight: Option<Task<()>>,
    held: Option<Held>,
}

impl Spots {
    pub(super) fn new(cx: &App) -> Self {
        let spot = || Spot {
            place: BoundsCell::default(),
            control: cx.focus_handle(),
        };
        Self {
            spots: settings_items().map(|item| (item, spot())).collect(),
            lit: None,
            unlight: None,
            held: None,
        }
    }
}

impl ConnectScreen {
    /// What goes first in the element an item is drawn in (which must be `relative`): it
    /// takes no room, records the item's place and is its light.
    pub(super) fn spot(&self, item: SettingsItem, t: &Tokens) -> Div {
        div()
            .absolute()
            .inset(px(-6.))
            .rounded(px(6.))
            .when(self.spots.lit == Some(item), |this| {
                this.bg(t.signal_bg)
                    .border_1()
                    .border_color(t.signal_line)
                    .debug_selector(|| "connect-lit".into())
            })
            .children(
                self.spots
                    .spots
                    .get(&item)
                    .map(|spot| self.place_probe(&spot.place)),
            )
    }

    /// `bounds_probe`, for a place on the page: without the offset it was drawn at.
    fn place_probe(&self, place: &BoundsCell) -> impl IntoElement {
        let (place, scroll) = (place.clone(), self.scroll.clone());
        canvas(
            move |bounds, _, _| place.set(bounds - scroll.offset()),
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    }

    /// `element` with the item's spot behind it.
    pub(super) fn spotted(
        &self,
        item: SettingsItem,
        element: AnyElement,
        t: &Tokens,
    ) -> AnyElement {
        div()
            .relative()
            .child(self.spot(item, t))
            .child(element)
            .into_any_element()
    }

    /// The focus the item's button or switch is to take.
    pub(super) fn control(&self, item: SettingsItem) -> Option<&FocusHandle> {
        self.spots.spots.get(&item).map(|spot| &spot.control)
    }

    /// What the focus goes to: the item's control, or its card's heading while the page
    /// has none that can be used (no device is connected, the switch is busy).
    fn focus_of(&self, item: SettingsItem, window: &Window, cx: &App) -> FocusHandle {
        let inputs = &self.inputs;
        let control = match item {
            SettingsItem::ProxyPort => Some(inputs.port.focus_handle(cx)),
            SettingsItem::MaxFlows => Some(inputs.max_flows.focus_handle(cx)),
            SettingsItem::AgentsPort => Some(inputs.mcp_port.focus_handle(cx)),
            SettingsItem::UpdateServer => Some(inputs.endpoint.focus_handle(cx)),
            SettingsItem::Record => Some(inputs.record_only.focus_handle(cx)),
            SettingsItem::Skip => Some(inputs.skip.focus_handle(cx)),
            SettingsItem::Theme => Some(inputs.theme.focus_handle(cx)),
            _ => self.control(item).cloned(),
        };
        let headings = &self.headings;
        control
            .filter(|control| control.is_rendered(window))
            .unwrap_or_else(|| match item.card().map(connect_part) {
                Some(ConnectPart::Mac) => headings.mac.clone(),
                Some(ConnectPart::Android) => headings.android.clone(),
                Some(ConnectPart::Ios) => headings.ios.clone(),
                Some(ConnectPart::Agents) => headings.agents.clone(),
                _ => headings.settings.clone(),
            })
    }

    /// The scroll offset with the item in the middle of the screen, as near as the page's
    /// ends allow.
    fn offset_of(&self, item: SettingsItem) -> Option<Pixels> {
        let place = self.spots.spots.get(&item)?.place.get();
        let viewport = self.scroll.bounds();
        let middle = place.center().y - viewport.origin.y;
        let top = middle - viewport.size.height / 2.;
        Some(-top.clamp(px(0.), self.scroll.max_offset().y.max(px(0.))))
    }

    /// Brings the item into view, lights it and focuses it. Called after a frame that
    /// drew it.
    pub(super) fn go_to(
        &mut self,
        item: SettingsItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The settings under the cards exist once they are loaded; the request is acted
        // on again then.
        if item.card().is_none() && self.form(cx).is_none() {
            return;
        }
        let Some(offset) = self.offset_of(item) else {
            return;
        };
        self.scroll
            .set_offset(point(self.scroll.offset().x, offset));
        let focus = self.focus_of(item, window, cx);
        window.focus(&focus, cx);
        self.spots.held = Some(Held {
            item,
            focus,
            offset,
        });
        self.spots.lit = Some(item);
        self.spots.unlight = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(LIT).await;
            let _ = this.update(cx, |this, cx| {
                this.spots.lit = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// Part of every render: once it is on screen, the item gone to is put back in the
    /// middle if the page grew above it, and its control takes the focus if it was not
    /// there before.
    pub(super) fn hold_item(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.spots.held.is_none() {
            return;
        }
        cx.on_next_frame(window, |this, window, cx| {
            let Some(Held {
                item,
                focus,
                offset,
            }) = this.spots.held.take()
            else {
                return;
            };
            let now = this.scroll.offset();
            if !focus.is_focused(window) || (now.y - offset).abs() > px(1.) {
                return;
            }
            let next = this.offset_of(item).unwrap_or(offset);
            if (next - now.y).abs() > px(1.) {
                this.scroll.set_offset(point(now.x, next));
                cx.notify();
            }
            let control = this.focus_of(item, window, cx);
            window.focus(&control, cx);
            this.spots.held = Some(Held {
                item,
                focus: control,
                offset: next,
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::app::AppModel;
    use crate::model::ui::{Ui, View};
    use crate::views::tab_order::{settle, window_of};
    use crate::widgets::reveal::focused_bounds;
    use gpui::{Bounds, Entity, TestAppContext, VisualTestContext};
    use reroute_host::mcp::McpStatus;

    fn loaded() -> AppModel {
        AppModel {
            settings: Some(reroute_core::Settings::default()),
            mcp: Some(McpStatus {
                enabled: true,
                port: 9191,
                running: true,
                url: "http://127.0.0.1:9191/mcp".into(),
                error: None,
            }),
            ..AppModel::default()
        }
    }

    fn go(ui: &Entity<Ui>, item: SettingsItem, cx: &mut VisualTestContext) {
        ui.update(cx, |ui, cx| {
            ui.open_connect(Some(ConnectPart::Item(item)), cx)
        });
        settle(cx);
        settle(cx);
    }

    /// The focused control, the lit spot and the screen.
    fn seen(
        cx: &mut VisualTestContext,
    ) -> (Option<Bounds<Pixels>>, Bounds<Pixels>, Bounds<Pixels>) {
        let focused = cx.update(|window, cx| focused_bounds(window, cx));
        let lit = cx.debug_bounds("connect-lit").expect("an item is lit");
        let screen = cx.debug_bounds("connect-main").expect("Connect is shown");
        (focused, lit, screen)
    }

    /// In a small window, so that most of the page is off screen at first.
    #[gpui::test]
    fn every_item_comes_into_view_lit_with_its_control_focused(cx: &mut TestAppContext) {
        let (ui, _, cx) = window_of(loaded(), cx);
        cx.simulate_resize(gpui::size(px(700.), px(420.)));
        settle(cx);
        // "Check now" is for an address, and a test has none saved.
        go(&ui, SettingsItem::UpdateServer, cx);
        cx.simulate_input("https://updates.test/latest");
        let mut controls: Vec<(SettingsItem, FocusHandle)> = Vec::new();
        for item in settings_items() {
            go(&ui, item, cx);
            assert_eq!(ui.read_with(cx, |ui, _| ui.view), View::Connect);
            let (focused, lit, screen) = seen(cx);
            assert!(screen.contains(&lit.center()), "{item:?} is off screen");
            // It is where it belongs, so another frame does not move it.
            settle(cx);
            assert_eq!(seen(cx).1, lit, "{item:?} does not stay still");
            // The steps for a real iPhone are text; the simulators are only on a Mac.
            let text = item == SettingsItem::IosDevice
                || (cfg!(windows) && item == SettingsItem::IosCertificate);
            if text {
                assert!(focused.is_none(), "{item:?} has no control");
                continue;
            }
            let focused = focused.unwrap_or_else(|| panic!("{item:?} is not focused"));
            assert!(lit.contains(&focused.center()), "{item:?} lights elsewhere");
            let handle = cx.update(|window, cx| window.focused(cx).unwrap());
            for (other, control) in &controls {
                assert_ne!(
                    *control, handle,
                    "{item:?} focuses the control of {other:?}"
                );
            }
            controls.push((item, handle));
        }
        // The light goes out, and the focus stays.
        let focused = cx.update(|window, cx| window.focused(cx));
        cx.executor().advance_clock(LIT);
        settle(cx);
        assert!(cx.debug_bounds("connect-lit").is_none());
        assert_eq!(cx.update(|window, cx| window.focused(cx)), focused);
    }

    #[gpui::test]
    fn an_item_stays_in_view_when_a_card_above_it_grows(cx: &mut TestAppContext) {
        let (ui, app, cx) = window_of(loaded(), cx);
        cx.simulate_resize(gpui::size(px(500.), px(420.)));
        settle(cx);
        let grow = |lines: usize, cx: &mut VisualTestContext| {
            app.update(cx, |app, cx| {
                if let Some(mcp) = &mut app.mcp {
                    mcp.error = Some("The port is already in use. ".repeat(lines));
                }
                cx.notify();
            });
            settle(cx);
            settle(cx);
        };
        go(&ui, SettingsItem::AllowLan, cx);
        let (_, before, _) = seen(cx);
        grow(20, cx);
        let (_, after, _) = seen(cx);
        assert!((after.top() - before.top()).abs() <= px(1.));
        // Scrolled away by hand, it is let go.
        let screen = cx.debug_bounds("connect-main").unwrap();
        cx.simulate_event(gpui::ScrollEvent {
            position: screen.center(),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(80.))),
            ..gpui::ScrollEvent::default()
        });
        settle(cx);
        let (_, scrolled, _) = seen(cx);
        assert!(scrolled.top() > after.top() + px(40.));
        grow(40, cx);
        let (_, pushed, _) = seen(cx);
        assert!(pushed.top() > scrolled.top() + px(40.));
    }

    #[gpui::test]
    fn unsaved_settings_do_not_stand_between_two_items(cx: &mut TestAppContext) {
        let (ui, _, cx) = window_of(loaded(), cx);
        go(&ui, SettingsItem::ProxyPort, cx);
        cx.simulate_input("1");
        settle(cx);
        assert!(ui.read_with(cx, |ui, _| ui.has_leave_guard()));
        // By the command bar, as a person goes there.
        cx.simulate_keystrokes(&crate::actions::secondary("secondary-k"));
        settle(cx);
        cx.simulate_input("theme");
        cx.simulate_keystrokes("down enter");
        settle(cx);
        settle(cx);
        assert!(cx.debug_bounds("unsaved-save").is_none());
        assert!(ui.read_with(cx, |ui, _| ui.has_leave_guard()));
        let (focused, lit, _) = seen(cx);
        assert!(lit.contains(&focused.expect("the theme is focused").center()));
        // Anything that leaves the screen still asks.
        ui.update(cx, |ui, cx| ui.set_view(View::Capture, cx));
        settle(cx);
        assert!(cx.debug_bounds("unsaved-save").is_some());
    }
}
