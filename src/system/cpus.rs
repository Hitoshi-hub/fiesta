use sysinfo::System;

#[derive(Debug)]
pub struct CpuInfo {
    pub package_id: u32,
    pub model: String,
    pub vendor: String,
    pub physical_cores: usize,
    pub logical_cores: usize,
}

pub fn get_cpus() -> Option<Vec<CpuInfo>, Err> {
    let mut sys = System::new()
        .except("Failed to init sysinfo");
    
    sys.refresh_cpu_all();


    todo!()
}