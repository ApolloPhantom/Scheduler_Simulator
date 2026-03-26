use rand::Rng;
pub struct Process{
    pub pid: u32,
    pub arrival_time: u32,
    pub burst_time: u32,
    pub remaining_time: u32,
    pub priority: u8,
    pub state: ProcessState,
    pub i_o_time: u32,
    pub ram: u8,
}
#[derive(Debug)]
#[allow(unused)]
pub enum ProcessState {
    Ready,
    Running,
    Waiting,
    Terminated,
}
#[allow(unused)]
impl Process {
    pub fn new(pid: u32,
        arrival_time: u32, 
        burst_time: u32, 
        remaining_time: u32, 
        priority: u8, 
        state: ProcessState, 
        i_o_time: u32, 
        ram: u8) -> Self {
        Process {
            pid,
            arrival_time,
            burst_time,
            remaining_time,
            priority,
            state,
            i_o_time,
            ram
        }
    }
    pub fn stochastic_process_generation(
        pid_upper_limit: u32,
        arrival_time_lower_limit: u32,
        arrival_time_upper_limit: u32,
        burst_time_lower_limit: u32,
        burst_time_upper_limit: u32,
        priority_lower_limit: u8,
        priority_upper_limit: u8,
        i_o_time_lower_limit: u32,
        i_o_time_upper_limit: u32,
        ram_lower_limit: u8,
        ram_upper_limit: u8) -> Self {
            let mut rng = rand::thread_rng();
            let pid = rng.gen_range(1..=pid_upper_limit);
            let burst_time = rng.gen_range(burst_time_lower_limit..=burst_time_upper_limit);
            Process {
                pid,
                arrival_time: rng.gen_range(arrival_time_lower_limit..=arrival_time_upper_limit),
                burst_time: burst_time,
                remaining_time: burst_time,
                priority: rng.gen_range(priority_lower_limit..=priority_upper_limit),
                state: ProcessState::Ready,
                i_o_time: rng.gen_range(i_o_time_lower_limit..=i_o_time_upper_limit),
                ram: rng.gen_range(ram_lower_limit..=ram_upper_limit)
            }
        }
    pub fn csv_process_file_generation(file_path: String, num_processes: u32) {
        let mut wtr = csv::Writer::from_path(file_path).expect("Failed to create CSV writer");
        wtr.write_record(&["pid", "arrival_time", "burst_time", "remaining_time", "priority", "state", "i_o_time", "ram"]).expect("Failed to write header");
        for _ in 0..num_processes {
            let process = Process::stochastic_process_generation(
                num_processes, // pid upper limit
                0,    // arrival time lower limit
                100,  // arrival time upper limit
                1,    // burst time lower limit
                50,   // burst time upper limit
                1,    // priority lower limit
                10,   // priority upper limit
                0,    // i/o time lower limit
                20,   // i/o time upper limit
                1,    // ram lower limit
                16    // ram upper limit
            );
            wtr.write_record(&[
                process.pid.to_string(),
                process.arrival_time.to_string(),
                process.burst_time.to_string(),
                process.remaining_time.to_string(),
                process.priority.to_string(),
                format!("{:?}", process.state),
                process.i_o_time.to_string(),
                process.ram.to_string()
            ]).expect("Failed to write process record");
        }
        wtr.flush().expect("Failed to flush CSV writer");
    }
    pub fn csv_process_file_parsing(file_path: String) -> Vec<Process> {
        let mut rdr = csv::Reader::from_path(file_path).expect("Failed to create CSV reader");
        let mut processes = Vec::new();
        for result in rdr.records() {
            let record = result.expect("Failed to read CSV record");
            let process = Process {
                pid: record[0].parse().expect("Failed to parse pid"),
                arrival_time: record[1].parse().expect("Failed to parse arrival_time"),
                burst_time: record[2].parse().expect("Failed to parse burst_time"),
                remaining_time: record[3].parse().expect("Failed to parse remaining_time"),
                priority: record[4].parse().expect("Failed to parse priority"),
                state: match &record[5] {
                    "Ready" => ProcessState::Ready,
                    "Running" => ProcessState::Running,
                    "Waiting" => ProcessState::Waiting,
                    "Terminated" => ProcessState::Terminated,
                    _ => panic!("Invalid process state in CSV")
                },
                i_o_time: record[6].parse().expect("Failed to parse i_o_time"),
                ram: record[7].parse().expect("Failed to parse ram")
            };
            processes.push(process);
        }
        processes
    }
}