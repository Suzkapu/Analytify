//! Tables for a spreadsheet. They are only for reading. The way back is the `Archive`.

use crate::{Archive, Item, Precision, SongRecord, Stamp};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Table {
    Plays,
    Rankings,
}

const PLAYS: &str = "date,time,utc,time_means,song,artists,album,heard_ms,song_id";
const RANKINGS: &str = "date,time,utc,list,period,place,name,artists,basis,completeness,id";

/// One value. A spreadsheet runs text that starts like a formula, so that gets an apostrophe.
fn cell(text: &str, separator: char) -> String {
    let formula = text.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let text = format!("{}{text}", if formula { "'" } else { "" });
    if text.contains([separator, '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text
    }
}

/// The day and time on the clock back then, and the instant.
fn when(at: Stamp) -> [String; 3] {
    let there = at.moment();
    let day = there.date.to_string();
    if at.precision == Precision::Day {
        return [day, String::new(), String::new()];
    }
    let utc = analytify_core::Moment::from_utc(at.utc_ms, 0);
    let second = at.utc_ms.div_euclid(1000).rem_euclid(60);
    let utc = format!("{}T{}:{second:02}Z", utc.date, utc.clock());
    [day, there.clock(), utc]
}

fn artists(song: &SongRecord) -> String {
    let names: Vec<_> = song.artists.iter().map(|a| a.name.as_str()).collect();
    names.join("; ")
}

impl Archive {
    /// Text in UTF-8 with a mark, so that every program shows umlauts correctly. Excel in German only
    /// finds the columns with a semicolon between them, in English with a comma.
    pub fn table(&self, table: Table, separator: char) -> String {
        let items = self.items.iter().map(|i| ((i.kind(), i.id()), i));
        let items: HashMap<_, _> = items.collect();
        let song = |id: &str| match items.get(&("song", id)) {
            Some(Item::Song(song)) => Some(song),
            _ => None,
        };
        let title = |kind, id: &str| match items.get(&(kind, id)) {
            Some(Item::Song(song)) => song.title.clone(),
            Some(Item::Album(album)) => album.title.clone(),
            Some(Item::Artist(artist)) => artist.name.clone(),
            None => String::new(),
        };
        let by = |id: &str| song(id).map(artists).unwrap_or_default();

        let mut text = String::from('\u{feff}');
        let mut line = |cells: &[String]| {
            let cells: Vec<_> = cells.iter().map(|c| cell(c, separator)).collect();
            text.push_str(&cells.join(&separator.to_string()));
            text.push_str("\r\n");
        };
        let columns = |names: &str| names.split(',').map(String::from).collect::<Vec<_>>();
        match table {
            Table::Plays => {
                line(&columns(PLAYS));
                for play in &self.plays {
                    let [day, clock, utc] = when(play.at);
                    let album = song(&play.song).and_then(|song| song.album.as_deref());
                    line(&[
                        day,
                        clock,
                        utc,
                        play.time.clone(),
                        title("song", &play.song),
                        by(&play.song),
                        album.map(|id| title("album", id)).unwrap_or_default(),
                        play.heard_ms.map(|ms| ms.to_string()).unwrap_or_default(),
                        play.song.clone(),
                    ]);
                }
            }
            Table::Rankings => {
                line(&columns(RANKINGS));
                for ranking in &self.rankings {
                    let [day, clock, utc] = when(ranking.at);
                    let songs = ranking.list == "songs";
                    let kind = if songs { "song" } else { "artist" };
                    for (index, id) in ranking.entries.iter().enumerate() {
                        line(&[
                            day.clone(),
                            clock.clone(),
                            utc.clone(),
                            ranking.list.clone(),
                            ranking.period.clone(),
                            (index + 1).to_string(),
                            title(kind, id),
                            if songs { by(id) } else { String::new() },
                            ranking.basis.clone(),
                            ranking.completeness.clone(),
                            id.clone(),
                        ]);
                    }
                }
            }
        }
        text
    }
}
