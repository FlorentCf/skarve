//! Days as dates.

/// Year, month and day, given the number of days since the beginning of 1970.
pub(crate) fn date(days: i64) -> [i64; 3] {
    // The year begins in March here, so that a leap day is its last one.
    let days = days.saturating_add(719_468);
    let (era, day) = (days.div_euclid(146_097), days.rem_euclid(146_097));
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let is_next = month >= 10;
    let month = if is_next { month - 9 } else { month + 3 };
    [era * 400 + year + i64::from(is_next), month, day]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_are_dates() {
        for (days, expected) in [
            (0, [1970, 1, 1]),
            (-1, [1969, 12, 31]),
            (11_016, [2000, 2, 29]),
            (11_017, [2000, 3, 1]),
            (-25_509, [1900, 2, 28]),
            (-25_508, [1900, 3, 1]),
            (20_454, [2026, 1, 1]),
            (-719_529, [-1, 12, 31]),
            (2_932_896, [9999, 12, 31]),
        ] {
            assert_eq!(date(days), expected, "{days}");
        }
        // Every day follows the one before.
        let mut before = date(-800_000);
        for days in -799_999..800_000 {
            let [year, month, day] = date(days);
            let is_next = [year, month, day - 1] == before
                || day == 1 && [year, month - 1] == before[..2] && before[2] >= 28
                || [month, day] == [1, 1] && before == [year - 1, 12, 31];
            assert!(is_next, "{days}");
            before = [year, month, day];
        }
        // These are no days that anybody needs, but must not stop the program.
        date(i64::MAX);
        date(i64::MIN);
    }
}
