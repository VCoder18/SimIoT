/**
 * Wire format for the Rust solver, mirroring `symbiot_core::netlist`.
 *
 * Every string here is part of the IPC contract: serde tags variants with `kind`
 * in snake_case, so a rename in Rust breaks these types without a compile error.
 * Nets are numbered `0..num_nodes`, net 0 is ground, and for a source
 * `v(a) - v(b) = v`.
 */
export type Element =
  | { kind: "resistor"; a: number; b: number; r: number }
  | { kind: "capacitor"; a: number; b: number; c: number }
  | { kind: "inductor"; a: number; b: number; l: number }
  | { kind: "voltage_source"; a: number; b: number; v: number }
  | { kind: "current_source"; a: number; b: number; i: number };

export interface Netlist {
  num_nodes: number;
  elements: Element[];
}
