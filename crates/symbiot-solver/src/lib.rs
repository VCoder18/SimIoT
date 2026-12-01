use symbiot_core::{solve_dc, Element, Netlist, SolveError};

/// Integrates with backward Euler, returning `steps + 1` frames: frame 0 is the
/// initial state (all nets at 0 V, an uncharged capacitor bank) and each later
/// frame is the solution after one `dt`. A zero-farad capacitor is skipped as an
/// open circuit.
pub fn solve_transient(
    netlist: &Netlist,
    dt: f64,
    steps: usize,
) -> Result<Vec<Vec<f64>>, SolveError> {
    if !dt.is_finite() || dt <= 0.0 {
        return Err(SolveError::InvalidTimestep);
    }
    netlist.validate()?;

    // Backward Euler companion model for capacitors
    let mut results = Vec::with_capacity(steps + 1);
    let mut v_prev = vec![0.0; netlist.num_nodes];

    // t = 0
    results.push(v_prev.clone());

    for _ in 0..steps {
        let mut companion = netlist.clone();
        for e in &netlist.elements {
            if let Element::Capacitor { a, b, c } = e {
                if *c == 0.0 {
                    continue;
                }
                let g = c / dt;
                let i_eq = g * (v_prev[*a] - v_prev[*b]);
                companion.elements.push(Element::Resistor { a: *a, b: *b, r: 1.0 / g });
                companion.elements.push(Element::CurrentSource { a: *a, b: *b, i: i_eq });
            }
        }
        let x = solve_dc(&companion)?;
        v_prev.copy_from_slice(&x[..netlist.num_nodes]);
        results.push(x);
    }
    Ok(results)
}

#[cfg(test)]
mod tests;
