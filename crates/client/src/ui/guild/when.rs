//! Times as they are written in the window. The game is Italian and so is its
//! clock: the server sends seconds from 1970, and nothing here knows the time
//! zone of the computer.

use std::time::{SystemTime, UNIX_EPOCH};

pub const DAY: u64 = 24 * 60 * 60;
const HOUR: u64 = 60 * 60;
const MONTHS: [&str; 12] = [
    "GEN", "FEB", "MAR", "APR", "MAG", "GIU", "LUG", "AGO", "SET", "OTT", "NOV", "DIC",
];

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |it| it.as_secs())
}

/// How long ago somebody was last seen.
pub fn ago(seconds: u64) -> String {
    let days = seconds / DAY;
    let (count, one, many) = match days {
        0 if seconds < HOUR => return "poco fa".to_owned(),
        0 => (seconds / HOUR, "ora", "ore"),
        1 => return "ieri".to_owned(),
        2..14 => (days, "giorno", "giorni"),
        14..60 => (days / 7, "settimana", "settimane"),
        _ => (days / 30, "mese", "mesi"),
    };
    format!("{count} {}", if count == 1 { one } else { many })
}

/// Days from 1970 to a date, after Howard Hinnant.
fn days_of(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    era * 146_097 + days - 719_468
}

/// The year, the month and the day of a number of days from 1970.
fn date(days: i64) -> (i64, i64, i64) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let of_era = days - era * 146_097;
    let year = (of_era - of_era / 1460 + of_era / 36524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// Seconds as the clock on the wall counts them in Italy: one hour ahead, two
/// from the last Sunday of March to the last one of October.
fn italian(seconds: u64) -> u64 {
    let seconds = i64::try_from(seconds).unwrap_or(0);
    let (year, ..) = date(seconds / 86_400);
    // Day 0 was a Thursday.
    let change = |month| {
        let last = days_of(year, month, 31);
        (last - (last + 4).rem_euclid(7)) * 86_400 + 3600
    };
    let ahead = if (change(3)..change(10)).contains(&seconds) {
        7200
    } else {
        3600
    };
    u64::try_from(seconds + ahead).unwrap_or(0)
}

/// "18:42".
pub fn clock(at: u64) -> String {
    let local = italian(at);
    format!("{:02}:{:02}", local % DAY / HOUR, local % HOUR / 60)
}

/// The title of the lines of one day.
pub fn day(at: u64, now: u64) -> String {
    let (day, today) = (italian(at) / DAY, italian(now) / DAY);
    match today.saturating_sub(day) {
        0 => "OGGI".to_owned(),
        1 => "IERI".to_owned(),
        _ => {
            let (_, month, day) = date(i64::try_from(day).unwrap_or(0));
            let month = usize::try_from(month - 1).unwrap_or(0);
            format!("{day} {}", MONTHS.get(month).copied().unwrap_or_default())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_is_the_italian_one() {
        // 2026-01-15 12:00 and 2026-07-15 12:00, both in UTC.
        assert_eq!(clock(1_768_478_400), "13:00");
        assert_eq!(clock(1_784_116_800), "14:00");
        assert_eq!(day(1_768_478_400, 1_768_478_400), "OGGI");
        assert_eq!(day(1_768_478_400, 1_768_478_400 + DAY), "IERI");
        assert_eq!(day(1_768_478_400, 1_768_478_400 + 3 * DAY), "15 GEN");
    }

    #[test]
    fn ages_are_written_in_words() {
        for (seconds, text) in [
            (10, "poco fa"),
            (HOUR, "1 ora"),
            (5 * HOUR, "5 ore"),
            (DAY, "ieri"),
            (3 * DAY, "3 giorni"),
            (15 * DAY, "2 settimane"),
            (90 * DAY, "3 mesi"),
        ] {
            assert_eq!(ago(seconds), text);
        }
    }
}
