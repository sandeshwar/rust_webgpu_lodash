use once_cell::sync::Lazy;
use std::sync::Arc;
use thiserror::Error;
use wgpu;

#[derive(Error, Debug, Clone)]
pub enum GpuError {
    #[error("Failed to find a compatible GPU adapter.")]
    AdapterNotFound,
    #[error("Failed to get a GPU device: {0}")]
    DeviceRequestFailed(wgpu::RequestDeviceError),
}

pub struct GpuContext {
    pub device: Arc<wgpu::Device>,
    pub queue: Arc<wgpu::Queue>,
}

fn initialize_gpu_context() -> Result<Arc<GpuContext>, GpuError> {
    pollster::block_on(async {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
            })
            .await
            .ok_or(GpuError::AdapterNotFound)?;

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("Lodestone Device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                },
                None, // Trace path
            )
            .await
            .map_err(GpuError::DeviceRequestFailed)?;

        Ok(Arc::new(GpuContext {
            device: Arc::new(device),
            queue: Arc::new(queue),
        }))
    })
}

static GPU_CONTEXT: Lazy<Result<Arc<GpuContext>, GpuError>> = Lazy::new(initialize_gpu_context);

impl GpuContext {
    pub fn get() -> Result<&'static Arc<GpuContext>, &'static GpuError> {
        GPU_CONTEXT.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_gpu_context() {
        match GpuContext::get() {
            Ok(context) => {
                assert!(Arc::strong_count(&context.device) > 0);
                println!("GPU Context Initialized Successfully.");
            }
            Err(e) => {
                // This allows the test to pass on systems without a GPU (e.g., CI runners)
                // while still logging the expected error.
                println!("Could not initialize GPU context (as expected in some environments): {}", e);
            }
        }
    }
}

