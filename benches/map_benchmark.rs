use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use lodestone::cpu::backend::CpuBackend;
use lodestone::gpu::backend::GpuBackend;
use lodestone::map;
use rayon::prelude::*;

fn benchmark_map(c: &mut Criterion) {
    // Test with multiple data sizes to show scaling behavior
    let sizes = vec![1_000, 10_000, 100_000, 1_000_000];
    
    let mut group = c.benchmark_group("map_implementations");
    
    for size in sizes {
        let data: Vec<f32> = (0..size).map(|i| i as f32).collect();
        
        // 1. Sequential CPU implementation
        group.bench_with_input(BenchmarkId::new("sequential_cpu", size), &data, |b, data| {
            b.iter(|| {
                black_box(data.iter().map(|&x| x * 2.0).collect::<Vec<f32>>())
            })
        });
        
        // 2. Parallel CPU (Rayon) implementation
        let cpu_backend = CpuBackend::new();
        group.bench_with_input(BenchmarkId::new("parallel_cpu_rayon", size), &data, |b, data| {
            b.iter(|| {
                black_box(cpu_backend.map(data, |x| x * 2.0))
            })
        });
        
        // 3. Direct Rayon parallel iterator (for comparison)
        group.bench_with_input(BenchmarkId::new("direct_rayon", size), &data, |b, data| {
            b.iter(|| {
                black_box(data.par_iter().map(|&x| x * 2.0).collect::<Vec<f32>>())
            })
        });
        
        // 4. GPU implementation (direct backend)
        if let Ok(gpu_backend) = GpuBackend::new() {
            group.bench_with_input(BenchmarkId::new("gpu_backend", size), &data, |b, data| {
                b.iter(|| {
                    black_box(gpu_backend.map(data).unwrap_or_else(|_| vec![]))
                })
            });
        }
        
        // 5. Dispatcher (intelligent routing)
        group.bench_with_input(BenchmarkId::new("dispatcher", size), &data, |b, data| {
            b.iter(|| {
                black_box(map(data))
            })
        });
    }
    
    group.finish();
}

fn benchmark_map_small_arrays(c: &mut Criterion) {
    // Test with small arrays to show CPU overhead vs sequential
    let sizes = vec![10, 50, 100, 500];
    
    let mut group = c.benchmark_group("map_small_arrays");
    
    for size in sizes {
        let data: Vec<f32> = (0..size).map(|i| i as f32).collect();
        
        // Sequential
        group.bench_with_input(BenchmarkId::new("sequential", size), &data, |b, data| {
            b.iter(|| {
                black_box(data.iter().map(|&x| x * 2.0).collect::<Vec<f32>>())
            })
        });
        
        // CPU Backend (should use sequential for small arrays)
        let cpu_backend = CpuBackend::new();
        group.bench_with_input(BenchmarkId::new("cpu_backend", size), &data, |b, data| {
            b.iter(|| {
                black_box(cpu_backend.map(data, |x| x * 2.0))
            })
        });
        
        // Dispatcher (should route to CPU)
        group.bench_with_input(BenchmarkId::new("dispatcher", size), &data, |b, data| {
            b.iter(|| {
                black_box(map(data))
            })
        });
    }
    
    group.finish();
}

criterion_group!(benches, benchmark_map, benchmark_map_small_arrays);
criterion_main!(benches);