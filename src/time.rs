//! The one (hours, minutes, seconds) split every duration display needs.
//!
//! Both `sidecar::format_timecode` and `probe::duration_display` used to
//! hand-roll the same integer division; this module is the single copy.
//! Deliberately zero-`chrono`: pure `u64` math, `no_std`-safe.

/// Split a millisecond count into `(hours, minutes, seconds, milliseconds)`.
///
/// The millisecond part is the remainder below one second — what a timecode
/// shows after the decimal point and a player display drops.
#[must_use]
pub(crate) fn split_hms(ms: u64) -> (u64, u64, u64, u64) {
    let (total_s, ms_part) = (ms / 1000, ms % 1000);
    let (h, m, s) = (total_s / 3600, (total_s % 3600) / 60, total_s % 60);
    (h, m, s, ms_part)
}

// Tests exercise pure integer math directly; unwrap/expect are acceptable
// here — violations surface as test failures, not production panics.
#[allow(clippy::unwrap_used, clippy::expect_used)]
#[cfg(test)]
mod tests {
    use super::split_hms;
    use units::time;

    #[test]
    fn splits_round_values() {
        assert_eq!(split_hms(0), (0, 0, 0, 0));
        assert_eq!(split_hms(999), (0, 0, 0, 999));
        assert_eq!(split_hms(90_000), (0, 1, 30, 0));
        assert_eq!(split_hms(3_600_000), (1, 0, 0, 0));
        assert_eq!(split_hms(3_661_234), (1, 1, 1, 234));
    }

    #[test]
    fn agrees_with_the_old_inline_math() {
        // The exact expressions format_timecode and duration_display used.
        let check = |ms: u64| {
            let total_s = ms / 1000;
            let expected = (
                total_s / 3600,
                (total_s % 3600) / 60,
                total_s % 60,
                ms % 1000,
            );
            assert_eq!(split_hms(ms), expected);
        };
        for ms in [
            0,
            1,
            999,
            1_000,
            59_999,
            3_599_999,
            time::SECS_PER_DAY * time::MILLIS_PER_SECOND,
            u64::MAX,
        ] {
            check(ms);
        }
    }
}
