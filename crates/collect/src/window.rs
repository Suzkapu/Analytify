//! What one answer says about time.

use analytify_core::{Coverage, CoverageResult, Moment, PlayLog};

/// The time between the oldest returned play and now is recorded. If the last recorded time ended
/// before that play, others can have been pushed out in between, so the rest is a gap.
///
/// An empty answer proves nothing. It looks the same if someone never listened or if the source
/// lost the list.
pub fn covered(log: &PlayLog, known: &[Coverage]) -> Vec<Coverage> {
    if !log.coverage.is_empty() {
        // The source knows better.
        return log.coverage.clone();
    }
    let Some(oldest) = log.plays.last() else {
        return Vec::new();
    };
    let range = |start: Moment, end: Moment, result| {
        (start.utc_ms < end.utc_ms).then_some(Coverage {
            source: oldest.source,
            start,
            end,
            result,
        })
    };
    // Later times are known if another device was faster. They say nothing about this gap.
    let before = known
        .iter()
        .filter(|r| r.result == CoverageResult::Recorded && r.start.utc_ms < oldest.at.utc_ms)
        .map(|r| r.end)
        .max_by_key(|end| end.utc_ms);
    let gap = before.and_then(|end| range(end, oldest.at, CoverageResult::Gap));
    let recorded = range(oldest.at, log.updated, CoverageResult::Recorded);
    gap.into_iter().chain(recorded).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_core::{Album, Art, Date, Play, SourceId, Track};
    use std::rc::Rc;

    fn at(hour: u16) -> Moment {
        Moment::new(Date::new(2026, 5, 3), hour, 0)
    }

    fn range(start: u16, end: u16, result: CoverageResult) -> Coverage {
        Coverage {
            source: SourceId::Spotify,
            start: at(start),
            end: at(end),
            result,
        }
    }

    /// One play, and the source was asked at twelve.
    fn log(hour: u16) -> PlayLog {
        let album = Album {
            id: String::new(),
            title: String::new(),
            artist: String::new(),
            released: None,
            total: None,
            art: Art::default(),
            url: None,
        };
        let track = Track {
            id: "a".into(),
            title: "Uferlicht".into(),
            artists: vec![],
            album: Rc::new(album),
            seconds: 200,
            explicit: false,
            url: None,
            isrc: None,
        };
        let play = Play {
            source: SourceId::Spotify,
            id: "local".into(),
            track: Rc::new(track),
            at: at(hour),
            time: Default::default(),
            heard_ms: None,
            service: None,
        };
        PlayLog::new(vec![play], vec![], at(12))
    }

    use CoverageResult::{Gap, Recorded};

    #[test]
    fn only_recorded_time_before_the_answer_starts_a_gap() {
        let new = range(8, 12, Recorded);
        assert_eq!(covered(&log(8), &[]), [new]);
        // An older gap says nothing about when recording stopped.
        assert_eq!(covered(&log(8), &[range(1, 5, Gap)]), [new]);
        // Another device was faster.
        assert_eq!(covered(&log(8), &[range(9, 11, Recorded)]), [new]);
        assert_eq!(covered(&log(8), &[range(8, 11, Recorded)]), [new]);
        let known = [range(1, 3, Recorded), range(9, 11, Recorded)];
        assert_eq!(covered(&log(8), &known), [range(3, 8, Gap), new]);
        let known = [range(1, 3, Recorded), range(8, 11, Recorded)];
        assert_eq!(covered(&log(8), &known), [range(3, 8, Gap), new]);
        assert_eq!(covered(&log(8), &[range(1, 8, Recorded)]), [new]);
    }

    #[test]
    fn a_moment_is_not_a_time_range() {
        assert_eq!(covered(&log(12), &[]), []);
        // A clock that runs behind must not turn a range around.
        assert_eq!(covered(&log(13), &[]), []);
    }

    #[test]
    fn a_source_that_knows_its_gaps_is_believed() {
        let mut log = log(8);
        log.coverage = vec![range(2, 3, Gap)];
        assert_eq!(covered(&log, &[range(1, 5, Recorded)]), log.coverage);
    }
}
