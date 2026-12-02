//! Simulation time, counted in whole nanoseconds.

use std::ops::Add;

/// A simulation instant, in nanoseconds.
///
/// Integers, not `f64` seconds: the clock gains one addition per step, and a
/// float clock drifts by a rounding error per step until the timestamps disagree
/// with the samples they label. `u64` nanoseconds runs for 584 years.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time(u64);

impl Time {
    /// The start of every run.
    pub const ZERO: Time = Time(0);

    /// The nearest whole nanosecond.
    ///
    /// The only way into the type, so the quantisation happens once, at the boundary.
    /// instead of being re-derived at each step.
    /// Negative and non-finite arguments saturate; `simulate` rejects the result.
    pub fn from_seconds(seconds: f64) -> Time {
        Time((seconds * 1e9).round() as u64)
    }

    /// The step size the integrator sees.
    pub fn as_seconds(self) -> f64 {
        self.0 as f64 / 1e9
    }

    /// For tests and for anything that formats a timestamp without arithmetic.
    pub fn as_nanos(self) -> u64 {
        self.0
    }
}

impl Add for Time {
    type Output = Time;

    fn add(self, other: Time) -> Time {
        Time(self.0 + other.0)
    }
}

#[cfg(test)]
mod tests;