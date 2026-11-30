---
title: Introduction
weight: 1
---

This package adds support for comparing multiple dates with each other.
You can calculate the overlaps and differences between n-amount of periods,
as well as some more basic comparisons between two periods.

Periods can be constructed from date strings or [Jiff 1.x](https://docs.rs/jiff/1) dates,
timestamps and timezone-aware dates. Implement `IntoDate` to accept another date type.

Jiff is re-exported as `spatie_period::jiff`. When upgrading from Jiff 0.2,
replace `Zoned` with `ZonedDateTime` and `to_zoned` with `to_zoned_datetime`.
Date types from Jiff 0.2 cannot be passed directly to this version of the package.

```rust
use spatie_period::{Period, jiff::{ZonedDateTime, civil::date, tz::TimeZone}};
# fn main() -> Result<(), spatie_period::Error> {
let start: ZonedDateTime = date(2024, 2, 3).to_zoned_datetime(TimeZone::UTC)?;
let period = Period::make(&start, date(2024, 2, 5))?;

assert_eq!(period.start(), &start);
assert_eq!(period.length()?, 3);
# Ok(())
# }
```

Periods are always immutable, there's never the worry about your input dates being changed.

Continue with [installation](installation-and-setup.md) and [usage](usage.md).
