use crate::cpu::backend::CpuBackend;
use crate::gpu::backend::GpuBackend;
use log::{debug, info, warn};

/// Intelligent dispatcher that routes function calls to the optimal backend
/// based on data characteristics and hardware availability.
pub struct Dispatcher {
    cpu_backend: CpuBackend,
    gpu_backend: Option<GpuBackend>,
    gpu_threshold: usize,
}

impl Dispatcher {
    /// Creates a new dispatcher with default GPU threshold of 1024 elements
    pub fn new() -> Self {
        Self::with_gpu_threshold(1024)
    }

    /// Creates a new dispatcher with a custom GPU threshold
    pub fn with_gpu_threshold(gpu_threshold: usize) -> Self {
        let gpu_backend = match GpuBackend::new() {
            Ok(backend) => {
                info!("GPU backend initialized successfully");
                Some(backend)
            }
            Err(e) => {
                warn!("GPU backend initialization failed: {}. Falling back to CPU-only mode.", e);
                None
            }
        };

        Dispatcher {
            cpu_backend: CpuBackend::new(),
            gpu_backend,
            gpu_threshold,
        }
    }

    pub fn head<'a, T>(&self, array: &'a [T]) -> Option<&'a T> {
        self.cpu_backend.head(array)
    }

    /// Maps a function over an array, intelligently choosing between GPU and CPU backends
    /// 
    /// The dispatcher uses the following logic:
    /// 1. If GPU is available and array size > threshold, attempt GPU processing
    /// 2. If GPU processing fails or conditions aren't met, fall back to CPU
    /// 3. Log the backend selection for debugging purposes
    pub fn map(&self, array: &[f32]) -> Vec<f32> {
        let array_len = array.len();
        
        if let Some(gpu_backend) = &self.gpu_backend {
            if array_len > self.gpu_threshold {
                debug!("Array size {} exceeds GPU threshold {}. Attempting GPU processing.", array_len, self.gpu_threshold);
                
                match gpu_backend.map(array) {
                    Ok(result) => {
                        debug!("GPU processing completed successfully for {} elements", array_len);
                        return result;
                    }
                    Err(e) => {
                        warn!("GPU processing failed: {}. Falling back to CPU.", e);
                    }
                }
            } else {
                debug!("Array size {} below GPU threshold {}. Using CPU backend.", array_len, self.gpu_threshold);
            }
        } else {
            debug!("GPU backend not available. Using CPU backend for {} elements.", array_len);
        }

        // Fallback to CPU
        debug!("Processing {} elements on CPU backend", array_len);
        self.cpu_backend.map(array, |x| x * 2.0)
    }
}
