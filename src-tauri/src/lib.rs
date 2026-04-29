use std::sync::Mutex;
use sysinfo::{System, SystemExt, CpuExt, NetworkExt, ProcessExt, DiskExt, PidExt};
use serde::Serialize;
use tauri::State;

struct AppState {
    sys: Mutex<System>,
}

#[derive(Serialize)]
struct SystemStats {
    cpu_usage: f32,
    cpu_cores: Vec<f32>,
    mem_total: u64,
    mem_used: u64,
    uptime: u64,
}

#[tauri::command]
fn get_system_stats(state: State<AppState>) -> SystemStats {
    let mut sys = state.sys.lock().unwrap();
    sys.refresh_cpu();
    sys.refresh_memory();
    
    let cpus = sys.cpus();
    let cpu_cores: Vec<f32> = cpus.iter().map(|c| c.cpu_usage()).collect();
    let cpu_usage = if cpu_cores.is_empty() { 0.0 } else { cpu_cores.iter().sum::<f32>() / cpu_cores.len() as f32 };
    
    SystemStats {
        cpu_usage,
        cpu_cores,
        mem_total: sys.total_memory(),
        mem_used: sys.used_memory(),
        uptime: sys.uptime(),
    }
}

#[derive(Serialize)]
struct NetworkStats {
    rx: u64,
    tx: u64,
}

#[tauri::command]
fn get_network_stats(state: State<AppState>) -> NetworkStats {
    let mut sys = state.sys.lock().unwrap();
    sys.refresh_networks();
    
    let mut rx = 0;
    let mut tx = 0;
    for (_interface_name, data) in sys.networks() {
        rx += data.received();
        tx += data.transmitted();
    }
    
    NetworkStats { rx, tx }
}

#[derive(Serialize)]
struct ProcessInfo {
    pid: u32,
    name: String,
    cpu: f32,
    mem: u64,
}

#[tauri::command]
fn get_top_processes(state: State<AppState>) -> Vec<ProcessInfo> {
    let mut sys = state.sys.lock().unwrap();
    sys.refresh_processes();
    
    let mut processes: Vec<ProcessInfo> = sys.processes().iter().map(|(pid, p)| {
        ProcessInfo {
            pid: pid.as_u32(),
            name: p.name().to_string(),
            cpu: p.cpu_usage(),
            mem: p.memory(),
        }
    }).collect();
    
    processes.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal));
    processes.truncate(5);
    processes
}

#[derive(Serialize)]
struct DiskInfo {
    name: String,
    total: u64,
    used: u64,
}

#[tauri::command]
fn get_disks_stats(state: State<AppState>) -> Vec<DiskInfo> {
    let mut sys = state.sys.lock().unwrap();
    sys.refresh_disks_list();
    sys.refresh_disks();
    
    sys.disks().iter().map(|d| {
        DiskInfo {
            name: d.name().to_str().unwrap_or("Disk").to_string(),
            total: d.total_space(),
            used: d.total_space() - d.available_space(),
        }
    }).collect()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut sys = System::new_all();
    sys.refresh_all();
    
    tauri::Builder::default()
        .manage(AppState {
            sys: Mutex::new(sys),
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_system_stats,
            get_network_stats,
            get_top_processes,
            get_disks_stats
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
