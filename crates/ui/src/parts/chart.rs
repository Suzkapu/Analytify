use crate::use_lang;
use analytify_core::Date;
use dioxus::prelude::*;

/// A saved day. `rank: None` means the list was complete and the entry was not in it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ChartPoint {
    pub date: Date,
    pub rank: Option<usize>,
}

const WIDTH: f64 = 640.0;
const HEIGHT: f64 = 240.0;
const LEFT: f64 = 44.0;
const RIGHT: f64 = 14.0;
const TOP: f64 = 16.0;
const BOTTOM: f64 = 30.0;

/// The rank over time with number one at the top. Days without a place leave a gap in the line.
#[component]
pub fn RankChart(points: Vec<ChartPoint>, marked: Vec<Date>) -> Element {
    let l = use_lang();
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return rsx! {};
    };
    let (first, last) = (first.date, last.date);
    let worst = points.iter().filter_map(|p| p.rank).max().unwrap_or(1);
    let floor = scale_end(worst);
    let days = last.days_since(first).max(1) as f64;
    let x = move |date: Date| {
        if first == last {
            return (LEFT + WIDTH - RIGHT) / 2.0;
        }
        LEFT + (WIDTH - LEFT - RIGHT) * date.days_since(first) as f64 / days
    };
    let y =
        move |rank: usize| TOP + (HEIGHT - TOP - BOTTOM) * (rank - 1) as f64 / (floor - 1) as f64;
    let ticks = [1, floor.div_ceil(2), floor];
    let lines: Vec<String> = points
        .split(|p| p.rank.is_none())
        .filter(|part| part.len() > 1)
        .map(|part| {
            let pairs = part.iter().filter_map(|p| Some((p.date, p.rank?)));
            pairs
                .map(|(date, rank)| format!("{:.1},{:.1}", x(date), y(rank)))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect();
    let label = l.t(
        "Platz im Verlauf, Platz eins ist oben. Die Werte stehen darunter.",
        "Rank over time, number one is at the top. The values are listed below.",
    );
    rsx! {
        svg {
            class: "rank-chart",
            view_box: "0 0 {WIDTH} {HEIGHT}",
            role: "img",
            "aria-label": label,
            for rank in ticks {
                line { class: "grid", x1: LEFT, x2: WIDTH - RIGHT, y1: y(rank), y2: y(rank) }
                text { x: LEFT - 8.0, y: y(rank) + 5.0, text_anchor: "end", "#{rank}" }
            }
            for line in lines {
                polyline { class: "line", points: "{line}" }
            }
            for point in points.iter() {
                if let Some(rank) = point.rank {
                    circle {
                        class: if marked.contains(&point.date) { "dot marked" } else { "dot" },
                        cx: x(point.date),
                        cy: y(rank),
                        r: if marked.contains(&point.date) { "7" } else { "3.5" },
                        title { "{l.full_day(point.date)}: #{rank}" }
                    }
                }
            }
            text { x: LEFT, y: HEIGHT - 6.0, "{l.day(first)}" }
            if first != last {
                text { x: WIDTH - RIGHT, y: HEIGHT - 6.0, text_anchor: "end", "{l.day(last)}" }
            }
        }
    }
}

/// Rounds the lowest place so the axis ends on a familiar number.
fn scale_end(worst: usize) -> usize {
    [5, 10, 20, 50, 100]
        .into_iter()
        .find(|end| *end >= worst)
        .unwrap_or(worst)
}

#[cfg(test)]
mod tests {
    use super::scale_end;

    #[test]
    fn axis_always_contains_the_lowest_place() {
        assert_eq!(scale_end(1), 5);
        assert_eq!(scale_end(18), 20);
        assert_eq!(scale_end(140), 140);
    }
}
