use analytify_core::{Date, Moment};

#[test]
fn a_date_gives_back_its_parts() {
    let date = Date::new(2026, 11, 23);
    assert_eq!((date.year(), date.month(), date.day()), (2026, 11, 23));
}

#[test]
fn days_between_two_dates_count_across_a_year() {
    assert_eq!(
        Date::new(2027, 1, 2).days_since(Date::new(2026, 12, 23)),
        10
    );
    assert_eq!(
        Date::new(2026, 12, 23).days_since(Date::new(2027, 1, 2)),
        -10
    );
}

#[test]
fn every_month_has_its_length() {
    let lengths = |year| -> Vec<_> {
        (1..=12)
            .map(|month| Date::new(year, month, 15).days_in_month())
            .collect()
    };
    assert_eq!(
        lengths(2026),
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    );
}

#[test]
fn leap_years_follow_the_calendar() {
    let february = |year| Date::new(year, 2, 1).days_in_month();
    assert_eq!(
        [2024, 2026, 2027, 2000, 1900, 2100].map(february),
        [29, 28, 28, 29, 28, 28]
    );
}

#[test]
fn dates_before_the_year_zero_keep_their_parts() {
    let date = Date::new(-401, 3, 1);
    assert_eq!((date.year(), date.month(), date.day()), (-401, 3, 1));
}

#[test]
fn the_clock_shows_two_digits() {
    let date = Date::new(2026, 5, 14);
    assert_eq!(Moment::new(date, 7, 5).clock(), "07:05");
    assert_eq!(Moment::new(date, 23, 59).clock(), "23:59");
}
