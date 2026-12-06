#[derive(Default, Debug)]
pub struct Systeminfo {
    pub distro: String,
    pub kernel: String,
    pub hostname: String,
    pub cpu: Vec<CpuInfo>,
    pub gpu: Vec<GpuInfo>,
    pub ram: MemoryInfo,
    pub architecture: String,
    pub desktop: String,
}

#[derive(Debug)]
pub struct CpuInfo {
    pub package_id: u32,
    pub model: String,
    pub vendor: String,
    pub physical_cores: usize,
    pub logical_cores: usize,
}

#[derive(Debug)]
pub struct GpuInfo {
    pub pci_address: String,
    pub model: String,
    pub vendor: String,
    pub driver: Option<String>,
    pub vram: Option<u64>,
}

#[derive(Debug)]
pub struct MemoryInfo {
    pub total: u64,
    pub available: u64,
    pub swap: u64
}