use crate::{Error, Precision};
use jiff::ZonedDateTime;
use std::iter::FusedIterator;

/// An owned iterator over a period's dates.
///
/// Iteration advances calendar fields, so it can skip the second occurrence of a
/// repeated hour. Arithmetic overflow is yielded once as an error, after which
/// the iterator is exhausted.
#[derive(Debug)]
pub struct Dates {
    next: Option<ZonedDateTime>,
    end: ZonedDateTime,
    precision: Precision,
    error: Option<Error>,
}

impl Dates {
    pub(crate) fn new(start: ZonedDateTime, end: ZonedDateTime, precision: Precision) -> Self {
        Self {
            next: Some(start),
            end,
            precision,
            error: None,
        }
    }
}

impl Iterator for Dates {
    type Item = Result<ZonedDateTime, Error>;
    fn next(&mut self) -> Option<Self::Item> {
        if let Some(error) = self.error.take() {
            return Some(Err(error));
        }
        let current = self.next.take()?;
        if current.timestamp().as_nanosecond()
            >= self.end.timestamp().as_nanosecond() + 1_000_000_000
        {
            return None;
        }
        // Do not compute a successor outside the representable range when already at the end.
        if current < self.end {
            let next = if self.precision >= Precision::Hour {
                current
                    .datetime()
                    .checked_add(self.precision.interval())
                    .map_err(Error::from)
                    .and_then(|dt| crate::precision::resolve_fields(&current, dt, true))
            } else {
                self.precision.shift(&current, 1)
            };
            match next {
                Ok(next) => self.next = Some(next),
                Err(error) => self.error = Some(error),
            }
        }
        Some(Ok(current))
    }
}

impl FusedIterator for Dates {}
