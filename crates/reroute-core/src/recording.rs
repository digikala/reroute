//! Which traffic is recorded: the apps, devices and hosts picked in the settings.
//!
//! Two lists of names. While the first is empty everything is recorded, otherwise only
//! what one of its names fits: picking an app and a host records the traffic of both.
//! What a name of the second list fits is never recorded. A name is an app or a device as
//! the flows show it, or a host, and may hold `*`. Traffic that is not recorded still goes
//! through the proxy and its rules, as it does while capture is paused.

use regex::Regex;

/// What becomes of a flow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Record,
    Leave,
    /// It depends on the app, whose name is not known yet.
    AskClient,
}

#[derive(Debug, Default)]
pub struct RecordFilter {
    only: Vec<Name>,
    never: Vec<Name>,
}

/// One name, as an app or device and as a host.
#[derive(Debug)]
struct Name {
    /// With its case: "claude" and "Claude" are two programs.
    client: Regex,
    host: Regex,
}

impl Name {
    fn new(name: &str) -> Option<Self> {
        Some(Self {
            client: wildcard(name, false)?,
            host: wildcard(name, true)?,
        })
    }

    fn fits_client(&self, client: &str) -> bool {
        self.client.is_match(client)
    }

    /// `host` may carry a port; a name without one means every port.
    fn fits_host(&self, host: &str) -> bool {
        self.host.is_match(host) || self.host.is_match(without_port(host))
    }
}

impl RecordFilter {
    pub fn new(only: &[String], never: &[String]) -> Self {
        let names = |list: &[String]| list.iter().filter_map(|name| Name::new(name)).collect();
        Self {
            only: names(only),
            never: names(never),
        }
    }

    /// What to do with a flow to `host`, whose app or device is `client` when known.
    pub fn verdict(&self, host: &str, client: Option<&str>) -> Verdict {
        let never_host = self.never.iter().any(|name| name.fits_host(host));
        let only_host = self.only.is_empty() || self.only.iter().any(|name| name.fits_host(host));
        if never_host {
            return Verdict::Leave;
        }
        let Some(client) = client else {
            return if only_host && self.never.is_empty() {
                Verdict::Record
            } else {
                Verdict::AskClient
            };
        };
        let never = self.never.iter().any(|name| name.fits_client(client));
        let only = only_host || self.only.iter().any(|name| name.fits_client(client));
        if only && !never {
            Verdict::Record
        } else {
            Verdict::Leave
        }
    }

    /// Whether `name`, an app, a device or a host, is never recorded.
    pub fn leaves_out(&self, name: &str) -> bool {
        self.never
            .iter()
            .any(|entry| entry.fits_client(name) || entry.fits_host(name))
    }
}

/// Whether one of the names in `list` fits `name`, an app, a device or a host.
pub fn names_it(list: &[String], name: &str) -> bool {
    list.iter()
        .filter_map(|entry| Name::new(entry))
        .any(|entry| entry.fits_client(name) || entry.fits_host(name))
}

/// `api.test:8443` without its port.
fn without_port(host: &str) -> &str {
    match host.rsplit_once(':') {
        Some((name, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => name,
        _ => host,
    }
}

/// Compiles an entry such as `*.apple.com` into a regex for the whole of a name. None for
/// an empty one.
pub(crate) fn wildcard(pattern: &str, ignore_case: bool) -> Option<Regex> {
    let pattern = pattern.trim();
    if pattern.is_empty() {
        return None;
    }
    let body: String = pattern
        .chars()
        .map(|c| {
            if c == '*' {
                ".*".to_string()
            } else {
                regex::escape(c.encode_utf8(&mut [0; 4]))
            }
        })
        .collect();
    let flags = if ignore_case { "(?i)" } else { "" };
    Regex::new(&format!("{flags}^{body}$")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use Verdict::*;

    fn filter(only: &[&str], never: &[&str]) -> RecordFilter {
        let list = |names: &[&str]| {
            names
                .iter()
                .map(|name| name.to_string())
                .collect::<Vec<_>>()
        };
        RecordFilter::new(&list(only), &list(never))
    }

    #[test]
    fn everything_is_recorded_until_something_is_picked() {
        let filter = filter(&[], &[]);
        assert_eq!(filter.verdict("api.test", Some("curl")), Record);
        // Without waiting for the app's name.
        assert_eq!(filter.verdict("api.test", None), Record);
        // Blank lines pick nothing.
        let blank = self::filter(&["", "  "], &[" "]);
        assert_eq!(blank.verdict("api.test", None), Record);
    }

    #[test]
    fn a_picked_app_and_a_picked_host_are_both_recorded() {
        let filter = filter(&["My App", "*.shop.test"], &[]);
        assert_eq!(filter.verdict("cdn.test", Some("My App")), Record);
        assert_eq!(filter.verdict("api.shop.test", Some("curl")), Record);
        assert_eq!(filter.verdict("cdn.test", Some("curl")), Leave);
        // The host says enough; for another one the app decides.
        assert_eq!(filter.verdict("api.shop.test", None), Record);
        assert_eq!(filter.verdict("cdn.test", None), AskClient);
    }

    #[test]
    fn never_wins_over_only() {
        let filter = filter(&["My App"], &["sentry.test", "mobileassetd"]);
        assert_eq!(filter.verdict("api.test", Some("My App")), Record);
        assert_eq!(filter.verdict("sentry.test", Some("My App")), Leave);
        assert_eq!(filter.verdict("sentry.test", None), Leave);

        let never = self::filter(&[], &["mobileassetd"]);
        assert_eq!(never.verdict("api.test", Some("mobileassetd")), Leave);
        assert_eq!(never.verdict("api.test", Some("curl")), Record);
        assert_eq!(never.verdict("api.test", None), AskClient);
    }

    #[test]
    fn a_host_fits_in_any_case_and_on_any_port_unless_one_is_named() {
        let any = filter(&["localhost", "API.test"], &[]);
        assert_eq!(any.verdict("localhost:8081", Some("node")), Record);
        assert_eq!(any.verdict("api.TEST", Some("node")), Record);
        let one = filter(&["localhost:8081"], &[]);
        assert_eq!(one.verdict("localhost:8081", Some("node")), Record);
        assert_eq!(one.verdict("localhost:3000", Some("node")), Leave);
    }

    #[test]
    fn an_app_fits_as_it_is_written() {
        let exact = filter(&["Claude"], &[]);
        assert_eq!(exact.verdict("a.test", Some("Claude")), Record);
        assert_eq!(exact.verdict("a.test", Some("claude")), Leave);
        assert_eq!(exact.verdict("a.test", Some("Claude Helper")), Leave);
        let family = filter(&["Claude*"], &[]);
        assert_eq!(family.verdict("a.test", Some("Claude Helper")), Record);
        // Punctuation in a name is only punctuation.
        let helper = filter(&["Code Helper (Plugin)"], &[]);
        assert_eq!(
            helper.verdict("a.test", Some("Code Helper (Plugin)")),
            Record
        );
    }

    #[test]
    fn a_device_is_picked_by_its_address() {
        let phone = filter(&["192.168.1.44"], &[]);
        assert_eq!(phone.verdict("api.test", Some("192.168.1.44")), Record);
        assert_eq!(phone.verdict("api.test", Some("192.168.1.45")), Leave);
    }

    #[test]
    fn a_list_names_what_its_patterns_cover() {
        let list = vec!["*.apple.com".to_string(), "curl".to_string()];
        assert!(names_it(&list, "bag.itunes.apple.com:443"));
        assert!(names_it(&list, "curl"));
        assert!(!names_it(&list, "api.test"));
    }
}
