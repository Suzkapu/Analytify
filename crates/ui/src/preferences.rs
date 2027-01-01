use crate::{Background, HomeWidget, Icon, Language, Palette};
use analytify_core::Capabilities;
use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use std::collections::BTreeMap;

/// A destination in the navigation. The names are saved, so never rename one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize, Deserialize)]
pub enum Feature {
    Stats,
    History,
    Playlists,
    Compare,
    Friends,
    Sharing,
    League,
}

impl Feature {
    pub const ALL: [Self; 7] = [
        Self::Stats,
        Self::History,
        Self::Playlists,
        Self::Friends,
        Self::Sharing,
        Self::Compare,
        Self::League,
    ];

    pub fn name(self, l: Language) -> &'static str {
        match self {
            Self::Stats => "Stats",
            Self::History => l.t("Verlauf", "History"),
            Self::Playlists => "Playlists",
            Self::Compare => l.t("Vergleich", "Compare"),
            Self::Friends => l.t("Freunde", "Friends"),
            Self::Sharing => l.t("Freigaben", "Sharing"),
            Self::League => "Song League",
        }
    }

    /// The heading of the page. The navigation uses the shorter name.
    pub fn title(self, l: Language) -> &'static str {
        match self {
            Self::History => l.t("Hörverlauf", "Listening history"),
            Self::Compare => l.t("Playlists vergleichen", "Compare playlists"),
            _ => self.name(l),
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::Stats => Icon::Stats,
            Self::History => Icon::History,
            Self::Playlists => Icon::Playlists,
            Self::Compare => Icon::Compare,
            Self::Friends => Icon::Friends,
            Self::Sharing => Icon::Sharing,
            Self::League => Icon::League,
        }
    }

    pub fn path(self) -> &'static str {
        match self {
            Self::Stats => "/stats",
            Self::History => "/history",
            Self::Playlists => "/playlists",
            Self::Compare => "/compare",
            Self::Friends => "/friends",
            Self::Sharing => "/sharing",
            Self::League => "/league",
        }
    }

    /// Destinations the source can't fill are not shown at all.
    pub fn available(self, can: Capabilities) -> bool {
        match self {
            Self::Stats => true,
            Self::History => can.history,
            Self::Playlists => can.playlists,
            Self::Compare => can.playlists && can.analysis,
            Self::Friends | Self::Sharing => can.online,
            Self::League => can.online && can.games,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Density {
    #[default]
    Normal,
    Compact,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Width {
    #[default]
    Auto,
    Centred,
    Full,
    TwoColumns,
}

/// How many cards share a line on a phone.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum PerRow {
    /// As many as fit at their usual size.
    #[default]
    Auto,
    Two,
    Three,
    Four,
    Five,
}

impl PerRow {
    pub const ALL: [Self; 5] = [Self::Auto, Self::Two, Self::Three, Self::Four, Self::Five];

    pub fn count(self) -> Option<u8> {
        match self {
            Self::Auto => None,
            Self::Two => Some(2),
            Self::Three => Some(3),
            Self::Four => Some(4),
            Self::Five => Some(5),
        }
    }

    pub fn name(self) -> String {
        self.count()
            .map_or_else(|| "Auto".into(), |count| count.to_string())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Glass {
    /// Saved under its own name, because “Full” used to be the look that is now called soft.
    #[serde(rename = "Clear")]
    Full,
    #[default]
    #[serde(alias = "Full")]
    Soft,
    Off,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum TextSize {
    #[default]
    Normal,
    Large,
    Larger,
}

/// Which earlier ranking Stats opens with.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum CompareStart {
    #[default]
    Off,
    Previous,
    WeekEarlier,
    MonthEarlier,
}

/// The layout choice for one feature. `None` follows the device default.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    #[serde(deserialize_with = "known_or_default")]
    pub density: Option<Density>,
    #[serde(deserialize_with = "known_or_default")]
    pub width: Width,
    #[serde(deserialize_with = "known_or_default")]
    pub per_row: Option<PerRow>,
}

/// Everything one device remembers about how Analytify looks and behaves.
/// Missing or unknown values fall back to the default, so older and newer versions can read it.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// `None` follows the device.
    #[serde(deserialize_with = "known_or_default")]
    pub language: Option<Language>,
    #[serde(deserialize_with = "known_or_default")]
    pub palette: Palette,
    #[serde(deserialize_with = "known_or_default")]
    pub background: Background,
    /// Switch between the two backgrounds below together with the system.
    pub follow_system: bool,
    #[serde(deserialize_with = "known_or_default")]
    pub day_background: Background,
    #[serde(deserialize_with = "known_or_default")]
    pub night_background: Background,
    #[serde(deserialize_with = "known_or_default")]
    pub density: Density,
    #[serde(deserialize_with = "known_or_default")]
    pub per_row: PerRow,
    /// Stats shows the first place larger than the others.
    pub highlight_first: bool,
    #[serde(deserialize_with = "known_layouts")]
    pub layouts: BTreeMap<Feature, Layout>,
    /// Order of the tabs on wide screens.
    #[serde(deserialize_with = "known_items")]
    pub tabs: Vec<Feature>,
    /// Order of the destinations on narrow screens. The first ones fill the bar.
    #[serde(deserialize_with = "known_items")]
    pub shortcuts: Vec<Feature>,
    /// Destinations that were taken out of the bar on narrow screens and stay under “More”.
    #[serde(deserialize_with = "known_items")]
    pub outside_bar: Vec<Feature>,
    #[serde(deserialize_with = "known_or_default")]
    pub compare_start: CompareStart,
    #[serde(deserialize_with = "known_or_default")]
    pub glass: Glass,
    #[serde(deserialize_with = "known_or_default")]
    pub text_size: TextSize,
    pub less_motion: bool,
    pub dots: bool,
    /// Features whose alerts are muted on this device.
    #[serde(deserialize_with = "known_items")]
    pub muted: Vec<Feature>,
    /// Single events that are switched off, by stable name.
    pub silent_events: Vec<String>,
    /// The league that opens first.
    pub favourite_league: Option<String>,
    /// Manual order of the playlist library, as playlist IDs.
    pub playlist_order: Vec<String>,
    #[serde(deserialize_with = "known_or_default")]
    pub widget: HomeWidget,
}

pub const SHORTCUTS: usize = 4;

impl Default for Preferences {
    fn default() -> Self {
        Self {
            language: None,
            palette: Palette::Spotify,
            background: Background::Dark,
            follow_system: false,
            day_background: Background::Light,
            night_background: Background::Dark,
            density: Density::Normal,
            per_row: PerRow::Auto,
            highlight_first: true,
            layouts: BTreeMap::new(),
            tabs: Feature::ALL.to_vec(),
            shortcuts: vec![
                Feature::Stats,
                Feature::History,
                Feature::Playlists,
                Feature::Friends,
            ],
            outside_bar: Vec::new(),
            compare_start: CompareStart::Off,
            glass: Glass::Soft,
            text_size: TextSize::Normal,
            less_motion: false,
            dots: true,
            muted: Vec::new(),
            silent_events: Vec::new(),
            favourite_league: None,
            playlist_order: Vec::new(),
            widget: HomeWidget::default(),
        }
    }
}

impl Preferences {
    /// Reads saved preferences. Anything unreadable becomes the default.
    pub fn parse(text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_default()
    }

    pub fn to_text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn layout(&self, feature: Feature) -> Layout {
        self.layouts.get(&feature).copied().unwrap_or_default()
    }

    pub fn density_of(&self, feature: Feature) -> Density {
        self.layout(feature).density.unwrap_or(self.density)
    }

    pub fn per_row_of(&self, feature: Feature) -> PerRow {
        self.layout(feature).per_row.unwrap_or(self.per_row)
    }

    pub fn active_background(&self, system_is_dark: bool) -> Background {
        match (self.follow_system, system_is_dark) {
            (false, _) => self.background,
            (true, true) => self.night_background,
            (true, false) => self.day_background,
        }
    }

    /// Tabs in the chosen order. A feature that is new since the last save goes to the end.
    pub fn ordered_tabs(&self) -> Vec<Feature> {
        complete(&self.tabs)
    }

    /// Destinations of the bottom bar in the chosen order, continued by those under “More”.
    pub fn ordered_shortcuts(&self) -> Vec<Feature> {
        complete(&self.shortcuts)
    }

    /// Splits the destinations into the bottom bar and the rest under “More”.
    pub fn mobile_split(&self, can: Capabilities) -> (Vec<Feature>, Vec<Feature>) {
        let all: Vec<_> = self
            .ordered_shortcuts()
            .into_iter()
            .filter(|f| f.available(can))
            .collect();
        let mut bar = all.clone();
        bar.retain(|f| !self.outside_bar.contains(f));
        if bar.is_empty() {
            bar.extend(all.first());
        }
        bar.truncate(places(all.len()));
        let more = all.into_iter().filter(|f| !bar.contains(f)).collect();
        (bar, more)
    }

    /// Whether the bottom bar can take one more destination.
    pub fn bar_has_room(&self, can: Capabilities) -> bool {
        let (bar, more) = self.mobile_split(can);
        bar.len() < places(bar.len() + more.len())
    }

    /// Puts a destination at the end of the bottom bar or takes it out. A full bar takes no more, and
    /// the last destination stays.
    pub fn set_in_bar(&mut self, can: Capabilities, feature: Feature, on: bool) {
        let (bar, more) = self.mobile_split(can);
        if on && more.contains(&feature) && self.bar_has_room(can) {
            let order: Vec<_> = bar.into_iter().chain([feature]).collect();
            // The bar can show one that was taken out, because nothing else was left.
            self.outside_bar.retain(|f| !order.contains(f));
            self.shortcuts = rearranged(&self.shortcuts, &order);
        } else if !on && bar.contains(&feature) && bar.len() > 1 {
            // Otherwise the next one from “More” would move up into the free place.
            for out in more.into_iter().chain([feature]) {
                if !self.outside_bar.contains(&out) {
                    self.outside_bar.push(out);
                }
            }
        }
    }

    pub fn is_muted(&self, feature: Feature) -> bool {
        self.muted.contains(&feature)
    }

    /// Muting keeps the single event choices, so turning alerts back on restores them.
    pub fn set_muted(&mut self, feature: Feature, muted: bool) {
        self.muted.retain(|f| *f != feature);
        if muted {
            self.muted.push(feature);
        }
    }

    pub fn event_on(&self, event: &str) -> bool {
        !self.silent_events.iter().any(|e| e == event)
    }

    pub fn set_event(&mut self, event: &str, on: bool) {
        self.silent_events.retain(|e| e != event);
        if !on {
            self.silent_events.push(event.into());
        }
    }
}

/// How many destinations fit into the bottom bar. Without a rest there is no need for “More”, so its
/// place is free.
fn places(count: usize) -> usize {
    if count <= SHORTCUTS + 1 {
        count
    } else {
        SHORTCUTS
    }
}

/// Moves one entry by one place. Does nothing at the ends.
pub fn shift<T>(list: &mut [T], index: usize, down: bool) {
    let target = if down {
        index + 1
    } else {
        index.wrapping_sub(1)
    };
    if index < list.len() && target < list.len() {
        list.swap(index, target);
    }
}

/// Puts some of the features into another order. All others keep their place between them.
pub fn rearranged(saved: &[Feature], order: &[Feature]) -> Vec<Feature> {
    let mut order_left = order.iter();
    complete(saved)
        .into_iter()
        .map(|feature| match order.contains(&feature) {
            true => *order_left.next().unwrap_or(&feature),
            false => feature,
        })
        .collect()
}

fn complete(saved: &[Feature]) -> Vec<Feature> {
    let mut out: Vec<Feature> = Vec::new();
    for feature in saved.iter().chain(&Feature::ALL) {
        if !out.contains(feature) {
            out.push(*feature);
        }
    }
    out
}

fn known<T: DeserializeOwned>(value: serde_json::Value) -> Option<T> {
    serde_json::from_value(value).ok()
}

fn known_or_default<'de, D: Deserializer<'de>, T: DeserializeOwned + Default>(
    input: D,
) -> Result<T, D::Error> {
    Ok(known(serde_json::Value::deserialize(input)?).unwrap_or_default())
}

fn known_items<'de, D: Deserializer<'de>>(input: D) -> Result<Vec<Feature>, D::Error> {
    let items = Vec::<serde_json::Value>::deserialize(input)?;
    Ok(items.into_iter().filter_map(known).collect())
}

fn known_layouts<'de, D: Deserializer<'de>>(
    input: D,
) -> Result<BTreeMap<Feature, Layout>, D::Error> {
    let items = BTreeMap::<String, serde_json::Value>::deserialize(input)?;
    Ok(items
        .into_iter()
        .filter_map(|(key, value)| Some((known(key.into())?, known(value)?)))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn everything() -> Capabilities {
        Capabilities {
            storage: Default::default(),
            history: true,
            playlists: true,
            copies: true,
            saved_rankings: true,
            genres: true,
            analysis: true,
            online: true,
            games: true,
        }
    }

    #[test]
    fn saved_preferences_come_back_unchanged() {
        let mut prefs = Preferences {
            palette: Palette::Iris,
            language: Some(Language::De),
            ..Default::default()
        };
        let layout = Layout {
            density: Some(Density::Compact),
            width: Width::TwoColumns,
            ..Default::default()
        };
        prefs.layouts.insert(Feature::Friends, layout);
        assert_eq!(Preferences::parse(&prefs.to_text()), prefs);
    }

    #[test]
    fn unknown_values_do_not_lose_the_rest() {
        let prefs = Preferences::parse(
            r#"{"palette":"Ocean","background":"Neon","tabs":["League","Podcasts"],"layouts":{"Podcasts":{},"Stats":{"width":"Full"}},"later":1}"#,
        );
        assert_eq!(prefs.palette, Palette::Ocean);
        assert_eq!(prefs.background, Background::Dark);
        assert_eq!(prefs.layout(Feature::Stats).width, Width::Full);
        assert_eq!(prefs.ordered_tabs()[..2], [Feature::League, Feature::Stats]);
        assert_eq!(prefs.ordered_tabs().len(), Feature::ALL.len());
        assert_eq!(Preferences::parse("broken"), Preferences::default());
    }

    #[test]
    fn a_feature_choice_survives_changes_to_the_default() {
        let mut prefs = Preferences::default();
        let layout = Layout {
            density: Some(Density::Compact),
            ..Default::default()
        };
        prefs.layouts.insert(Feature::Friends, layout);
        for density in [Density::Compact, Density::Normal] {
            prefs.density = density;
            assert_eq!(prefs.density_of(Feature::Friends), Density::Compact);
            assert_eq!(prefs.density_of(Feature::Stats), density);
        }
    }

    #[test]
    fn cards_in_a_row_follow_the_default_until_a_feature_has_its_own() {
        let mut prefs = Preferences::default();
        assert_eq!(prefs.per_row_of(Feature::Stats), PerRow::Auto);
        prefs.per_row = PerRow::Three;
        let layout = Layout {
            per_row: Some(PerRow::Five),
            ..Default::default()
        };
        prefs.layouts.insert(Feature::Stats, layout);
        assert_eq!(prefs.per_row_of(Feature::Stats), PerRow::Five);
        assert_eq!(prefs.per_row_of(Feature::History), PerRow::Three);
        assert_eq!(Preferences::parse(&prefs.to_text()), prefs);
        let counts = PerRow::ALL.map(PerRow::count);
        assert_eq!(counts, [None, Some(2), Some(3), Some(4), Some(5)]);
        let names = PerRow::ALL.map(PerRow::name);
        assert_eq!(names, ["Auto", "2", "3", "4", "5"]);
    }

    #[test]
    fn choices_from_before_keep_their_look() {
        let old = Preferences::parse(r#"{"palette":"Iris","layouts":{"Stats":{"width":"Full"}}}"#);
        assert_eq!(old.per_row_of(Feature::Stats), PerRow::Auto);
        assert!(old.highlight_first);
        let odd = Preferences::parse(r#"{"palette":"Iris","per_row":"Ninety"}"#);
        assert_eq!((odd.palette, odd.per_row), (Palette::Iris, PerRow::Auto));
    }

    /// “Full” was the look that is called “Soft” now, and the weaker one is gone.
    #[test]
    fn glass_starts_soft_and_saved_choices_do_not_get_stronger() {
        assert_eq!(Preferences::default().glass, Glass::Soft);
        for (saved, now) in [
            ("Full", Glass::Soft),
            ("Soft", Glass::Soft),
            ("Off", Glass::Off),
        ] {
            let prefs = Preferences::parse(&format!(r#"{{"glass":"{saved}"}}"#));
            assert_eq!(prefs.glass, now, "{saved}");
        }
        for glass in [Glass::Full, Glass::Soft, Glass::Off] {
            let prefs = Preferences {
                glass,
                ..Default::default()
            };
            assert_eq!(Preferences::parse(&prefs.to_text()).glass, glass);
        }
    }

    #[test]
    fn every_destination_is_reachable_on_a_phone() {
        let mut prefs = Preferences {
            shortcuts: vec![Feature::League, Feature::Stats],
            ..Default::default()
        };
        let (bar, more) = prefs.mobile_split(everything());
        assert_eq!(bar[..2], [Feature::League, Feature::Stats]);
        assert_eq!((bar.len(), more.len()), (4, 3));

        prefs.shortcuts = Preferences::default().shortcuts;
        let small = Capabilities {
            history: true,
            ..Default::default()
        };
        assert_eq!(
            prefs.mobile_split(small),
            (vec![Feature::Stats, Feature::History], vec![])
        );
    }

    fn only(history: bool, playlists: bool) -> Capabilities {
        Capabilities {
            history,
            playlists,
            ..Default::default()
        }
    }

    #[test]
    fn a_destination_leaves_the_bar_and_nothing_takes_its_place() {
        use Feature::*;
        let mut prefs = Preferences::default();
        assert!(!prefs.bar_has_room(everything()));
        prefs.set_in_bar(everything(), History, false);
        assert_eq!(
            prefs.mobile_split(everything()),
            (
                vec![Stats, Playlists, Friends],
                vec![History, Sharing, Compare, League]
            )
        );
        assert!(prefs.bar_has_room(everything()));
        assert_eq!(Preferences::parse(&prefs.to_text()), prefs);

        // It comes back at the end, before those that stay under “More”.
        prefs.set_in_bar(everything(), League, true);
        let (bar, more) = prefs.mobile_split(everything());
        assert_eq!(bar, [Stats, Playlists, Friends, League]);
        assert_eq!(more, [History, Sharing, Compare]);
        assert!(!prefs.bar_has_room(everything()));
    }

    #[test]
    fn a_full_bar_and_the_last_destination_stay_as_they_are() {
        use Feature::*;
        let mut prefs = Preferences::default();
        prefs.set_in_bar(everything(), League, true);
        assert_eq!(prefs, Preferences::default());

        let can = only(true, false);
        prefs.set_in_bar(can, Stats, false);
        assert_eq!(prefs.mobile_split(can), (vec![History], vec![Stats]));
        let before = prefs.clone();
        prefs.set_in_bar(can, History, false);
        assert_eq!(prefs, before);
    }

    /// With Spotify there are three destinations, and all of them fit.
    #[test]
    fn a_bar_with_room_for_everything_can_still_be_shorter() {
        use Feature::*;
        let can = only(true, true);
        let mut prefs = Preferences::default();
        prefs.set_in_bar(can, Stats, false);
        assert_eq!(
            prefs.mobile_split(can),
            (vec![History, Playlists], vec![Stats])
        );
        prefs.set_in_bar(can, Stats, true);
        assert_eq!(
            prefs.mobile_split(can),
            (vec![History, Playlists, Stats], vec![])
        );
        // The others were never taken out.
        assert_eq!(prefs.mobile_split(everything()).0.len(), 4);
    }

    /// Without a fifth place for “More”, the fifth destination can have it.
    #[test]
    fn five_destinations_fit_without_more() {
        use Feature::*;
        let can = Capabilities {
            online: true,
            ..only(true, true)
        };
        let mut prefs = Preferences::default();
        assert_eq!(prefs.mobile_split(can).0.len(), 5);
        assert!(!prefs.bar_has_room(can));
        prefs.set_in_bar(can, Playlists, false);
        assert!(prefs.bar_has_room(can));
        prefs.set_in_bar(can, Playlists, true);
        assert_eq!(
            prefs.mobile_split(can),
            (vec![Stats, History, Friends, Sharing, Playlists], vec![])
        );
    }

    /// Another source can offer only what was taken out before.
    #[test]
    fn the_bar_is_never_empty() {
        let prefs = Preferences {
            outside_bar: vec![Feature::Stats, Feature::History],
            ..Default::default()
        };
        assert_eq!(
            prefs.mobile_split(only(true, false)),
            (vec![Feature::Stats], vec![Feature::History])
        );
    }

    #[test]
    fn adding_to_a_bar_that_only_shows_its_last_resort_keeps_both() {
        let can = only(true, false);
        let mut prefs = Preferences {
            outside_bar: vec![Feature::Stats, Feature::History],
            ..Default::default()
        };
        prefs.set_in_bar(can, Feature::History, true);
        assert_eq!(
            prefs.mobile_split(can),
            (vec![Feature::Stats, Feature::History], vec![])
        );
    }

    /// Pages that the source can't fill keep their place for the day they can be used.
    #[test]
    fn arranging_the_pages_that_exist_leaves_the_others_where_they_are() {
        use Feature::*;
        let saved = [Stats, Friends, History, League, Playlists];
        let full = rearranged(&saved, &[Playlists, Stats, History]);
        assert_eq!(full[..5], [Playlists, Friends, Stats, League, History]);
        assert_eq!(full.len(), Feature::ALL.len());
        assert_eq!(rearranged(&full, &[Playlists, Stats, History]), full);
    }

    #[test]
    fn comparing_playlists_needs_playlists_and_analysis() {
        for (playlists, analysis) in [(true, true), (true, false), (false, true)] {
            let can = Capabilities {
                playlists,
                analysis,
                ..Default::default()
            };
            assert_eq!(Feature::Compare.available(can), playlists && analysis);
        }
    }

    #[test]
    fn a_source_can_allow_friends_without_games() {
        let mut can = everything();
        can.games = false;
        assert!(Feature::Friends.available(can));
        assert!(!Feature::League.available(can));
        // Playing together needs a server.
        can.games = true;
        assert!(Feature::League.available(can));
        can.online = false;
        assert!(!Feature::League.available(can));
    }

    #[test]
    fn muting_keeps_the_event_choices() {
        let mut prefs = Preferences::default();
        prefs.set_event("friends.accepted", false);
        prefs.set_muted(Feature::Friends, true);
        prefs.set_muted(Feature::Friends, false);
        assert!(!prefs.event_on("friends.accepted"));
        assert!(prefs.event_on("friends.request"));
        assert!(!prefs.is_muted(Feature::Friends));
    }

    #[test]
    fn headings_say_more_than_the_navigation_only_where_it_is_short() {
        let differ: Vec<_> = Feature::ALL
            .into_iter()
            .filter(|f| f.title(Language::En) != f.name(Language::En))
            .map(|f| f.title(Language::En))
            .collect();
        assert_eq!(differ.len(), 2);
        assert!(differ.contains(&"Listening history"));
        assert!(differ.contains(&"Compare playlists"));
    }

    #[test]
    fn shifting_stops_at_the_ends() {
        let mut list = [1, 2, 3];
        shift(&mut list, 0, false);
        shift(&mut list, 2, true);
        assert_eq!(list, [1, 2, 3]);
        shift(&mut list, 0, true);
        assert_eq!(list, [2, 1, 3]);
    }
}
