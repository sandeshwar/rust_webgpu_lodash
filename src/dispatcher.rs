use crate::cpu::backend::CpuBackend;
use crate::gpu::backend::GpuBackend;

pub enum Backend {
    Cpu(CpuBackend),
    Gpu(GpuBackend),
}

pub struct Dispatcher;

impl Dispatcher {
    pub fn new() -> Self {
        todo!()
    }

    pub fn get_backend() -> Backend {
        todo!()
    }
}
