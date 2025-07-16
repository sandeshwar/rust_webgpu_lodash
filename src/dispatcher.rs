use crate::cpu::backend::CpuBackend;

pub struct Dispatcher {
    cpu_backend: CpuBackend,
}

impl Dispatcher {
    pub fn new() -> Self {
        Dispatcher {
            cpu_backend: CpuBackend::new(),
        }
    }

    pub fn head<'a, T>(&self, array: &'a [T]) -> Option<&'a T> {
        self.cpu_backend.head(array)
    }
}
