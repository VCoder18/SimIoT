use simiot_core::{solve_dc, Element, Netlist};


pub fn solve_transient(netlist: &Netlist, dt:f64, steps: usize) -> Vec<Vec<f64>> {
    // Backward Euler companion model for capacitors
    let mut results = Vec::with_capacity(steps + 1);
    let mut v_prev = vec![0.0; netlist.num_nodes];

    // t = 0
    results.push(v_prev.clone());

    for _ in 0..steps {
        let mut companion = netlist.clone();
        for e in &netlist.elements {
            if let Element::Capacitor { a, b, c } = e {
                let g = c / dt;
                let i_eq = g * (v_prev[*a] - v_prev[*b]);
                companion.elements.push(Element::Resistor { a: *a, b: *b, r: 1.0 / g });
                companion.elements.push(Element::CurrentSource { a: *a, b: *b, i: i_eq });
            }
        }
        let x = solve_dc(&companion);
        for i in 0..netlist.num_nodes { v_prev[i] = x[i]; }
        results.push(x);
    }
    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use simiot_core::Element;
    #[test]
    fn rc_charge_curve() {
        let netlist = Netlist {
            num_nodes: 3,
            elements: vec![
                Element::VoltageSource { a: 0, b: 1, v: 10.0 },
                Element::Resistor { a: 1, b: 2, r: 1000.0 },
                Element::Capacitor { a: 2, b: 0, c: 1e-6 },
            ]
        };
        let res = solve_transient(&netlist, 1e-4, 100);
        let tau = 1000.0 * 1e-6;
        let t = 100.0 * 1e-4;
        let expected = 10.0 * (1.0 - (-t / tau).exp());
        let got = res.last().unwrap()[2];
        assert!((got - expected).abs() < 0.5, "Expected: {}, Got: {}", expected, got);
    }
}
