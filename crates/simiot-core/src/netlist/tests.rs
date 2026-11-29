use super::*;
use crate::solve_dc;

#[test]
fn empty_netlist_reports_no_ground() {
    let netlist = Netlist {
        num_nodes: 0,
        elements: vec![],
    };
    assert_eq!(solve_dc(&netlist), Err(SolveError::NoGround));
}

#[test]
fn zero_ohm_resistor_is_rejected() {
    // 1/0 is inf, and inf - inf is NaN: this used to return Ok([NaN, ...]).
    let netlist = Netlist {
        num_nodes: 2,
        elements: vec![
            Element::VoltageSource { a: 1, b: 0, v: 10.0 },
            Element::Resistor { a: 1, b: 0, r: 0.0 },
        ],
    };
    assert_eq!(
        solve_dc(&netlist),
        Err(SolveError::ShortCircuit { element: 1 })
    );
}

#[test]
fn element_referencing_missing_node_is_rejected() {
    // Node 5 does not exist in a 2-node netlist; this used to panic.
    let netlist = Netlist {
        num_nodes: 2,
        elements: vec![Element::Resistor { a: 1, b: 5, r: 1000.0 }],
    };
    assert_eq!(
        solve_dc(&netlist),
        Err(SolveError::NodeOutOfRange { element: 0, node: 5 })
    );
}

#[test]
fn serde_roundtrip_preserves_the_solution() {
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
    assert_eq!(solve_dc(&netlist).unwrap(), solve_dc(&back).unwrap());
}
