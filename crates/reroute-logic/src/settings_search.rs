//! The items of the Connect and Settings page, as the command bar finds them by a word:
//! `mcp`, `proxy`, `ios`. No TypeScript counterpart. Pure: each UI says which of its
//! controls an item is and brings it into view.

use crate::command::Card;
use crate::platform::{IS_WINDOWS, OS, THIS_MACHINE, THIS_MACHINE_TITLE};

/// Something on the page that can be looked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsItem {
    ProxyPort,
    SystemProxy,
    Certificate,
    Agents,
    AgentsPort,
    AgentsAddress,
    AgentsCommand,
    AndroidProxy,
    AndroidCertificate,
    AndroidSnippet,
    IosCertificate,
    /// The steps for a real iPhone or iPad.
    IosDevice,
    AllowLan,
    IgnoreCertErrors,
    TraceLines,
    MaxFlows,
    /// Which apps, devices and hosts are recorded.
    Record,
    Skip,
    Theme,
    AutoCheck,
    CheckNow,
    UpdateServer,
    /// Not on Windows, where the command is not built.
    InstallCli,
}

/// Every item. Of those that match equally well, the earlier one is listed first, so the
/// ones asked for most lead.
const ITEMS: [SettingsItem; 23] = [
    SettingsItem::ProxyPort,
    SettingsItem::SystemProxy,
    SettingsItem::Certificate,
    SettingsItem::Agents,
    SettingsItem::AgentsPort,
    SettingsItem::AgentsAddress,
    SettingsItem::AgentsCommand,
    SettingsItem::AndroidProxy,
    SettingsItem::AndroidCertificate,
    SettingsItem::AndroidSnippet,
    SettingsItem::IosCertificate,
    SettingsItem::IosDevice,
    SettingsItem::AllowLan,
    SettingsItem::IgnoreCertErrors,
    SettingsItem::TraceLines,
    SettingsItem::MaxFlows,
    SettingsItem::Record,
    SettingsItem::Skip,
    SettingsItem::Theme,
    SettingsItem::AutoCheck,
    SettingsItem::CheckNow,
    SettingsItem::UpdateServer,
    SettingsItem::InstallCli,
];

/// The items the page has on this system.
pub fn settings_items() -> impl Iterator<Item = SettingsItem> {
    ITEMS
        .into_iter()
        .filter(|item| !(IS_WINDOWS && *item == SettingsItem::InstallCli))
}

/// Fewer letters than this name no setting: one letter would list half the page.
const MIN_LETTERS: usize = 2;

/// How many settings the bar lists at most.
const LIMIT: usize = 8;

/// Words that say nothing about which setting is meant.
const FILLER: [&str; 14] = [
    "a", "an", "and", "as", "at", "for", "from", "in", "of", "on", "or", "the", "to", "with",
];

impl SettingsItem {
    /// What it is, in the words of the page.
    pub fn title(self) -> String {
        match self {
            SettingsItem::ProxyPort => "Proxy port".into(),
            SettingsItem::SystemProxy => format!("Use Reroute as the {OS} proxy"),
            SettingsItem::Certificate => "Root certificate".into(),
            SettingsItem::Agents => format!("Let AI agents on {THIS_MACHINE} connect"),
            SettingsItem::AgentsPort => "Port for AI agents".into(),
            SettingsItem::AgentsAddress => "Address for AI agents".into(),
            SettingsItem::AgentsCommand => "Claude Code command".into(),
            SettingsItem::AndroidProxy => "Set proxy on a device".into(),
            SettingsItem::AndroidCertificate => "Push certificate to a device".into(),
            SettingsItem::AndroidSnippet => "Copy the network_security_config snippet".into(),
            SettingsItem::IosCertificate => "Install certificate on a simulator".into(),
            SettingsItem::IosDevice => "Connect a real iPhone or iPad".into(),
            SettingsItem::AllowLan => "Allow phones and other devices on the network".into(),
            SettingsItem::IgnoreCertErrors => "Ignore certificate errors of servers".into(),
            SettingsItem::TraceLines => "Accept trace lines from apps".into(),
            SettingsItem::MaxFlows => "Keep at most this many flows".into(),
            SettingsItem::Record => "Record: apps and hosts".into(),
            SettingsItem::Skip => "Skip: hosts left encrypted".into(),
            SettingsItem::Theme => "Theme".into(),
            SettingsItem::AutoCheck => "Check for updates automatically".into(),
            SettingsItem::CheckNow => "Check for updates now".into(),
            SettingsItem::UpdateServer => "Update server".into(),
            SettingsItem::InstallCli => "Install the reroute command".into(),
        }
    }

    /// The card it is in; None for the settings under the cards.
    pub fn card(self) -> Option<Card> {
        match self {
            SettingsItem::Certificate | SettingsItem::SystemProxy | SettingsItem::InstallCli => {
                Some(Card::Mac)
            }
            SettingsItem::Agents
            | SettingsItem::AgentsPort
            | SettingsItem::AgentsAddress
            | SettingsItem::AgentsCommand => Some(Card::Agents),
            SettingsItem::AndroidProxy
            | SettingsItem::AndroidCertificate
            | SettingsItem::AndroidSnippet => Some(Card::Android),
            SettingsItem::IosCertificate | SettingsItem::IosDevice => Some(Card::Ios),
            SettingsItem::ProxyPort
            | SettingsItem::MaxFlows
            | SettingsItem::AllowLan
            | SettingsItem::IgnoreCertErrors
            | SettingsItem::TraceLines
            | SettingsItem::Record
            | SettingsItem::Skip
            | SettingsItem::Theme
            | SettingsItem::AutoCheck
            | SettingsItem::CheckNow
            | SettingsItem::UpdateServer => None,
        }
    }

    /// Where on the page it is, as the bar says it beside the title.
    pub fn place(self) -> &'static str {
        match (self.card(), self) {
            (Some(Card::Mac), _) => THIS_MACHINE_TITLE,
            (Some(Card::Android), _) => "Android",
            (Some(Card::Ios), _) => "iOS",
            (Some(Card::Agents), _) => "AI agents · MCP",
            (None, SettingsItem::Record | SettingsItem::Skip) => "Settings",
            (
                None,
                SettingsItem::Theme
                | SettingsItem::AutoCheck
                | SettingsItem::CheckNow
                | SettingsItem::UpdateServer,
            ) => "Settings · Updates and look",
            (None, _) => "Settings · Engine",
        }
    }

    /// Other words it is looked for by. Words that are as likely looked for in the traffic
    /// (`path`, `model`, `add`) are left out: a setting comes before the traffic search.
    fn keywords(self) -> &'static str {
        match self {
            SettingsItem::ProxyPort => "9090 listen",
            SettingsItem::SystemProxy => "system network",
            SettingsItem::Certificate => "ca ssl tls https trust keychain fingerprint pem",
            SettingsItem::Agents => "delegate claude codex cursor llm",
            SettingsItem::AgentsPort => "delegate 9191",
            SettingsItem::AgentsAddress => "delegate url endpoint",
            SettingsItem::AgentsCommand => "delegate cli",
            SettingsItem::AndroidProxy => "phone emulator adb usb debugging wi-fi wifi 10.0.2.2",
            SettingsItem::AndroidCertificate => "phone emulator adb usb debugging ca ssl tls trust",
            SettingsItem::AndroidSnippet => "xml manifest debug build certificate ssl tls trust",
            SettingsItem::IosCertificate => "simulators xcode simctl iphone ipad ca ssl tls trust",
            SettingsItem::IosDevice => {
                "device phone proxy wi-fi wifi safari profile certificate ca ssl tls trust"
            }
            SettingsItem::AllowLan => "lan wi-fi wifi remote android ios iphone",
            SettingsItem::IgnoreCertErrors => "ssl tls self-signed staging insecure upstream",
            SettingsItem::TraceLines => "logs logging",
            SettingsItem::MaxFlows => "limit maximum history memory",
            SettingsItem::Record => "recording capture only never ignore exclude noise devices",
            SettingsItem::Skip => "ignore exclude bypass ssl tls pinning certificate passthrough",
            SettingsItem::Theme => "appearance dark light system contrast colors colours mode",
            SettingsItem::AutoCheck | SettingsItem::CheckNow => "version upgrade release",
            SettingsItem::UpdateServer => "version upgrade release",
            SettingsItem::InstallCli => "cli tui terminal",
        }
    }
}

/// The words of `text`, lower-cased: each as written (`wi-fi`), and the parts that
/// punctuation divides it into (`wi`, `fi`).
fn words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    for word in text.split_whitespace() {
        let word = word.to_lowercase();
        let parts = word
            .split(|c: char| !c.is_alphanumeric())
            .filter(|part| !part.is_empty() && *part != word)
            .map(str::to_string);
        words.extend(parts.collect::<Vec<_>>());
        words.push(word);
    }
    words.retain(|word| !FILLER.contains(&word.as_str()));
    words
}

/// How well one typed word fits an item, less being better: a whole word before the start
/// of one, and what the page says before the other words for it. None when it does not.
fn fit(typed: &str, shown: &[String], keywords: &[String]) -> Option<u32> {
    let among = |words: &[String]| {
        words
            .iter()
            .filter(|word| word.starts_with(typed))
            .map(|word| u32::from(word != typed))
            .min()
    };
    among(shown).or_else(|| among(keywords).map(|fit| fit + 2))
}

/// The settings a line of the command bar may mean, the best first. Every word typed must
/// start a word of the item, so text meant for the traffic (`api.shop.test`, `token`)
/// finds none.
pub fn matching_settings(line: &str) -> Vec<SettingsItem> {
    if line.trim().chars().count() < MIN_LETTERS {
        return Vec::new();
    }
    let typed: Vec<String> = line
        .split_whitespace()
        .map(str::to_lowercase)
        .filter(|word| !FILLER.contains(&word.as_str()))
        .collect();
    if typed.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(u32, SettingsItem)> = settings_items()
        .filter_map(|item| {
            let shown = words(&format!("{} {}", item.title(), item.place()));
            let keywords = words(item.keywords());
            let fits: Option<Vec<u32>> = typed
                .iter()
                .map(|word| fit(word, &shown, &keywords))
                .collect();
            Some((fits?.iter().sum(), item))
        })
        .collect();
    // Stable: equal fits stay in the order of `ITEMS`.
    found.sort_by_key(|(fit, _)| *fit);
    found.truncate(LIMIT);
    found.into_iter().map(|(_, item)| item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use SettingsItem::*;

    #[test]
    fn a_word_of_the_page_finds_its_items() {
        assert_eq!(
            matching_settings("MCP"),
            [Agents, AgentsPort, AgentsAddress, AgentsCommand]
        );
        assert_eq!(
            matching_settings("agents"),
            [Agents, AgentsPort, AgentsAddress, AgentsCommand]
        );
        assert_eq!(
            matching_settings("proxy"),
            [ProxyPort, SystemProxy, AndroidProxy, IosDevice]
        );
        assert_eq!(
            matching_settings("iOS")[..2],
            [IosCertificate, IosDevice],
            "the card's own items come before what only mentions iOS"
        );
        assert_eq!(matching_settings("theme"), [Theme]);
    }

    #[test]
    fn other_words_for_an_item_find_it_too() {
        for (typed, item) in [
            ("dark", Theme),
            ("lan", AllowLan),
            ("wifi", AllowLan),
            ("wi-fi", AllowLan),
            ("self-signed", IgnoreCertErrors),
            ("pinning", Skip),
            ("record", Record),
            ("recording", Record),
            ("ignore", Record),
            ("adb", AndroidProxy),
            ("claude", AgentsCommand),
            ("network_security_config", AndroidSnippet),
            ("version", AutoCheck),
        ] {
            assert!(matching_settings(typed).contains(&item), "{typed}");
        }
    }

    #[test]
    fn a_word_is_found_from_its_start_while_it_is_typed() {
        assert_eq!(matching_settings("prox")[0], ProxyPort);
        assert_eq!(matching_settings("certif")[0], Certificate);
        // A part in the middle of a word is no match.
        assert!(!matching_settings("ort").contains(&ProxyPort));
        // One letter lists nothing.
        assert!(matching_settings("p").is_empty());
        assert!(matching_settings(" ").is_empty());
    }

    #[test]
    fn every_word_typed_must_match() {
        assert_eq!(matching_settings("android proxy")[0], AndroidProxy);
        assert_eq!(matching_settings("ios certificate")[0], IosCertificate);
        assert_eq!(matching_settings("mcp port"), [AgentsPort]);
        // Filler words neither match nor stand in the way.
        assert_eq!(matching_settings("the port of the mcp"), [AgentsPort]);
        assert!(matching_settings("of the").is_empty());
        assert!(matching_settings("proxy banana").is_empty());
    }

    #[test]
    fn text_meant_for_the_traffic_finds_no_setting() {
        for text in [
            "token",
            "users",
            "api.shop.test",
            "mcp.claude.com",
            "proxy.example.com",
            "/v1/home",
            "application/json",
        ] {
            assert!(matching_settings(text).is_empty(), "{text}");
        }
    }

    #[test]
    fn every_item_is_listed_once_and_found_by_its_title() {
        let items: Vec<SettingsItem> = settings_items().collect();
        for (at, item) in items.iter().enumerate() {
            assert!(!items[..at].contains(item), "{item:?} is listed twice");
            assert_eq!(matching_settings(&item.title())[0], *item);
        }
        assert_eq!(items.contains(&InstallCli), !IS_WINDOWS);
    }
}
