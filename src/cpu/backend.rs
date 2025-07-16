pub struct CpuBackend;

impl CpuBackend {
    pub fn head<'a, T>(&self, array: &'a [T]) -> Option<&'a T> {
        array.first()
    }

    pub fn new() -> Self {
        Self
    }
}
