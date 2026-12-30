//! Choosing what is recorded, as both UIs offer it: the entries in the menu of an app, a
//! device or a host, what each changes in the settings and what is said about it, and the
//! words of the live rules strip. No TypeScript counterpart. What a list means is in
//! `reroute_core::recording`.

use reroute_core::recording::names_it;
use reroute_core::Settings;

/// What a name in the sources stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Named {
    App,
    Device,
    Host,
}

impl Named {
    pub fn word(self) -> &'static str {
        match self {
            Named::App => "app",
            Named::Device => "device",
            Named::Host => "host",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordChange {
    /// Into the list of what is recorded.
    Pick,
    Unpick,
    /// Into the list of what is never recorded.
    LeaveOut,
    TakeBack,
}

/// An entry of the menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordChoice {
    pub label: String,
    pub change: RecordChange,
    /// Picked now; choosing it again takes it back.
    pub checked: bool,
}

/// The entry that opens the lists in the settings.
pub const EDIT_RECORDING: &str = "Choose what is recorded…";

/// What the menu of `name` offers. An entry that would change nothing is left out: a
/// pattern such as `*.apple.com` is edited in the settings, not by one of its hosts.
pub fn record_choices(settings: &Settings, name: &str, named: Named) -> Vec<RecordChoice> {
    let word = named.word();
    let choice = |label: String, change, checked| RecordChoice {
        label,
        change,
        checked,
    };
    let (only, never) = (&settings.record_only, &settings.record_never);
    if has(never, name) {
        return vec![choice(
            format!("Record this {word} again"),
            RecordChange::TakeBack,
            false,
        )];
    }
    if names_it(never, name) {
        return Vec::new();
    }
    let mut choices = Vec::new();
    if has(only, name) {
        choices.push(choice(
            format!("Record this {word}"),
            RecordChange::Unpick,
            true,
        ));
    } else if only.is_empty() {
        choices.push(choice(
            format!("Record only this {word}"),
            RecordChange::Pick,
            false,
        ));
    } else if !names_it(only, name) {
        choices.push(choice(
            format!("Also record this {word}"),
            RecordChange::Pick,
            false,
        ));
    }
    choices.push(choice(
        format!("Don't record this {word}"),
        RecordChange::LeaveOut,
        false,
    ));
    choices
}

/// The settings with the change made, and what to say once they are saved.
pub fn change_recording(
    settings: &Settings,
    name: &str,
    change: RecordChange,
) -> (Settings, String) {
    let mut next = settings.clone();
    let was_picking = !settings.record_only.is_empty();
    next.record_only.retain(|entry| entry != name);
    next.record_never.retain(|entry| entry != name);
    let said = match change {
        RecordChange::Pick => {
            next.record_only.push(name.to_string());
            if was_picking {
                format!("{name} is recorded too from now on")
            } else {
                format!("Only {name} is recorded from now on")
            }
        }
        RecordChange::Unpick if !next.record_only.is_empty() => {
            format!("{name} is not picked any more")
        }
        RecordChange::Unpick if next.record_never.is_empty() => {
            "Everything is recorded again".to_string()
        }
        RecordChange::Unpick => "Everything is recorded again but what is left out".to_string(),
        RecordChange::LeaveOut => {
            next.record_never.push(name.to_string());
            if was_picking && next.record_only.is_empty() {
                format!("{name} is not recorded from now on, everything else is")
            } else {
                format!("{name} is not recorded from now on")
            }
        }
        RecordChange::TakeBack if next.record_only.is_empty() => {
            format!("{name} is recorded again")
        }
        RecordChange::TakeBack => format!("{name} is not left out any more"),
    };
    (next, said)
}

/// What is recorded, in the live rules strip: "recording only 2, never 3".
pub fn recording_label(settings: Option<&Settings>) -> String {
    let (only, never) = settings.map_or((0, 0), |settings| {
        (settings.record_only.len(), settings.record_never.len())
    });
    match (only, never) {
        (0, 0) => "recording everything".to_string(),
        (only, 0) => format!("recording only {only}"),
        (0, never) => format!("recording all but {never}"),
        (only, never) => format!("recording only {only}, never {never}"),
    }
}

fn has(list: &[String], name: &str) -> bool {
    list.iter().any(|entry| entry == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(only: &[&str], never: &[&str]) -> Settings {
        let list = |names: &[&str]| names.iter().map(|name| name.to_string()).collect();
        Settings {
            record_only: list(only),
            record_never: list(never),
            ..Settings::default()
        }
    }

    fn labels(settings: &Settings, name: &str, named: Named) -> Vec<String> {
        record_choices(settings, name, named)
            .into_iter()
            .map(|choice| {
                let tick = if choice.checked { "✓ " } else { "" };
                format!("{tick}{}", choice.label)
            })
            .collect()
    }

    #[test]
    fn the_menu_offers_what_would_change_something() {
        let none = settings(&[], &[]);
        assert_eq!(
            labels(&none, "My App", Named::App),
            ["Record only this app", "Don't record this app"]
        );
        let picked = settings(&["My App", "*.shop.test"], &["ads.test", "*.apple.com"]);
        assert_eq!(
            labels(&picked, "My App", Named::App),
            ["✓ Record this app", "Don't record this app"]
        );
        assert_eq!(
            labels(&picked, "192.168.1.44", Named::Device),
            ["Also record this device", "Don't record this device"]
        );
        // Covered by a pattern already.
        assert_eq!(
            labels(&picked, "api.shop.test", Named::Host),
            ["Don't record this host"]
        );
        assert!(labels(&picked, "bag.apple.com", Named::Host).is_empty());
        assert_eq!(
            labels(&picked, "ads.test", Named::Host),
            ["Record this host again"]
        );
    }

    #[test]
    fn a_name_is_in_one_list_at_most() {
        let (next, said) = change_recording(&settings(&[], &["curl"]), "curl", RecordChange::Pick);
        assert_eq!(
            (next.record_only, next.record_never),
            (vec!["curl".into()], vec![])
        );
        assert_eq!(said, "Only curl is recorded from now on");

        let (next, said) =
            change_recording(&settings(&["curl"], &[]), "curl", RecordChange::LeaveOut);
        assert_eq!(
            (next.record_only, next.record_never),
            (vec![], vec!["curl".into()])
        );
        assert_eq!(said, "curl is not recorded from now on, everything else is");
    }

    #[test]
    fn what_is_said_is_what_happens() {
        let said = |only: &[&str], never: &[&str], change| {
            change_recording(&settings(only, never), "a.test", change).1
        };
        use RecordChange::*;
        assert_eq!(
            said(&["b"], &[], Pick),
            "a.test is recorded too from now on"
        );
        assert_eq!(
            said(&["a.test"], &[], Unpick),
            "Everything is recorded again"
        );
        assert_eq!(
            said(&["a.test"], &["c"], Unpick),
            "Everything is recorded again but what is left out"
        );
        assert_eq!(
            said(&["a.test", "b"], &[], Unpick),
            "a.test is not picked any more"
        );
        assert_eq!(
            said(&[], &[], LeaveOut),
            "a.test is not recorded from now on"
        );
        assert_eq!(said(&[], &["a.test"], TakeBack), "a.test is recorded again");
        assert_eq!(
            said(&["b"], &["a.test"], TakeBack),
            "a.test is not left out any more"
        );
    }

    #[test]
    fn the_strip_counts_what_was_chosen() {
        assert_eq!(recording_label(None), "recording everything");
        assert_eq!(
            recording_label(Some(&settings(&[], &[]))),
            "recording everything"
        );
        assert_eq!(
            recording_label(Some(&settings(&["a", "b"], &[]))),
            "recording only 2"
        );
        assert_eq!(
            recording_label(Some(&settings(&[], &["a"]))),
            "recording all but 1"
        );
        assert_eq!(
            recording_label(Some(&settings(&["a"], &["b", "c"]))),
            "recording only 1, never 2"
        );
    }
}
