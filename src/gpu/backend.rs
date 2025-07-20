use crate::gpu_context::{GpuContext, GpuError};
use std::sync::Arc;
use wgpu::util::DeviceExt;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum GpuBackendError {
    #[error("GPU context error: {0}")]
    GpuContext(#[from] GpuError),
    #[error("Failed to read buffer from GPU")]
    BufferReadFailed,
}

pub struct GpuBackend {
    context: Arc<GpuContext>,
}

impl GpuBackend {
    pub fn new() -> Result<Self, GpuBackendError> {
        let context = GpuContext::get().map_err(|e| e.clone())?.clone();
        Ok(Self { context })
    }

    pub fn map(&self, data: &[f32]) -> Result<Vec<f32>, GpuBackendError> {
        let size = (data.len() * std::mem::size_of::<f32>()) as wgpu::BufferAddress;

        // Create buffers
        let input_buffer = self.context.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Input Buffer"),
            contents: bytemuck::cast_slice(data),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        });

        let output_buffer = self.context.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Output Buffer"),
            size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });

        let staging_buffer = self.context.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Staging Buffer"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // Load shader and create pipeline
        let shader_source = std::include_str!("./shaders/map.wgsl");
        let shader = self.context.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Map Shader"),
            source: wgpu::ShaderSource::Wgsl(shader_source.into()),
        });

        let pipeline = self.context.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Map Pipeline"),
            layout: None, // Inferred from shader
            module: &shader,
            entry_point: "main",
            compilation_options: Default::default(),
        });

        // Create bind group
        let bind_group = self.context.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Map Bind Group"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: input_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: output_buffer.as_entire_binding(),
                },
            ],
        });

        // Dispatch
        let mut encoder = self.context.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        {
            let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: None, timestamp_writes: None });
            cpass.set_pipeline(&pipeline);
            cpass.set_bind_group(0, &bind_group, &[]);
            cpass.dispatch_workgroups((data.len() as u32 + 63) / 64, 1, 1); // Workgroup size is 64
        }
        encoder.copy_buffer_to_buffer(&output_buffer, 0, &staging_buffer, 0, size);
        self.context.queue.submit(Some(encoder.finish()));

        // Read results
        let buffer_slice = staging_buffer.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        buffer_slice.map_async(wgpu::MapMode::Read, move |v| sender.send(v).unwrap());
        self.context.device.poll(wgpu::Maintain::Wait);

        match receiver.recv() {
            Ok(Ok(())) => {
                let result;
                {
                    let mapped_data = buffer_slice.get_mapped_range();
                    result = bytemuck::cast_slice(&mapped_data).to_vec();
                } // mapped_data is dropped here
                staging_buffer.unmap();
                Ok(result)
            }
            _ => Err(GpuBackendError::BufferReadFailed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_map() {
        let backend = GpuBackend::new().unwrap();
        let data = vec![1.0, 2.0, 3.0, 4.0];
        let result = backend.map(&data).unwrap();
        assert_eq!(result, vec![2.0, 4.0, 6.0, 8.0]);
    }
}
