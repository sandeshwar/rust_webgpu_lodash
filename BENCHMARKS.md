# Benchmarking Guide

This document explains how to run and interpret the performance benchmarks for the lodestone library.

## Running Benchmarks

To run all benchmarks:
```bash
cargo bench
```

To run only the map benchmarks:
```bash
cargo bench --bench map_benchmark
```

## Benchmark Categories

### 1. Map Implementations (`map_implementations`)

Compares different backend implementations across various data sizes (1K, 10K, 100K, 1M elements):

- **sequential_cpu**: Simple iterator-based sequential processing
- **parallel_cpu_rayon**: CPU backend using Rayon (with intelligent threshold)
- **direct_rayon**: Direct Rayon parallel iterator (for comparison)
- **gpu_backend**: Direct GPU backend processing
- **dispatcher**: Intelligent dispatcher that routes to optimal backend

### 2. Small Arrays (`map_small_arrays`)

Tests performance with small arrays (10, 50, 100, 500 elements) to demonstrate:

- **sequential**: Sequential processing (baseline)
- **cpu_backend**: CPU backend (should use sequential for small arrays)
- **dispatcher**: Dispatcher routing (should choose CPU for small arrays)

## Expected Performance Characteristics

### Small Arrays (< 1000 elements)
- **Sequential**: Fastest due to no overhead
- **CPU Backend**: Should match sequential (uses threshold-based switching)
- **Parallel**: Slower due to thread overhead
- **GPU**: Much slower due to GPU setup overhead

### Large Arrays (> 1000 elements)
- **Sequential**: Slowest (single-threaded)
- **Parallel CPU**: Faster (multi-threaded)
- **GPU**: Potentially fastest for very large datasets (depends on GPU)
- **Dispatcher**: Should choose optimal backend automatically

## Interpreting Results

The benchmarks measure:
- **Time per iteration**: Lower is better
- **Throughput**: Elements processed per second
- **Scaling**: How performance changes with data size

Key insights:
1. **Threshold effectiveness**: CPU backend should perform similarly to sequential for small arrays
2. **Parallel scaling**: Rayon should show benefits for larger arrays
3. **GPU efficiency**: GPU should excel with very large datasets (if available)
4. **Dispatcher intelligence**: Should automatically choose the best backend

## Hardware Dependencies

- **CPU benchmarks**: Results depend on CPU core count and architecture
- **GPU benchmarks**: Require compatible GPU; will skip if unavailable
- **Memory**: Large datasets may be limited by available RAM

## Benchmark Configuration

The benchmarks use Criterion.rs with:
- Multiple sample sizes for statistical accuracy
- Outlier detection and removal
- Warm-up periods to ensure stable measurements
- HTML report generation (if gnuplot available)

## Viewing Results

Results are displayed in the terminal and optionally saved as HTML reports in `target/criterion/`.

To view detailed HTML reports:
```bash
open target/criterion/report/index.html
```
