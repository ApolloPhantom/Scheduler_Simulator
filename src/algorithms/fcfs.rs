mod core;
use core::process::Process;
#[allow(unused)]

pub fn fcfs(ready_process: Process, time: u32) -> (u32, u32, u32) {
    // This function will implement the First-Come, First-Served scheduling algorithm
    // It will handle processes in the order they arrive and execute them until completion
    // For now, it's just a placeholder with limited code
    let updated_time = ready_process.burst_time + ready_process.i_o_time + time;
    ready_process.state = core::process::ProcessState::Terminated;
    ready_process.remaining_time = 0;
    let turnaround_time = updated_time - ready_process.arrival_time;
    let waiting_time = turnaround_time - ready_process.burst_time - ready_process.i_o_time;
    (updated_time, turnaround_time, waiting_time)

}