use analytify_core::{
    Album, Art, Artist, ArtistRef, Basis, Capabilities, Completeness, Date, Moment, MusicSource,
    Pending, Period, PlayLog, Playlist, PlaylistSong, Ranked, Ranking, Source, SourceError,
    SourceId, Track, isrc, ready,
};
use std::rc::Rc;

fn track(id: &str, artists: &[&str]) -> Track {
    Track {
        id: id.into(),
        title: "Invented song".into(),
        artists: artists
            .iter()
            .map(|name| ArtistRef {
                id: name.to_lowercase(),
                name: (*name).into(),
            })
            .collect(),
        album: Rc::new(Album {
            id: "album".into(),
            title: "Invented album".into(),
            artist: artists[0].into(),
            released: None,
            total: None,
            art: Art::default(),
            url: None,
        }),
        seconds: 180,
        explicit: false,
        url: None,
        isrc: None,
    }
}

#[test]
fn a_recording_code_is_always_written_the_same_way() {
    let code = Some("ATX012600001".to_string());
    for text in ["ATX012600001", "at-x01-26-00001", " ATX01 26 00001"] {
        assert_eq!(isrc(text), code);
    }
    // Two letters, three letters or digits, then seven digits.
    for text in [
        "",
        "ATX01260000",
        "ATX0126000012",
        "1TX012600001",
        "A1X012600001",
        "AT_012600001",
        "ATX01260000A",
        "ÄTX01260001",
    ] {
        assert_eq!(isrc(text), None, "{text}");
    }
}

#[test]
fn a_placeholder_picture_stays_the_same_for_the_same_text() {
    // Published values of the FNV-1a hash. Another result would change every placeholder.
    assert_eq!(Art::from_text("").seed, 0x811c_9dc5);
    assert_eq!(Art::from_text("a").seed, 0xe40c_292c);
    assert_eq!(Art::from_text("foobar").seed, 0xbf9c_f968);
}

#[test]
fn artist_names_keep_the_main_artist_first() {
    assert_eq!(track("1", &["Mara", "Abel"]).artist_names(), "Mara, Abel");
}

#[test]
fn songs_and_artists_are_ranked_by_their_id() {
    assert_eq!(track("song-1", &["Mara"]).key(), "song-1");
    let artist = Artist {
        id: "artist-1".into(),
        name: "Mara".into(),
        genres: None,
        art: Art::default(),
        url: None,
    };
    assert_eq!(artist.key(), "artist-1");
}

#[test]
fn a_rank_starts_at_one() {
    let ranking = Ranking {
        period: Period::FourWeeks,
        captured: Moment::new(Date::new(2026, 5, 14), 12, 0),
        source: SourceId::Sample,
        completeness: Completeness::Complete,
        basis: Basis::Reported,
        entries: ["a", "b", "c"]
            .map(|id| Rc::new(track(id, &["Mara"])))
            .to_vec(),
    };
    assert_eq!(ranking.rank_of("a"), Some(1));
    assert_eq!(ranking.rank_of("c"), Some(3));
    assert_eq!(ranking.rank_of("missing"), None);
}

struct Empty;
impl MusicSource for Empty {
    fn capabilities(&self) -> Capabilities {
        Capabilities::default()
    }
    fn today(&self) -> Date {
        Date::new(2026, 5, 14)
    }
    fn ranking_dates(&self, _: Period) -> Vec<Date> {
        Vec::new()
    }
    fn top_songs(&self, _: Period, _: Date) -> Pending<Ranking<Track>> {
        ready(Err(SourceError::Unsupported))
    }
    fn top_artists(&self, _: Period, _: Date) -> Pending<Ranking<Artist>> {
        ready(Err(SourceError::Unsupported))
    }
    fn plays(&self) -> Pending<PlayLog> {
        ready(Err(SourceError::Unsupported))
    }
    fn playlists(&self) -> Pending<Vec<Playlist>> {
        ready(Err(SourceError::Unsupported))
    }
    fn playlist_songs(&self, _: &str) -> Pending<Vec<PlaylistSong>> {
        ready(Err(SourceError::Unsupported))
    }
}

#[test]
fn two_accounts_never_count_as_the_same_source() {
    let first = Source::new(Empty);
    assert!(first == first.clone());
    assert!(first != Source::new(Empty));
}

#[test]
fn a_source_without_copies_says_so() {
    fn error<T>(mut answer: Pending<T>) -> Option<SourceError> {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match answer.as_mut().poll(&mut context) {
            std::task::Poll::Ready(answer) => answer.err(),
            std::task::Poll::Pending => panic!("nothing waits here"),
        }
    }
    let unsupported = Some(SourceError::Unsupported);
    assert_eq!(error(Empty.create_playlist("Mix")), unsupported);
    assert_eq!(error(Empty.add_to_playlist("mix", &[])), unsupported);
    assert_eq!(error(Empty.playlist_length("mix")), unsupported);
    assert_eq!(Empty.obstacle(&track("a", &["Mara"])), None);
}
