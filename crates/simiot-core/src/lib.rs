use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Element {
    Resistor { a: usize, b: usize, r: f64 },
    Capacitor { a: usize, b: usize, c: f64 },
    Inductor { a: usize, b: usize, l: f64 },
    VoltageSource { a: usize, b: usize, v: f64 },
    CurrentSource { a: usize, b: usize, i: f64 },
    Ground { node: usize },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Netlist {
    pub num_nodes: usize,
    pub elements: Vec<Element>,
}

pub fn solve_dc(netlist: &Netlist) -> Vec<f64> {
    let n_vs = netlist
        .elements
        .iter()
        .filter(|e| matches!(e, Element::VoltageSource { .. }))
        .count();
    let size = netlist.num_nodes + n_vs;

    let mut a = vec![vec![0.0_f64; size]; size];
    let mut b = vec![0.0_f64; size];

    // Ground Node
    a[0][0] = 1.0;
    b[0] = 0.0;

    // Resistors
    for e in &netlist.elements {
        match e {
            Element::Resistor { a: i, b: j, r } => {
                let g = 1.0 / r;
                a[*i][*i] += g; a[*j][*j] += g;
                a[*i][*j] -= g; a[*j][*i] -= g;
            }
            Element::Capacitor { .. } => {}
            Element::Inductor { a: i, b: j, .. } => {
                let g = 1e9;
                a[*i][*i] += g; a[*j][*j] += g;
                a[*i][*j] -= g; a[*j][*i] -= g;
            }
            Element::CurrentSource { a: i, b: j, i: cur } => {
                b[*i] += *cur;
                b[*j] -= *cur;
            }
            Element::Ground { .. } => {}
            Element::VoltageSource { .. } => {}
        }
    }

    // Voltage Sources (add a current variable each)
    let mut vs_idx = 0;
    for e in &netlist.elements {
        if let Element::VoltageSource { a: i, b: j, v } = e {
            let k = netlist.num_nodes + vs_idx;
            a[*i][k] += 1.0; a[*j][k] -= 1.0;
            a[k][*i] += 1.0; a[k][*j] -= 1.0;
            b[k] += *v;
            vs_idx += 1;
        }
    }

    gaussian_solve(&mut a, &mut b)
}

fn gaussian_solve(a: &mut [Vec<f64>], b: &mut [f64]) -> Vec<f64> {
    let n = b.len();
    for col in 0..n {
        // Partial Pivot
        let mut pivot = col;
        let mut max = a[col][col].abs();
        for r in (col + 1)..n {
            if a[r][col].abs() > max {
                max = a[r][col].abs();
                pivot = r;
            }
        }
        if max < 1e-12 {
            panic!("SINGULAR MATRIX!");
        }
        if pivot != col {
            a.swap(col, pivot);
            b.swap(col, pivot);
        }
        let pv = a[col][col];
        for r in (col + 1)..n {
            let factor = a[r][col] / pv;
            if factor != 0.0 {
                for c in col..n {
                    a[r][c] -= factor * a[col][c];
                }
                b[r] -= factor * b[col];
            }
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let mut sum = b[i];
        for j in (i + 1)..n {
            sum -= a[i][j] * x[j];
        }
        x[i] = sum / a[i][i];
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn voltage_divider() {
        // node 0 = ground, node 1 = Vcc (10V via Source to Ground), node 2 = middle
        let netlist = Netlist {
            num_nodes: 3,
            elements: vec![
                Element::VoltageSource { a: 1, b: 0, v: 10.0 },
                Element::Resistor { a: 1, b: 2, r: 1000.0 },
                Element::Resistor { a: 2, b: 0, r: 1000.0 },
            ],
        };

        let x = solve_dc(&netlist);
        assert!(
            (x[2] - 5.0).abs() < 1e-9,
            "Expected 5.0 V, got {} V",
            x[2]
        );
    }
    #[test]
    fn current_source() {
        let netlist = Netlist {
            num_nodes: 2,
            elements: vec![
                Element::CurrentSource { a: 1, b: 0, i: 0.01 },
                Element::Resistor { a: 1, b: 0, r: 100.0 },
            ],
        };
        let x = solve_dc(&netlist);
        assert!((x[1] - 1.0).abs() < 1e-9);
    }
    #[test]
    fn serde_roundtrip() {
        let netlist = Netlist {
            num_nodes: 3,
            elements: vec![
                Element::VoltageSource { a: 1, b: 0, v: 10.0 },
                Element::Resistor { a: 1, b: 2, r: 1000.0 },
                Element::Resistor { a: 2, b: 0, r: 1000.0 },
            ],
        };
        let json = serde_json::to_string(&netlist).unwrap();
        let back: Netlist = serde_json::from_str(&json).unwrap();
        let a = solve_dc(&netlist);
        let b = solve_dc(&back);
        assert_eq!(a, b);
    }
}