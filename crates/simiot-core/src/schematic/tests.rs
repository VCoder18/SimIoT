use super::*;
use crate::solve_dc;

fn pin(component: &str, index: u8) -> Pin {
    Pin {
        component: component.to_string(),
        index,
    }
}

fn part(id: &str, kind: Kind, value: f64) -> Component {
    Component {
        id: id.to_string(),
        kind,
        value,
    }
}

fn wire(a: Pin, b: Pin) -> Wire {
    Wire { a, b }
}

/// V → R1 → R2 → GND. Pin 0 of the source is the positive terminal.
fn divider() -> Schematic {
    Schematic {
        components: vec![
            part("v", Kind::VoltageSource, 10.0),
            part("r1", Kind::Resistor, 1000.0),
            part("r2", Kind::Resistor, 1000.0),
            part("gnd", Kind::Ground, 0.0),
        ],
        wires: vec![
            wire(pin("v", 0), pin("r1", 0)),
            wire(pin("v", 1), pin("gnd", 0)),
            wire(pin("r1", 1), pin("r2", 0)),
            wire(pin("r2", 1), pin("gnd", 0)),
        ],
    }
}

#[test]
fn divider_compacts_to_three_nets_with_ground_at_zero() {
    let built = build(&divider()).unwrap();

    assert_eq!(built.netlist.num_nodes, 3);
    assert_eq!(built.netlist.elements.len(), 3);
    assert_eq!(built.pin_to_net[&pin("gnd", 0)], 0);
    assert_ne!(built.pin_to_net[&pin("r1", 1)], 0);
}

#[test]
fn divider_midpoint_reads_five_volts() {
    let built = build(&divider()).unwrap();
    let solution = solve_dc(&built.netlist).unwrap();

    let mid = built.pin_to_net[&pin("r1", 1)];
    assert!((solution[mid] - 5.0).abs() < 1e-9);
}

#[test]
fn a_pin_no_wire_touches_is_an_error() {
    let mut schematic = divider();
    schematic
        .components
        .push(part("loose", Kind::Resistor, 1000.0));

    assert_eq!(
        build(&schematic).unwrap_err(),
        BuildError::UnconnectedPin(pin("loose", 0))
    );
}

#[test]
fn duplicate_component_id_is_an_error() {
    let mut schematic = divider();
    schematic.components.push(part("r1", Kind::Resistor, 1000.0));

    assert_eq!(
        build(&schematic).unwrap_err(),
        BuildError::DuplicateId("r1".to_string())
    );
}

#[test]
fn a_wire_naming_a_missing_component_is_an_error() {
    let mut schematic = divider();
    schematic.wires.push(wire(pin("ghost", 0), pin("gnd", 0)));

    assert_eq!(
        build(&schematic).unwrap_err(),
        BuildError::UnknownComponent("ghost".to_string())
    );
}

#[test]
fn a_wire_naming_a_missing_pin_is_an_error() {
    let mut schematic = divider();
    schematic.wires.push(wire(pin("r1", 5), pin("gnd", 0)));

    assert_eq!(
        build(&schematic).unwrap_err(),
        BuildError::PinOutOfRange(pin("r1", 5))
    );
}

#[test]
fn component_order_does_not_change_the_answer() {
    let mut reversed = divider();
    reversed.components.reverse();

    let forward = build(&divider()).unwrap();
    let backward = build(&reversed).unwrap();

    let a = solve_dc(&forward.netlist).unwrap()[forward.pin_to_net[&pin("r1", 1)]];
    let b = solve_dc(&backward.netlist).unwrap()[backward.pin_to_net[&pin("r1", 1)]];

    assert!((a - b).abs() < 1e-12);
}

#[test]
fn two_ground_symbols_on_different_nets_are_one_net() {
    let mut schematic = divider();
    schematic.components.push(part("gnd2", Kind::Ground, 0.0));
    schematic.wires.push(wire(pin("r1", 1), pin("gnd2", 0)));

    let built = build(&schematic).unwrap();
    let solution = solve_dc(&built.netlist).unwrap();

    assert_eq!(built.netlist.num_nodes, 2);
    assert_eq!(built.pin_to_net[&pin("gnd2", 0)], 0);
    assert!(solution[built.pin_to_net[&pin("r1", 1)]].abs() < 1e-9);
}

#[test]
fn no_ground_symbol_is_an_error() {
    let schematic = Schematic {
        components: vec![
            part("v", Kind::VoltageSource, 10.0),
            part("r", Kind::Resistor, 1000.0),
        ],
        wires: vec![
            wire(pin("v", 0), pin("r", 0)),
            wire(pin("v", 1), pin("r", 1)),
        ],
    };

    assert_eq!(build(&schematic).unwrap_err(), BuildError::NoGround);
}

#[test]
fn a_ground_symbol_with_no_wire_is_legal() {
    let mut schematic = divider();
    schematic.components.push(part("spare", Kind::Ground, 0.0));

    let built = build(&schematic).unwrap();

    assert_eq!(built.pin_to_net[&pin("spare", 0)], 0);
    assert_eq!(built.netlist.num_nodes, 3);
}
