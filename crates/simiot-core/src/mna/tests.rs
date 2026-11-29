use super::*;

#[test]
fn voltage_divider() {
    // node 0 = ground, node 1 = Vcc (10 V via source to ground), node 2 = middle
    let netlist = Netlist {
        num_nodes: 3,
        elements: vec![
            Element::VoltageSource { a: 1, b: 0, v: 10.0 },
            Element::Resistor { a: 1, b: 2, r: 1000.0 },
            Element::Resistor { a: 2, b: 0, r: 1000.0 },
        ],
    };

    let x = solve_dc(&netlist).unwrap();
    assert!((x[2] - 5.0).abs() < 1e-9, "Expected 5.0 V, got {} V", x[2]);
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
    let x = solve_dc(&netlist).unwrap();
    assert!((x[1] - 1.0).abs() < 1e-9);
}

#[test]
fn floating_node_is_singular() {
    // Node 2 has nothing attached to it, so its matrix row stays all zeros.
    let netlist = Netlist {
        num_nodes: 3,
        elements: vec![Element::Resistor { a: 0, b: 1, r: 1000.0 }],
    };
    assert_eq!(solve_dc(&netlist), Err(SolveError::Singular { index: 2 }));
}

#[test]
fn inductor_is_a_short_at_dc() {
    // DC steady state: the inductor is a wire, so node 2 sits at 0 V.
    let netlist = Netlist {
        num_nodes: 3,
        elements: vec![
            Element::VoltageSource { a: 1, b: 0, v: 10.0 },
            Element::Resistor { a: 1, b: 2, r: 1000.0 },
            Element::Inductor { a: 2, b: 0, l: 1e-3 },
        ],
    };
    let x = solve_dc(&netlist).unwrap();
    assert!(
        x[2].abs() < 1e-3,
        "inductor should short node 2, got {} V",
        x[2]
    );
}

#[test]
fn conflicting_voltage_sources_are_singular() {
    // Two ideal sources across the same pair with different values: no solution
    // exists, and the matrix says so instead of averaging them.
    let netlist = Netlist {
        num_nodes: 2,
        elements: vec![
            Element::VoltageSource { a: 1, b: 0, v: 10.0 },
            Element::VoltageSource { a: 1, b: 0, v: 5.0 },
        ],
    };
    assert!(matches!(
        solve_dc(&netlist),
        Err(SolveError::Singular { .. })
    ));
}

#[test]
fn current_source_into_open_node_is_singular() {
    // Current has nowhere to go: the node row is all zeros.
    let netlist = Netlist {
        num_nodes: 2,
        elements: vec![Element::CurrentSource { a: 1, b: 0, i: 0.01 }],
    };
    assert_eq!(solve_dc(&netlist), Err(SolveError::Singular { index: 1 }));
}

#[test]
fn source_branch_current_is_reported() {
    // 10 V across 2 k means 5 mA leaves the source, so the branch current
    // (defined a to b inside the source) is -5 mA.
    let netlist = Netlist {
        num_nodes: 3,
        elements: vec![
            Element::VoltageSource { a: 1, b: 0, v: 10.0 },
            Element::Resistor { a: 1, b: 2, r: 1000.0 },
            Element::Resistor { a: 2, b: 0, r: 1000.0 },
        ],
    };
    let x = solve_dc(&netlist).unwrap();
    assert!(
        (x[3] + 0.005).abs() < 1e-9,
        "branch current should be -5 mA, got {} A",
        x[3]
    );
}
