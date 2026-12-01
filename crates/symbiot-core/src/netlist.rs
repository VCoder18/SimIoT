//! The circuit description the solver consumes.

use serde::{Deserialize, Serialize};

use crate::error::SolveError;

/// One element, addressed by net index rather than by coordinate or pin.
///
/// Nets are numbered `0..num_nodes` and net 0 is ground. Endpoints are ordered:
/// for a source, `v(a) - v(b) = v`, and its current flows from `a` to `b`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Element {
    Resistor { a: usize, b: usize, r: f64 },
    Capacitor { a: usize, b: usize, c: f64 },
    Inductor { a: usize, b: usize, l: f64 },
    VoltageSource { a: usize, b: usize, v: f64 },
    CurrentSource { a: usize, b: usize, i: f64 },
}

impl Element {
    /// The two nets this element connects, in `(a, b)` order.
    pub fn nodes(&self) -> (usize, usize) {
        match self {
            Element::Resistor { a, b, .. }
            | Element::Capacitor { a, b, .. }
            | Element::Inductor { a, b, .. }
            | Element::VoltageSource { a, b, .. }
            | Element::CurrentSource { a, b, .. } => (*a, *b),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Netlist {
    pub num_nodes: usize,
    pub elements: Vec<Element>,
}

/// Rejects a netlist the solver cannot stamp safely: a net index past the end of
/// the matrix, or a zero-ohm resistor that would stamp as NaN.
impl Netlist {
    pub fn validate(&self) -> Result<(), SolveError> {
        if self.num_nodes == 0 {
            return Err(SolveError::NoGround);
        }
        for (index, element) in self.elements.iter().enumerate() {
            let (a, b) = element.nodes();
            for node in [a, b] {
                if node >= self.num_nodes {
                    return Err(SolveError::NodeOutOfRange { element: index, node });
                }
            }
            if let Element::Resistor { r, .. } = element {
                // Negative resistance is legitimate (active devices); zero and
                // non-finite are not.
                if !r.is_finite() || *r == 0.0 {
                    return Err(SolveError::ShortCircuit { element: index });
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
