//! Puts the parts together, for every size.

use crate::parts::{Chart, Colors, Design, Frame, Kind, Part, Picture, View, Widget};
use analytify_core::{
    Art, Artist, Date, GenreShare, GenreShares, Movement, Period, Play, PlayLog, Ranked, Ranking,
    Track, genre_shares, movements,
};
use analytify_ui::{Language, Preferences, WidgetList};

/// More rows than this make the widget slow to draw, and nobody scrolls that far on a home screen.
const ROWS: usize = 15;
/// The same for sizes that show little of each row. All sizes of a widget are sent at once, and Android
/// has a limit for that.
const SHORT: usize = 10;
/// Days in the chart of plays.
const DAYS: i32 = 7;

/// A list as it is now, and about a week ago if that day was saved.
#[derive(Clone)]
pub struct Listed<T> {
    pub now: Ranking<T>,
    pub earlier: Option<Ranking<T>>,
}

/// What there is to show.
pub struct Music {
    /// For each period that arrived.
    pub songs: Vec<Listed<Track>>,
    pub artists: Vec<Listed<Artist>>,
    pub log: Option<PlayLog>,
    pub today: Date,
    /// Whether shares of genres may be shown.
    pub genres: bool,
    /// Whether everything is invented.
    pub sample: bool,
}

/// A list in a period. What was played last has none, so there it does not matter.
type Show = (WidgetList, Period);

fn name((list, period): Show) -> String {
    match list {
        WidgetList::Plays => "Plays".into(),
        _ => format!("{list:?}-{period:?}"),
    }
}

/// Puts the parts together and collects their pictures on the way.
struct Builder<'a> {
    music: &'a Music,
    l: Language,
    highlight: bool,
    /// Everything that can be shown, in the order of touches.
    shows: Vec<Show>,
    pictures: Vec<Picture>,
}

impl Builder<'_> {
    fn picture(&mut self, art: &Art) -> Vec<usize> {
        let picture = Picture::new(art);
        let known = self.pictures.iter().position(|p| p.file == picture.file);
        vec![known.unwrap_or_else(|| {
            self.pictures.push(picture);
            self.pictures.len() - 1
        })]
    }

    /// The rows of a list from one place to another. There can be fewer.
    fn rows(&mut self, show: Show, kind: Kind, from: usize, to: usize) -> Vec<Part> {
        let music = self.music;
        let places = (from..=to.min(ROWS)).map(|rank| (rank, rank - 1));
        match show.0 {
            WidgetList::Songs => {
                let (songs, moves) = of(&music.songs, show.1);
                let songs = places.filter_map(|(rank, at)| Some((rank, songs.get(at)?)));
                songs
                    .map(|(rank, song)| Part {
                        label: self.movement(moves.get(rank - 1)),
                        detail: Some(song.artist_names()),
                        rank: Some(rank),
                        pictures: self.picture(&song.album.art),
                        link: song.url.clone(),
                        ..Part::titled(kind, &song.title)
                    })
                    .collect()
            }
            WidgetList::Artists => {
                let (artists, moves) = of(&music.artists, show.1);
                let artists = places.filter_map(|(rank, at)| Some((rank, artists.get(at)?)));
                artists
                    .map(|(rank, artist)| Part {
                        label: self.movement(moves.get(rank - 1)),
                        rank: Some(rank),
                        pictures: self.picture(&artist.art),
                        round: true,
                        link: artist.url.clone(),
                        ..Part::titled(kind, &artist.name)
                    })
                    .collect()
            }
            WidgetList::Genres => {
                let shares = self.shares(show.1);
                let shares = places.filter_map(|(rank, at)| Some((rank, shares.get(at)?)));
                shares
                    .map(|(rank, share)| Part {
                        label: Some(percent(share)),
                        rank: Some(rank),
                        chart: Some(Chart::Ring(share.exact)),
                        ..Part::titled(kind, self.genre(share))
                    })
                    .collect()
            }
            WidgetList::Plays => {
                let plays = music
                    .log
                    .iter()
                    .flat_map(|log| &log.plays)
                    .collect::<Vec<_>>();
                let plays = places.filter_map(|(_, at)| plays.get(at));
                plays
                    .map(|play| Part {
                        detail: Some(play.track.artist_names()),
                        label: Some(self.time(play)),
                        pictures: self.picture(&play.track.album.art),
                        link: play.track.url.clone(),
                        ..Part::titled(kind, &play.track.title)
                    })
                    .collect()
            }
        }
    }

    /// The genres of a period by their share, or nothing if an answer is missing.
    fn shares(&self, period: Period) -> Vec<GenreShare> {
        let found = self.music.artists.iter().find(|of| of.now.period == period);
        match found.map(|artists| genre_shares(&artists.now)) {
            Some(GenreShares::Complete(mut shares)) if self.music.genres => {
                // Artists without one are no one's top genre, however many there are.
                shares.sort_by_key(|share| share.name.is_none());
                shares
            }
            _ => Vec::new(),
        }
    }

    fn genre(&self, share: &GenreShare) -> String {
        let unknown = self.l.t("Ohne Genre", "Unknown");
        share.name.clone().unwrap_or_else(|| unknown.into())
    }

    fn movement(&self, movement: Option<&Movement>) -> Option<String> {
        match movement? {
            Movement::Up { by, .. } => Some(format!("↑ {by}")),
            Movement::Down { by, .. } => Some(format!("↓ {by}")),
            Movement::New => Some(self.l.t("Neu", "New").into()),
            Movement::Same | Movement::Unknown => None,
        }
    }

    /// The plays of each of the last days, as the history counts them. A day that was not recorded as
    /// a whole has no number. Empty if there are not two days to compare.
    fn days(&self) -> Vec<Part> {
        let log = self.music.log.as_ref().expect("only shown with plays");
        let since = log.since().expect("the first play has a day");
        let gaps: Vec<_> = log.gap_days().collect();
        let count = |day: Date| {
            let known = day > since && !gaps.contains(&day);
            known.then(|| log.plays.iter().filter(|play| play.at.date == day).count())
        };
        let days = (1 - DAYS..=0).map(|back| self.music.today.plus(back));
        let days: Vec<_> = days.map(|day| (day, count(day))).collect();
        let most = days
            .iter()
            .filter_map(|(_, count)| *count)
            .max()
            .unwrap_or(0);
        if days.iter().filter(|(_, count)| count.is_some()).count() < 2 || most == 0 {
            return Vec::new();
        }
        let day = |(day, count): (Date, Option<usize>)| {
            let name = self.l.weekday(day.weekday()).chars();
            Part {
                label: Some(count.map_or("–".into(), |count| count.to_string())),
                chart: Some(Chart::Bar(count.unwrap_or(0) as f64 / most as f64)),
                ..Part::titled(Kind::Day, name.take(2).collect::<String>())
            }
        };
        vec![Part::holding(
            Kind::Tiles,
            days.into_iter().map(day).collect(),
        )]
    }

    /// What the numbers over the days are.
    fn per_day(&self) -> &'static str {
        self.l.t("Wiedergaben pro Tag", "Plays per day")
    }

    /// The time for today, the day for anything before.
    fn time(&self, play: &Play) -> String {
        if play.at.date == self.music.today {
            format!("{:02}:{:02}", play.at.minute / 60, play.at.minute % 60)
        } else {
            self.l.day(play.at.date)
        }
    }

    /// Only pictures. Their names are for screen readers.
    fn covers(&mut self, show: Show, kind: Kind, from: usize, to: usize) -> Vec<Part> {
        let rows = self.rows(show, kind, from, to).into_iter();
        rows.map(|row| Part {
            title: Some(
                [row.title, row.detail]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            pictures: row.pictures,
            round: row.round,
            ..Part::new(kind)
        })
        .collect()
    }

    /// The first place in a small size. A touch opens the app, because nothing else there does.
    fn first(&mut self, show: Show, kind: Kind) -> Part {
        let first = self.rows(show, kind, 1, 1).swap_remove(0);
        // The first genre only means something next to the others.
        let whole = show.0 == WidgetList::Genres;
        Part {
            chart: whole.then(|| self.donut(show)),
            detail: first.detail.or(first.label.filter(|_| whole)),
            rank: None,
            label: None,
            link: None,
            ..first
        }
    }

    fn donut(&self, show: Show) -> Chart {
        let shares = self.shares(show.1);
        Chart::Donut(shares.iter().take(5).map(|share| share.exact).collect())
    }

    /// The list from one place on. `fits` of it are always visible.
    fn list(&mut self, show: Show, kind: Kind, from: usize, fits: usize) -> Vec<Part> {
        let parts = match kind {
            Kind::Row => self.rows(show, kind, from, ROWS),
            Kind::Stacked => self.covers(show, kind, from, SHORT),
            _ => self.rows(show, kind, from, SHORT),
        };
        if parts.is_empty() {
            return parts;
        }
        vec![Part {
            fits: Some(fits),
            ..Part::holding(Kind::List, parts)
        }]
    }

    /// What a single entry is, for sizes without room for more.
    fn single(&self, show: Show) -> &'static str {
        match show.0 {
            WidgetList::Songs => self.l.t("Top-Song", "Top song"),
            WidgetList::Artists => self.l.t("Top-Artist", "Top artist"),
            WidgetList::Genres => self.l.t("Top-Genre", "Top genre"),
            WidgetList::Plays => self.l.t("Zuletzt", "Latest"),
        }
    }

    /// The period. Invented music says so everywhere.
    fn origin(&self, show: Show) -> Option<String> {
        let sample = self.music.sample.then(|| self.l.t("Beispiel", "Sample"));
        let period = (show.0 != WidgetList::Plays).then(|| self.l.period(show.1));
        let words: Vec<_> = sample.into_iter().chain(period).collect();
        (!words.is_empty()).then(|| words.join(" · "))
    }

    /// The same list in the next period.
    fn other_period(&self, show: Show) -> Option<String> {
        let same: Vec<_> = self.shows.iter().filter(|s| s.0 == show.0).collect();
        let at = same.iter().position(|s| **s == show)?;
        let next = *same[(at + 1) % same.len()];
        (next != show).then(|| name(next))
    }

    /// The next list, in the same period if there is one.
    fn other_list(&self, show: Show) -> Option<String> {
        let mut lists: Vec<_> = self.shows.iter().map(|s| s.0).collect();
        lists.dedup();
        let at = lists.iter().position(|list| *list == show.0)?;
        let next = lists[(at + 1) % lists.len()];
        (next != show.0).then(|| name(self.beside(next, show.1)))
    }

    /// Another list next to this period.
    fn beside(&self, list: WidgetList, period: Period) -> Show {
        let mut all = self.shows.iter().filter(|s| s.0 == list);
        let same = all.clone().find(|s| s.1 == period);
        *same
            .or(all.next())
            .expect("only lists with something to show")
    }

    fn heading(&self, show: Show) -> Part {
        Part {
            detail: self.origin(show),
            logo: true,
            turn: self.other_list(show),
            span: self.other_period(show),
            ..Part::titled(Kind::Heading, show.0.name(self.l))
        }
    }

    /// A heading without room for the period.
    fn short_heading(&self, show: Show) -> Part {
        Part {
            detail: None,
            span: None,
            title: Some(self.single(show).into()),
            ..self.heading(show)
        }
    }

    fn caption(&self, show: Show, words: &str) -> Part {
        Part {
            title: (show.0 != WidgetList::Plays).then(|| words.into()),
            ..Part::new(Kind::Caption)
        }
    }

    fn line(&mut self, show: Show, kind: Kind) -> Part {
        let origin = self.origin(show).filter(|_| kind == Kind::LineWide);
        let words = [Some(self.single(show).to_string()), origin];
        Part {
            label: Some(words.into_iter().flatten().collect::<Vec<_>>().join(" · ")),
            ..self.first(show, kind)
        }
    }

    fn mosaic(&mut self, show: Show) -> Part {
        let kind = Kind::Mosaic;
        if show.0 == WidgetList::Genres {
            return Part {
                chart: Some(self.donut(show)),
                ..Part::new(kind)
            };
        }
        let covers = self.covers(show, kind, 1, 6).into_iter();
        Part {
            pictures: covers.flat_map(|cover| cover.pictures).collect(),
            ..Part::new(kind)
        }
    }

    /// The heading and the list, with the first place on a coloured surface if that is wanted. Plays
    /// have no places, so there the days come first. `fits` counts rows next to the coloured surface.
    fn ranking(&mut self, show: Show, fits: usize) -> Vec<Part> {
        let mut parts = vec![self.heading(show)];
        let highlight = self.highlight && show.0 != WidgetList::Plays;
        if highlight {
            parts.extend(self.rows(show, Kind::Hero, 1, 1));
            parts.extend(self.list(show, Kind::Row, 2, fits));
            return parts;
        }
        let days = match show.0 {
            WidgetList::Plays => self.days(),
            _ => Vec::new(),
        };
        let fits = if days.is_empty() { fits + 1 } else { fits };
        if !days.is_empty() && !self.music.sample {
            parts[0].detail = Some(self.per_day().into());
        }
        parts.extend(days);
        parts.extend(self.list(show, Kind::Row, 1, fits));
        parts
    }

    /// The other lists in short, each with its name.
    fn others(&mut self, show: Show, count: usize, tiles: usize) -> Vec<Part> {
        let mut lists: Vec<_> = self.shows.iter().map(|s| s.0).collect();
        lists.dedup();
        let lists = lists.into_iter().filter(|list| *list != show.0);
        let lists = lists.take(count);
        let mut parts = Vec::new();
        for list in lists {
            let other = self.beside(list, show.1);
            let days = match list {
                WidgetList::Plays => self.days(),
                _ => Vec::new(),
            };
            let title = match days.is_empty() {
                true => list.name(self.l),
                false => self.per_day(),
            };
            parts.push(Part {
                turn: Some(name(other)),
                ..Part::titled(Kind::Subheading, title)
            });
            if !days.is_empty() {
                parts.extend(days);
            } else if list == WidgetList::Plays {
                parts.extend(self.rows(other, Kind::Row, 1, 2));
            } else {
                let rows = self.rows(other, Kind::Tile, 1, tiles).into_iter();
                let tiles = rows.map(|row| Part {
                    detail: None,
                    label: None,
                    rank: None,
                    ..row
                });
                parts.push(Part::holding(Kind::Tiles, tiles.collect()));
            }
        }
        parts
    }

    /// Two lists beside each other. `None` if there is only one.
    fn both(&mut self, show: Show, fits: usize) -> Option<Vec<Part>> {
        let other = self.shows.iter().find(|s| s.0 != show.0)?.0;
        let other = self.beside(other, show.1);
        let mut left = vec![self.heading(show)];
        left.extend(self.list(show, Kind::Row, 1, fits));
        let mut right = vec![Part {
            turn: Some(name(other)),
            ..Part::titled(Kind::Heading, other.0.name(self.l))
        }];
        right.extend(self.list(other, Kind::Row, 1, fits));
        Some(columns(left, right))
    }

    fn view(&mut self, show: Show) -> View {
        View {
            name: name(show),
            designs: self.designs(show),
        }
    }

    /// Every size of one view.
    fn designs(&mut self, show: Show) -> Vec<Design> {
        let mut designs = Vec::new();
        let mut add = |width, height, frame, parts| {
            designs.push(Design {
                width,
                height,
                frame,
                parts,
            });
        };
        // A cell is 57 to 74 wide and at least 85 high on most phones, see the tests.
        let mut cover = self.covers(show, Kind::Cover, 1, 1);
        if show.0 == WidgetList::Genres {
            cover = vec![Part {
                detail: None,
                ..self.first(show, Kind::Cover)
            }];
        }
        cover.push(self.caption(show, "#1"));
        add(40, 56, Frame::Slim, cover);
        let mut stack = vec![self.caption(show, "Top")];
        // Shares say nothing without their names, so the genres stay one picture.
        match show.0 {
            WidgetList::Genres => stack.push(self.first(show, Kind::Cover)),
            _ => stack.extend(self.list(show, Kind::Stacked, 1, 2)),
        }
        add(40, 150, Frame::Slim, stack);
        add(110, 56, Frame::Slim, vec![self.line(show, Kind::Line)]);
        let mut line = self.line(show, Kind::LineWide);
        add(190, 56, Frame::Slim, vec![line.clone()]);
        if show.0 != WidgetList::Genres {
            line.parts = self.covers(show, Kind::Shelf, 2, 3);
        }
        add(300, 56, Frame::Slim, vec![line]);
        let poster = self.first(show, Kind::Poster);
        add(
            110,
            150,
            Frame::Card,
            vec![self.short_heading(show), poster],
        );
        let mut tall = vec![self.short_heading(show), self.first(show, Kind::PosterTop)];
        tall.extend(self.list(show, Kind::RowText, 2, 1));
        add(110, 250, Frame::Card, tall);
        let mut top = vec![self.heading(show)];
        top.extend(self.list(show, Kind::Row, 1, 2));
        add(190, 165, Frame::Card, top);
        let mut beside = vec![self.heading(show)];
        let poster = self.first(show, Kind::Poster);
        let list = self.list(show, Kind::RowText, 2, 2);
        match list.is_empty() {
            true => beside.push(poster),
            false => beside.extend(columns(vec![poster], list)),
        }
        add(260, 165, Frame::Card, beside);
        let mut mosaic = vec![self.heading(show), self.mosaic(show)];
        mosaic.extend(self.list(show, Kind::RowText, 1, 1));
        add(190, 250, Frame::Card, mosaic);
        add(260, 250, Frame::Card, self.ranking(show, 3));
        for (height, fits) in [(165, 2), (250, 4)] {
            if let Some(both) = self.both(show, fits) {
                add(330, height, Frame::Card, both);
            }
        }
        for (width, height, count, tiles) in [(260, 375, 1, 4), (260, 475, 2, 4), (420, 600, 3, 6)]
        {
            let mut parts = self.ranking(show, 3);
            parts.extend(self.others(show, count, tiles));
            add(width, height, Frame::Card, parts);
        }
        designs
    }
}

fn percent(share: &GenreShare) -> String {
    format!("{} %", share.percent)
}

/// The entries of one period and how each of them moved.
fn of<T: Ranked>(all: &[Listed<T>], period: Period) -> (&[std::rc::Rc<T>], Vec<Movement>) {
    let Some(found) = all.iter().find(|of| of.now.period == period) else {
        return (&[], Vec::new());
    };
    let earlier = found.earlier.as_ref();
    let moves = earlier.and_then(|earlier| movements(&found.now, earlier));
    (&found.now.entries, moves.unwrap_or_default())
}

fn columns(left: Vec<Part>, right: Vec<Part>) -> Vec<Part> {
    let sides = [left, right].map(|side| Part::holding(Kind::Column, side));
    vec![Part::holding(Kind::Columns, sides.into())]
}

/// Describes the widget. `None` if there is nothing to show yet.
pub fn widget(music: &Music, prefs: &Preferences, l: Language) -> Option<Widget> {
    let start = prefs.widget.period;
    let mut periods = Period::ALL;
    while periods[0] != start {
        periods.rotate_left(1);
    }
    let mut b = Builder {
        music,
        l,
        highlight: prefs.highlight_first,
        shows: Vec::new(),
        pictures: Vec::new(),
    };
    for list in prefs.widget.lists() {
        // What was played last has no period.
        let periods = match list {
            WidgetList::Plays => &periods[..1],
            _ => &periods[..],
        };
        for period in periods {
            if !b.rows((list, *period), Kind::Row, 1, 1).is_empty() {
                b.shows.push((list, *period));
            }
        }
    }
    let views: Vec<_> = b
        .shows
        .clone()
        .into_iter()
        .map(|show| b.view(show))
        .collect();
    (!views.is_empty()).then(|| Widget {
        light: Colors::new(prefs, false),
        dark: Colors::new(prefs, true),
        pictures: b.pictures,
        views,
    })
}
