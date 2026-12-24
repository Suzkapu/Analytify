use std::fmt;

/// A calendar day without a time zone. Whoever creates it decides whose day it is.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Date {
    /// Days since 1 January 1970.
    days: i32,
}

impl Date {
    /// Builds a date. A day past the end of the month is moved to its last day.
    pub fn new(year: i32, month: u32, day: u32) -> Self {
        let month = month.clamp(1, 12);
        let day = day.clamp(1, days_in_month(year, month));
        // Howard Hinnant's days_from_civil.
        let y = if month <= 2 { year - 1 } else { year };
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let mp = (month as i32 + 9) % 12;
        let doy = (153 * mp + 2) / 5 + day as i32 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        Self {
            days: era * 146_097 + doe - 719_468,
        }
    }

    /// Reads the date part of `2026-05-14` or `2026-05-14T10:00:00Z`.
    /// Spotify shortens release dates to a year or a month, which counts as the first day.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('T').next()?.split('-');
        let year = parts.next()?.parse().ok()?;
        let month = parts.next().map_or(Ok(1), str::parse).ok()?;
        let day = parts.next().map_or(Ok(1), str::parse).ok()?;
        ((1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day))
            .then(|| Self::new(year, month, day))
    }

    fn civil(self) -> (i32, u32, u32) {
        let z = self.days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        (yoe + era * 400 + i32::from(month <= 2), month, day)
    }

    pub fn year(self) -> i32 {
        self.civil().0
    }
    pub fn month(self) -> u32 {
        self.civil().1
    }
    pub fn day(self) -> u32 {
        self.civil().2
    }

    /// Monday is 0 and Sunday is 6.
    pub fn weekday(self) -> u32 {
        (self.days + 3).rem_euclid(7) as u32
    }

    pub fn plus(self, days: i32) -> Self {
        Self {
            days: self.days + days,
        }
    }

    pub fn days_since(self, earlier: Self) -> i32 {
        self.days - earlier.days
    }

    pub fn month_start(self) -> Self {
        let (year, month, _) = self.civil();
        Self::new(year, month, 1)
    }

    /// Moves by whole months. 31 March minus one month is the last day of February.
    pub fn plus_months(self, months: i32) -> Self {
        let (year, month, day) = self.civil();
        let index = year * 12 + month as i32 - 1 + months;
        Self::new(index.div_euclid(12), index.rem_euclid(12) as u32 + 1, day)
    }

    pub fn days_in_month(self) -> u32 {
        let (year, month, _) = self.civil();
        days_in_month(year, month)
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = self.civil();
        write!(f, "{year:04}-{month:02}-{day:02}")
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 31,
    }
}

/// UTC instant with the local clock and offset at capture, even after a time zone change.
/// The instant comes first so sorting stays chronological through a clock change.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Moment {
    pub utc_ms: i64,
    pub offset_minutes: i16,
    pub date: Date,
    pub minute: u16,
}

impl Moment {
    /// Fixed UTC clock for invented data.
    pub fn new(date: Date, hour: u16, minute: u16) -> Self {
        let minutes = i64::from(date.days) * 1440 + i64::from(hour) * 60 + i64::from(minute);
        Self::from_utc(minutes * 60_000, 0)
    }

    pub fn from_utc(utc_ms: i64, offset_minutes: i16) -> Self {
        let local = utc_ms.div_euclid(60_000) + i64::from(offset_minutes);
        Self {
            utc_ms,
            offset_minutes,
            date: Date {
                days: local.div_euclid(1440) as i32,
            },
            minute: local.rem_euclid(1440) as u16,
        }
    }

    pub fn clock(self) -> String {
        format!("{:02}:{:02}", self.minute / 60, self.minute % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_day_across_leap_years() {
        let mut date = Date::new(1999, 12, 31);
        for _ in 0..12_000 {
            let next = date.plus(1);
            assert_eq!(next.days_since(date), 1);
            assert_eq!(Date::parse(&next.to_string()), Some(next));
            date = next;
        }
        assert_eq!(Date::new(1970, 1, 1).days, 0);
    }

    #[test]
    fn offset_can_move_an_instant_to_the_previous_day() {
        let at = Moment::from_utc(123, -60);
        assert_eq!(
            (at.date, at.clock()),
            (Date::new(1969, 12, 31), "23:00".into())
        );
        assert_eq!(at.utc_ms, 123);
    }

    #[test]
    fn knows_weekdays() {
        assert_eq!(Date::new(2026, 5, 14).weekday(), 3); // Thursday
        assert_eq!(Date::new(1969, 12, 28).weekday(), 6); // Sunday
    }

    #[test]
    fn a_month_earlier_stays_inside_the_shorter_month() {
        let date = Date::new(2026, 3, 31).plus_months(-1);
        assert_eq!(date, Date::new(2026, 2, 28));
        assert_eq!(
            Date::new(2026, 1, 15).plus_months(-1),
            Date::new(2025, 12, 15)
        );
    }

    #[test]
    fn reads_short_release_dates_and_rejects_nonsense() {
        assert_eq!(Date::parse("1998"), Some(Date::new(1998, 1, 1)));
        assert_eq!(Date::parse("1998-07"), Some(Date::new(1998, 7, 1)));
        assert_eq!(Date::parse("2026-02-30"), None);
        assert_eq!(Date::parse("soon"), None);
    }
}
