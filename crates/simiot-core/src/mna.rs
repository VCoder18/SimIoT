//! Modified nodal analysis: turn a netlist into a matrix and a right-hand side.

use crate::error::SolveError;
use crate::linalg::gaussian_solve;
use crate::netlist::{Element, Netlist};

/// An inductor is a short at DC, but the matrix cannot hold zero resistance, so
/// it stamps as 1 nΩ. P2 replaces this with a 0 V source, which makes the
/// inductor current a real unknown instead of a number recovered from 1e9 S.
const INDUCTOR_DC_CONDUCTANCE: f64 = 1e9;

/// Solves the DC operating point.
///
/// Node 0 is ground at 0 V. The result is indexed by net, followed by one branch
/// current per voltage source, positive from `a` to `b` inside the source — so a
/// source delivering power reads negative.
pub fn solve_dc(netlist: &Netlist) -> Result<Vec<f64>, SolveError> {
    netlist.validate()?;

    let voltage_source_count = netlist
        .elements
        .iter()
        .filter(|element| matches!(element, Element::VoltageSource { .. }))
        .count();
    let size = netlist.num_nodes + voltage_source_count;

    let mut matrix = vec![vec![0.0_f64; size]; size];
    let mut rhs = vec![0.0_f64; size];

    // The ground row is seeded before anything stamps into it, so a[0][0] then
    // collects the conductance of every element tied to ground while b[0] pins
    // the net at zero volts. It is a patched row, not a nodal equation — which
    // is why it must come first. P2 eliminates the row from the system instead.
    matrix[0][0] = 1.0;
    rhs[0] = 0.0;

    stamp_passives(netlist, &mut matrix, &mut rhs);
    stamp_voltage_sources(netlist, &mut matrix, &mut rhs);

    gaussian_solve(&mut matrix, &mut rhs)
}

/// Stamps everything that behaves as a conductance or an injected current at the
/// operating point. Capacitors are open at DC and voltage sources carry a
/// branch-current unknown, so neither belongs in this pass.
fn stamp_passives(netlist: &Netlist, matrix: &mut [Vec<f64>], rhs: &mut [f64]) {
    for element in &netlist.elements {
        match element {
            Element::Resistor { a, b, r } => stamp_conductance(matrix, *a, *b, 1.0 / r),
            Element::Inductor { a, b, .. } => {
                stamp_conductance(matrix, *a, *b, INDUCTOR_DC_CONDUCTANCE)
            }
            Element::CurrentSource { a, b, i } => {
                rhs[*a] += *i;
                rhs[*b] -= *i;
            }
            Element::Capacitor { .. } | Element::VoltageSource { .. } => {}
        }
    }
}

fn stamp_conductance(matrix: &mut [Vec<f64>], i: usize, j: usize, g: f64) {
    matrix[i][i] += g;
    matrix[j][j] += g;
    matrix[i][j] -= g;
    matrix[j][i] -= g;
}

/// Adds one branch-current unknown per voltage source at index `num_nodes + k`.
/// The `+1` at `a` and `-1` at `b` define it as the current leaving `a` through
/// the source; its own row is the constraint `v(a) - v(b) = v`.
fn stamp_voltage_sources(netlist: &Netlist, matrix: &mut [Vec<f64>], rhs: &mut [f64]) {
    let mut branch = netlist.num_nodes;
    for element in &netlist.elements {
        let Element::VoltageSource { a, b, v } = element else {
            continue;
        };
        matrix[*a][branch] += 1.0;
        matrix[*b][branch] -= 1.0;
        matrix[branch][*a] += 1.0;
        matrix[branch][*b] -= 1.0;
        rhs[branch] += *v;
        branch += 1;
    }
}

#[cfg(test)]
mod tests;
