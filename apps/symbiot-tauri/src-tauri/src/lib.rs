use std::collections::HashMap;

use serde::Serialize;
use symbiot_core::{build, solve_dc, Netlist, Schematic};
use symbiot_solver::solve_transient;

/// What the canvas needs to colour nets and to read a voltage at a pin.
#[derive(Serialize)]
struct Solved {
    voltages: Vec<f64>,
    pin_to_net: HashMap<String, usize>,
}

#[tauri::command]
fn solve_schematic(schematic: Schematic) -> Result<Solved, String> {
    let built = build(&schematic).map_err(|error| error.to_string())?;
    let voltages = solve_dc(&built.netlist).map_err(|error| error.to_string())?;
    let pin_to_net = built
        .pin_to_net
        .into_iter()
        .map(|(pin, net)| (format!("{}:{}", pin.component, pin.index), net))
        .collect();
    Ok(Solved { voltages, pin_to_net })
}

#[tauri::command]
fn run_transient(netlist: Netlist, dt: f64, steps: usize) -> Result<Vec<Vec<f64>>, String> {
    solve_transient(&netlist, dt, steps).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![solve_schematic, run_transient])
        .run(tauri::generate_context!())
        .expect("error running Tauri application");
}