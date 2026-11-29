/**
 * The only module that knows Tauri exists. Command names and argument keys are
 * defined here once: Tauri matches the second `invoke` argument against the Rust
 * parameter names, so a rename on either side fails at runtime, not at compile
 * time.
 */
import { invoke } from "@tauri-apps/api/core";

import type { Netlist } from "./netlist";

/**
 * Solves the DC operating point.
 *
 * Returns one voltage per net, followed by one branch current per voltage
 * source — positive when current flows from `a` to `b` inside the source.
 */
export async function solveDc(netlist: Netlist): Promise<number[]> {
  return invoke<number[]>("solve_netlist", { netlist });
}

/** Integrates `steps` of `dt` seconds and returns `steps + 1` frames. */
export async function runTransient(
  netlist: Netlist,
  dt: number,
  steps: number,
): Promise<number[][]> {
  return invoke<number[][]>("run_transient", { netlist, dt, steps });
}
