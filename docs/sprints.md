# Sprint Plan

This document outlines the planned sprints for the Rust Lodash Port project. Each sprint will be approximately two weeks long.

---

## Sprint 1: Foundation & Core Infrastructure

**Goal:** To establish the project's foundational structure, including the CI/CD pipeline and core architectural components. By the end of this sprint, we will have a working, end-to-end implementation of a single, simple function on the CPU path.

**Epic:** [Epic 1: Foundation & Core Infrastructure](docs/prd.md#5-epic-list)

### Stories:

- **Story 1.1: Project Scaffolding**
    - **As a developer,** I want the complete project directory structure and `Cargo.toml` file set up,
    - **so that** I can immediately start building and organizing the library components according to the architecture.
    - **Acceptance Criteria:**
        1. The repository contains the folder structure outlined in `docs/architecture.md`.
        2. `Cargo.toml` is created with initial dependencies (`wgpu`, `rayon`, `tokio`, `criterion`, `log`).
        3. The project compiles successfully with `cargo build`.
        4. A basic `README.md` is created.

- **Story 1.2: Continuous Integration**
    - **As a developer,** I want a CI pipeline in GitHub Actions,
    - **so that** code quality and test coverage are automatically enforced on every commit.
    - **Acceptance Criteria:**
        1. A `ci.yml` workflow is created in `.github/workflows/`.
        2. The pipeline triggers on pushes to `main` and all pull requests.
        3. The pipeline runs `cargo clippy -- -D warnings`.
        4. The pipeline runs `cargo test`.

- **Story 1.3: Backend & Dispatcher Stubs**
    - **As a developer,** I want stub implementations for the `Dispatcher`, `GpuBackend`, and `CpuBackend`,
    - **so that** the core architectural components are in place for future implementation.
    - **Acceptance Criteria:**
        1. `src/dispatcher.rs`, `src/gpu/backend.rs`, and `src/cpu/backend.rs` are created.
        2. Each file contains the basic struct/enum definitions as planned in the architecture.
        3. Functions contain placeholder `todo!()` macros.
        4. The library still compiles successfully.

- **Story 1.4: End-to-End CPU Path for `head` function**
    - **As a developer,** I want to implement the `head` function via the CPU backend,
    - **so that** I can validate the end-to-end data flow from the public API to a backend implementation.
    - **Acceptance Criteria:**
        1. A public `head` function is available in the library.
        2. The `Dispatcher` correctly routes the call to the `CpuBackend`.
        3. The `CpuBackend` correctly implements the logic for `head`.
        4. A unit test confirms that `head` returns the first element of a slice.

---

## Sprint 2: First GPU-Accelerated Function (`map`)

**Goal:** To implement the `map` function with a fully functional GPU-accelerated path and a parallelized CPU fallback. This sprint will validate the core architecture and performance hypothesis.

**Epic:** [Epic 2: Core GPU-Accelerated Collection Functions](docs/prd.md#5-epic-list)

### Stories:

- **Story 2.1: GPU Context Initialization**
    - **As a developer,** I want to initialize the `wgpu` device and queue,
    - **so that** the application is ready to communicate with the GPU for compute tasks.
    - **Acceptance Criteria:**
        1. The `GpuContext` component can successfully request a `wgpu` adapter and device.
        2. The device and queue are stored in a lazy-loaded static context for global access.
        3. The application gracefully handles the case where no compatible GPU is found.

- **Story 2.2: GPU Implementation of `map`**
    - **As a developer,** I want to implement the `map` function using a GPU compute shader,
    - **so that** I can perform data-parallel transformations on large datasets at high speed.
    - **Acceptance Criteria:**
        1. A WGSL shader (`map.wgsl`) is created to perform an element-wise mapping operation.
        2. The `GpuBackend` can create a compute pipeline using the shader.
        3. The `GpuBackend` can create and manage GPU buffers for input and output data.
        4. The `GpuBackend` can dispatch the compute job and read the results back to the CPU.
        5. A unit test validates the GPU `map` implementation against a known dataset.

- **Story 2.3: CPU Parallel Implementation of `map`**
    - **As a developer,** I want to implement the `map` function using Rayon for the CPU backend,
    - **so that** there is a high-performance fallback for when the GPU is not used.
    - **Acceptance Criteria:**
        1. The `CpuBackend` implements `map` using Rayon's parallel iterators.
        2. A unit test validates the CPU `map` implementation.

- **Story 2.4: Update Dispatcher for `map`**
    - **As a developer,** I want the `Dispatcher` to intelligently route calls to `map`,
    - **so that** the library automatically uses the best backend for the job.
    - **Acceptance Criteria:**
        1. The `Dispatcher` checks for GPU availability via `GpuContext`.
        2. The `Dispatcher` contains a simple heuristic (e.g., if data length > 1024) to decide between GPU and CPU.
        3. The public `map` function correctly delegates to the dispatcher.
        4. Integration tests verify that both GPU and CPU paths are correctly triggered based on the heuristic.

- **Story 2.5: Benchmarking for `map`**
    - **As a developer,** I want benchmarks for the `map` function,
    - **so that** I can prove the performance benefits of the GPU implementation and track regressions.
    - **Acceptance Criteria:**
        1. A `criterion` benchmark is created for the `map` function.
        2. The benchmark compares the performance of the GPU backend, the parallel CPU backend, and a simple sequential iterator.

---

## Sprint 3: Expanding the Core (`filter` and `get`)

**Goal:** To expand the library's functionality by implementing the `filter` function on both GPU and CPU backends and adding the essential `get` utility function.

**Epics:** 
- [Epic 2: Core GPU-Accelerated Collection Functions](docs/prd.md#5-epic-list)
- [Epic 3: Advanced Collection & Utility Functions](docs/prd.md#5-epic-list)

### Stories:

- **Story 3.1: GPU Implementation of `filter`**
    - **As a developer,** I want to implement the `filter` function using a GPU compute shader,
    - **so that** I can perform high-speed, data-parallel filtering on large datasets.
    - **Acceptance Criteria:**
        1. A WGSL shader is created for a parallel filtering operation. This will likely involve a two-pass approach (a pass to count/mark items and a pass to compact the results).
        2. The `GpuBackend` is updated to handle the `filter` operation.
        3. A unit test validates the GPU `filter` implementation.

- **Story 3.2: CPU Parallel Implementation of `filter`**
    - **As a developer,** I want to implement the `filter` function using Rayon,
    - **so that** a high-performance CPU fallback is available.
    - **Acceptance Criteria:**
        1. The `CpuBackend` implements `filter` using Rayon's parallel iterators.
        2. A unit test validates the CPU `filter` implementation.

- **Story 3.3: Update Dispatcher for `filter`**
    - **As a developer,** I want the `Dispatcher` to intelligently route calls to `filter`,
    - **so that** the library automatically uses the optimal backend.
    - **Acceptance Criteria:**
        1. The `Dispatcher` is updated with the heuristic for the `filter` function.
        2. Integration tests verify both GPU and CPU paths are correctly triggered.

- **Story 3.4: CPU Implementation of `get`**
    - **As a developer,** I want to implement the `get` utility function for nested data structures,
    - **so that** I can easily and safely access nested values in structs and maps.
    - **Acceptance Criteria:**
        1. A public `get` function is implemented that can access values in nested structures using a path string (e.g., "a.b.c").
        2. The implementation handles cases where the path does not exist, returning a default value or `None`.
        3. Unit tests cover various access patterns, including successful gets, failed gets, and gets with default values.

---

## Sprint 4: Polish and Release Readiness

**Goal:** To prepare the library for an initial public release by creating comprehensive documentation, refining the API, and expanding benchmark coverage.

**Epic:** [Epic 4: Benchmarking, Documentation, and API Refinement](docs/prd.md#5-epic-list)

### Stories:

- **Story 4.1: Comprehensive API Documentation**
    - **As a developer,** I want every public function, struct, and enum to have comprehensive `rustdoc` comments,
    - **so that** users can easily understand how to use the library from the generated documentation.
    - **Acceptance Criteria:**
        1. All public items have clear, well-written documentation comments.
        2. Each public function includes at least one code example that can be run with `cargo test`.
        3. The documentation for each function clearly states whether it runs on the GPU, CPU, or both, and explains the performance characteristics.

- **Story 4.2: High-Level Project Documentation**
    - **As a developer,** I want a high-quality `README.md` and usage examples,
    - **so that** new users can quickly understand the library's purpose, how to install it, and how to get started.
    - **Acceptance Criteria:**
        1. The `README.md` is updated with a project description, installation instructions, and a quick-start guide.
        2. An `examples` directory contains several standalone examples demonstrating common use cases (e.g., a basic map, a GPU-accelerated filter).

- **Story 4.3: API Ergonomics Review**
    - **As a developer,** I want to review and refine the entire public API for ergonomics and consistency,
    - **so that** the library feels intuitive and easy to use for Rust developers.
    - **Acceptance Criteria:**
        1. A review of all public function signatures is conducted.
        2. The error handling strategy is consistently applied across the entire API.
        3. The API is updated based on feedback from using it in the examples.

- **Story 4.4: Expanded Benchmark Suite**
    - **As a developer,** I want to expand the benchmark suite to cover all major functions,
    - **so that** I can provide clear performance metrics to users and prevent regressions.
    - **Acceptance Criteria:**
        1. `criterion` benchmarks are added for the `filter` function.
        2. Benchmarks compare GPU vs. CPU performance across a range of input sizes to help users understand the trade-offs.

