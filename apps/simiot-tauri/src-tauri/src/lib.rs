use simiot_core::{solve_dc, Netlist};
use simiot_solver::solve_transient;

#[tauri::command]
fn solve_netlist(netlist: Netlist) -> Result<Vec<f64>, String> {
    solve_dc(&netlist).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_transient(netlist: Netlist, dt: f64, steps: usize) -> Result<Vec<Vec<f64>>, String> {
    solve_transient(&netlist, dt, steps).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![solve_netlist, run_transient])
        .run(tauri::generate_context!())
        .expect("error ERROR running Tauri application");
}