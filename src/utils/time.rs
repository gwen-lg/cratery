use std::time::{Duration, Instant};

use time::{OffsetDateTime, UtcOffset};

/// Builds an instant for stale data
/// The value is 7 days before now
#[must_use]
pub fn stale_instant() -> Instant {
    let now = Instant::now();
    now.checked_sub(Duration::from_hours(24 * 7)).unwrap()
}

/// Returns the current time as an absolute instant.
///
/// The local offset is resolved for the exact instant returned. The offset is read
/// fresh from the system timezone database on every call; when the system has
/// no usable local timezone (e.g. a minimal container without tzdata),
/// `UtcOffset::local_offset_at` returns `None` and the UTC instant is returned
/// unchanged (`+00:00`) instead of need to handle an error.
#[must_use]
pub fn datetime_now() -> OffsetDateTime {
    let utc_time = OffsetDateTime::now_utc();
    UtcOffset::local_offset_at(utc_time).map_or(utc_time, |local_offset| utc_time.to_offset(local_offset))
}
