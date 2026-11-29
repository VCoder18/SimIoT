use simiot_core::{solve_dc, Netlist};

#[tauri::command]
fn solve_netlist(netlist: Netlist) -> Vec<f64> {
    solve_dc(&netlist)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![solve_netlist])
        .run(tauri::generate_context!())
        .expect("error ERROR running tauri application");
}