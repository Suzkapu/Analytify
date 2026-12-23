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
