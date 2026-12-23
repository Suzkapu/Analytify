use crate::{CoverageRecord, Stamp, record};
use analytify_core::CoverageResult;

fn is(range: &CoverageRecord, result: CoverageResult) -> bool {
    range.result == record::coverage_name(result)
}

/// Joins ranges that touch or overlap. Expects ranges with the same result.
fn joined(mut ranges: Vec<CoverageRecord>) -> Vec<CoverageRecord> {
    ranges.retain(|r| r.from.utc_ms < r.to.utc_ms);
    ranges.sort_by_key(|r| r.from.utc_ms);
    let mut out: Vec<CoverageRecord> = Vec::new();
    for range in ranges {
        match out.last_mut() {
            Some(last) if range.from.utc_ms <= last.to.utc_ms => {
                last.to = std::cmp::max_by_key(range.to, last.to, |end| end.utc_ms);
            }
            _ => out.push(range),
        }
    }
    out
}

/// The parts of `range` that none of the sorted `others` covers.
fn without(range: &CoverageRecord, others: &[CoverageRecord]) -> Vec<CoverageRecord> {
    let piece = |from: Stamp, to: Stamp| CoverageRecord {
        from,
        to,
        result: range.result.clone(),
    };
    let mut out = Vec::new();
    let mut from = range.from;
    for other in others {
        if other.to.utc_ms <= from.utc_ms {
            continue;
        }
        if other.from.utc_ms >= range.to.utc_ms {
            break;
        }
        if other.from.utc_ms > from.utc_ms {
            out.push(piece(from, other.from));
        }
        from = other.to;
    }
    if from.utc_ms < range.to.utc_ms {
        out.push(piece(from, range.to));
    }
    out
}

/// Brings what several devices know into one list without overlaps, oldest first.
/// A recording fills a gap that someone else had.
pub fn merged(ranges: Vec<CoverageRecord>) -> Vec<CoverageRecord> {
    let (recorded, rest): (Vec<_>, Vec<_>) = ranges
        .into_iter()
        .partition(|r| is(r, CoverageResult::Recorded));
    let recorded = joined(recorded);
    let gaps = joined(
        rest.into_iter()
            .filter(|r| is(r, CoverageResult::Gap))
            .collect(),
    );
    let mut out: Vec<_> = gaps.iter().flat_map(|g| without(g, &recorded)).collect();
    out.extend(recorded);
    out.sort_by_key(|r| r.from.utc_ms);
    out
}

/// Marks the moments of plays that could not be saved, so that they are not called recorded.
pub fn with_holes(ranges: Vec<CoverageRecord>, moments: &[Stamp]) -> Vec<CoverageRecord> {
    let holes: Vec<_> = moments
        .iter()
        .map(|at| CoverageRecord {
            from: *at,
            to: Stamp {
                utc_ms: at.utc_ms + 1,
                ..*at
            },
            result: record::coverage_name(CoverageResult::Gap).into(),
        })
        .collect();
    let holes = joined(holes);
    let (recorded, rest): (Vec<_>, Vec<_>) = ranges
        .into_iter()
        .partition(|range| is(range, CoverageResult::Recorded));
    let recorded = recorded.iter().flat_map(|range| without(range, &holes));
    recorded.chain(rest).chain(holes.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use analytify_core::Moment;

    fn range(from: i64, to: i64, result: &str) -> CoverageRecord {
        CoverageRecord {
            from: Moment::from_utc(from, 0).into(),
            to: Moment::from_utc(to, 0).into(),
            result: result.into(),
        }
    }
    fn short(ranges: Vec<CoverageRecord>) -> Vec<(i64, i64, String)> {
        let short = |r: CoverageRecord| (r.from.utc_ms, r.to.utc_ms, r.result);
        ranges.into_iter().map(short).collect()
    }
    fn check(given: &[(i64, i64, &str)], expected: &[(i64, i64, &str)]) {
        let ranges = given.iter().map(|(a, b, r)| range(*a, *b, r)).collect();
        let expected: Vec<_> = expected
            .iter()
            .map(|(a, b, r)| (*a, *b, r.to_string()))
            .collect();
        assert_eq!(short(merged(ranges)), expected);
    }

    #[test]
    fn overlapping_and_touching_recordings_become_one() {
        check(
            &[
                (5, 9, "recorded"),
                (0, 3, "recorded"),
                (3, 4, "recorded"),
                (6, 7, "recorded"),
                (9, 12, "recorded"),
            ],
            &[(0, 4, "recorded"), (5, 12, "recorded")],
        );
    }

    #[test]
    fn a_recording_fills_only_its_part_of_a_gap() {
        check(
            &[
                (0, 20, "gap"),
                (4, 6, "recorded"),
                (10, 12, "recorded"),
                (30, 31, "recorded"),
            ],
            &[
                (0, 4, "gap"),
                (4, 6, "recorded"),
                (6, 10, "gap"),
                (10, 12, "recorded"),
                (12, 20, "gap"),
                (30, 31, "recorded"),
            ],
        );
        check(
            &[(2, 8, "gap"), (0, 5, "recorded"), (7, 9, "recorded")],
            &[(0, 5, "recorded"), (5, 7, "gap"), (7, 9, "recorded")],
        );
        check(&[(2, 8, "gap"), (2, 8, "recorded")], &[(2, 8, "recorded")]);
    }

    #[test]
    fn empty_and_unknown_ranges_say_nothing() {
        check(
            &[(5, 5, "recorded"), (9, 3, "gap"), (0, 9, "something new")],
            &[],
        );
    }
}
