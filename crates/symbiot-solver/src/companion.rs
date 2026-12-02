
//! Substituting `f_n = a0·q_n + a1·q_{n−1} + a2·q_{n−2} − b1·f_{n−1}` into an
//! element's own `q` gives its terminal current at the new step:
//!
//! ```text
//! i_n = g·v_n − i_eq
//! ```
//!
//! The stamper already places both halves — a conductance and a current source
//! — so no part of the matrix knows this step exists.

use symbiot_core::{Element, Netlist};

use crate::integrator::Coefficients;
use crate::state::History;

/// The linear stand-in for one reactive element at one step.
///
/// The element's terminal current, positive from `a` to `b`, is `g * v - i`,
/// with `v` the voltage applied across it. That is the same sign convention the
/// stamper already uses for `CurrentSource`, so nothing here negates anything.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Companion {
    pub g: f64,
    pub i: f64,
}

/// The companion for `element`, or `None` when it stores no state.
///
/// A zero-farad capacitor is skipped rather than turned into an infinite
/// resistance — it is an open circuit, and it is already one because a capacitor
/// stamps nothing. A zero-henry inductor is skipped too, and left as an
/// `Element::Inductor`, whose branch row pins zero volts: a short, which is what
/// zero inductance is.
fn of(element: &Element, before: History, k: Coefficients) -> Option<Companion> {
    match *element {
        Element::Capacitor { c, .. } if c > 0.0 => Some(Companion {
            g: k.a0 * c,
            i: -k.a1 * before.q + k.b1 * before.f,
        }),
        Element::Inductor { l, .. } if l > 0.0 => {
            let a0l = k.a0 * l;
            Some(Companion {
                g: 1.0 / a0l,
                i: (k.a1 * before.q - k.b1 * before.f) / a0l,
            })
        }
        _ => None,
    }
}

/// The netlist to solve for one step.
///
/// Each reactive element's own slot becomes its conductance, so slot indices are
/// untouched and `ShortCircuit { element }` still names the element you drew. The
/// matching current sources are all appended after the last original element,
/// for the same reason.
pub fn step_netlist(netlist: &Netlist, history: &[History], k: Coefficients) -> Netlist {
    let mut elements: Vec<Element> = Vec::new();
    let mut sources: Vec<Element> = Vec::new();

    for (slot, element) in netlist.elements.iter().enumerate() {
        match of(element, history[slot], k) {
            None => elements.push(element.clone()),
            Some(companion) => {
                let (a, b) = element.nodes();
                elements.push(Element::Resistor {
                    a,
                    b,
                    r: 1.0 / companion.g,
                });
                sources.push(Element::CurrentSource {
                    a,
                    b,
                    i: companion.i,
                });
            }
        }
    }
    elements.extend(sources);

    Netlist {
        num_nodes: netlist.num_nodes, 
        elements
    }
}

/// The history after the step, read from the solved vector.
///
/// The current is recovered from the same companion the step was built with, so
/// the state and the solution cannot drift apart by one step
/// which is the failure mode of keeping a separate "previous current" array.
pub fn history_after(
    netlist: &Netlist,
    before: &[History],
    x: &[f64],
    k: Coefficients,
) -> Vec<History> {
    netlist
        .elements
        .iter()
        .enumerate()
        .map(|(slot, element)| {
            let Some(companion) = of(element, before[slot], k) else {
                return History { q: 0.0, f: 0.0 };
            };
            let (a, b) = element.nodes();
            let v = x[a] - x[b];
            let i = companion.g * v - companion.i;
            match *element {
                Element::Capacitor { c, .. } => History {
                    q: v * c,
                    f: i,
                },
                Element::Inductor { l, .. } => History {
                    q: i * l,
                    f: v,
                },
                _ => History { q: 0.0, f: 0.0 }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;