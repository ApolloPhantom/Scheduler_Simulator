mod core;
use core::process::Process;
use std::collections::VecDeque as VecD;
#[allow(unused)]

pub fn process_handler(process: &mut Vec<Process>, time: u32, ram_limit: u32)-> Vec<Process> {
    /// This function will handle the processes that are ready to be executed at a given time
    /// It will check the arrival time of each process and its state, and return a list of processes that are ready to be executed.
    /// It will also check the RAM limit and only return processes that can fit within the limit.
    let mut ready_processes: Vec<Process> = Vec::new();
    let mut accumulated_ram: u32 = 0;
    if time == 0{
        process.sort_by(|a, b| a.arrival_time.cmp(&b.arrival_time));
    }
    for proc in process.iter() {
            if (proc.arrival_time <= time && 
            proc.state == core::process::ProcessState::Ready 
            && accumulated_ram + proc.ram as u32 <= ram_limit ){
                ready_processes.push(proc.clone());
                accumulated_ram += proc.ram as u32;
            }
    }
    ready_processes
}

pub fn event_loop(process: &mut Vec<Process>, waiting_limit: u32) {
    // This function will run the main event loop of the simulator
    // It will handle process scheduling, I/O operations, and other events
    // For now, it's just a placeholder with limited code
    let mut time: u32 = 0;
    let mut waiting_processes: Vec<Process> = Vec::new();
}