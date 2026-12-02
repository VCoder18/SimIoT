//! What a reactive element remembers between steps.

/// An element's state and its rate, both as of the last accepted step.
///
/// `q` is the state itself — charge for a capacitor, flux linkage for an
/// inductor — and `f` is its rate: current and voltage respectively
/// Backward Euler reads `q` only; trapezoidal reads both. That difference is the whole reason this struct has two fields instead of one.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct History {
    pub q: f64,
    pub f: f64,
}

/// One cold slot per element, in netlist order.
///
/// Elements that store nothing get a slot too, so a slot index is always an element index.
/// That costs one pair of zeroes per resistor and buys the loop no map lookup an no branch on "is this reactive".
pub fn cold(count: usize) -> Vec<History> {
    vec![History { q: 0.0, f: 0.0 }; count]
}