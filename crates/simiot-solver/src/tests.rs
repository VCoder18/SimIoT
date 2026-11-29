use super::*;

#[test]
fn rc_charge_curve() {
    let netlist = Netlist {
        num_nodes: 3,
        elements: vec![
            Element::VoltageSource { a: 1, b: 0, v: 10.0 },
            Element::Resistor { a: 1, b: 2, r: 1000.0 },
            Element::Capacitor { a: 2, b: 0, c: 1e-6 },
        ],
    };
    let res = solve_transient(&netlist, 1e-4, 100).unwrap();

    // 10 steps x 100 us = 1 ms = 1 tau; 50 steps = 5 ms = 5 tau.
    let got_1tau = res[10][2];
    let got_5tau = res[50][2];
    let want_1tau: f64 = 10.0 * (1.0 - (-1.0_f64).exp());
    let want_5tau: f64 = 10.0 * (1.0 - (-5.0_f64).exp());
    assert!(
        (got_1tau - want_1tau).abs() < 0.5,
        "1 tau: want {}, got {}",
        want_1tau,
        got_1tau
    );
    assert!(
        (got_5tau - want_5tau).abs() < 0.5,
        "5 tau: want {}, got {}",
        want_5tau,
        got_5tau
    );

    // Pinned to the integrator, not the physics: backward Euler on a
    // first-order lag is v_n = V(1 - (1/(1 + dt/tau))^n), which is exactly
    // 1/1.1 per step here. P2 swaps in trapezoidal and updates this.
    let be = |n: i32| 10.0 * (1.0 - (1.0_f64 / 1.1).powi(n));
    assert!(
        (got_1tau - be(10)).abs() < 1e-9,
        "backward Euler at 1 tau: want {}, got {}",
        be(10),
        got_1tau
    );
    assert!(
        (got_5tau - be(50)).abs() < 1e-9,
        "backward Euler at 5 tau: want {}, got {}",
        be(50),
        got_5tau
    );
}

#[test]
fn rejects_non_positive_timestep() {
    let netlist = Netlist {
        num_nodes: 2,
        elements: vec![
            Element::VoltageSource { a: 1, b: 0, v: 10.0 },
            Element::Resistor { a: 1, b: 0, r: 1000.0 },
        ],
    };
    assert_eq!(
        solve_transient(&netlist, 0.0, 10),
        Err(SolveError::InvalidTimestep)
    );
    assert_eq!(
        solve_transient(&netlist, -1e-3, 10),
        Err(SolveError::InvalidTimestep)
    );
}

#[test]
fn zero_farad_capacitor_is_an_open_circuit() {
    // With the capacitor removed from the maths, node 2 is a plain divider.
    let netlist = Netlist {
        num_nodes: 3,
        elements: vec![
            Element::VoltageSource { a: 1, b: 0, v: 10.0 },
            Element::Resistor { a: 1, b: 2, r: 1000.0 },
            Element::Resistor { a: 2, b: 0, r: 1000.0 },
            Element::Capacitor { a: 2, b: 0, c: 0.0 },
        ],
    };
    let res = solve_transient(&netlist, 1e-4, 3).unwrap();
    assert!((res[1][2] - 5.0).abs() < 1e-9, "got {} V", res[1][2]);
    assert!((res[3][2] - 5.0).abs() < 1e-9, "got {} V", res[3][2]);
}

#[test]
fn rejects_an_unstampable_netlist_before_stepping() {
    let netlist = Netlist {
        num_nodes: 2,
        elements: vec![
            Element::VoltageSource { a: 1, b: 0, v: 10.0 },
            Element::Resistor { a: 1, b: 0, r: 0.0 },
        ],
    };
    assert_eq!(
        solve_transient(&netlist, 1e-4, 10),
        Err(SolveError::ShortCircuit { element: 1 })
    );
}
