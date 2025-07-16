# Rust Lodash Port with GPU Acceleration Architecture Document

## 1. Introduction

This document outlines the overall project architecture for the Rust Lodash Port with GPU Acceleration library. Its primary goal is to serve as the guiding architectural blueprint for development, ensuring consistency and adherence to chosen patterns and technologies. This architecture is derived from the requirements and goals specified in the [Product Requirements Document (PRD)](./prd.md).

### 1.1. Starter Template or Existing Project

N/A. This is a greenfield project, and the architecture will be designed from scratch.

### 1.2. Change Log

| Date       | Version | Description                     | Author  |
|------------|---------|---------------------------------|---------|
| 2025-07-16 | 0.1.0   | Initial draft of the architecture. | Winston |

---

## 2. High Level Architecture

### 2.1. Technical Summary

The architecture is designed as a high-performance Rust library with a dual-backend system. The core design principle is to abstract computational logic, allowing functions to be executed on either a GPU (via WebGPU/`wgpu`) for massively parallel workloads or on the CPU (via `rayon`) for smaller tasks or when a GPU is unavailable. A central dispatcher will intelligently route operations to the optimal backend, providing a simple, unified API to the end-user. This approach directly supports the PRD goals of achieving superior performance while maintaining ease of use and broad compatibility.

### 2.2. High Level Overview

The system follows a modular, layered architecture contained within a **Monorepo**. The primary architectural pattern is the **Strategy Pattern**, where the execution backend (GPU or CPU) is selected at runtime. The user interacts with a simple public API, which delegates calls to a `Dispatcher` component. The dispatcher analyzes the context (e.g., data size, user preference, GPU availability) and invokes the appropriate implementation from either the `GpuBackend` or `CpuBackend` module. This design decouples the core logic from the execution environment, facilitating testing and future expansion.

### 2.3. High Level Project Diagram

```mermaid
graph TD
    subgraph User Facing API
        A[Public Functions e.g., map, filter]
    end

    subgraph Core Logic
        B[Dispatcher]
    end

    subgraph Backends
        C[GpuBackend]
        D[CpuBackend]
    end

    subgraph GPU Execution
        E[wgpu Abstraction]
        F[WGSL Shaders]
    end

    subgraph CPU Execution
        G[Rayon Parallel Iterator]
    end

    A --> B
    B -->|Large Data / GPU Available| C
    B -->|Small Data / No GPU| D
    C --> E
    E --> F
    D --> G
```

### 2.4. Architectural and Design Patterns

- **Strategy Pattern:** To select the execution backend (GPU/CPU) at runtime. This allows for flexible and dynamic performance optimization without cluttering the client-facing API.
- **Module Pattern:** To organize Lodash functions into logical groups (e.g., `array`, `collection`, `object`) within the public API, mirroring the original library's structure and improving discoverability.
- **Facade Pattern:** The public API acts as a facade, simplifying the interface to the more complex underlying system of dispatchers and backends.
- **Builder Pattern:** To construct complex GPU compute pipelines and bind groups in a more readable and manageable way.

---

## 3. Tech Stack

This section provides the definitive technology selection for the project. All development must adhere to these choices.

| Category          | Technology | Version | Purpose                                     | Rationale                                                                 |
|-------------------|------------|---------|---------------------------------------------|---------------------------------------------------------------------------|
| **Language**      | Rust       | 1.79.0  | Primary development language                | Provides memory safety, performance, and a strong type system.            |
| **GPU API**       | WebGPU     | -       | Graphics and compute API for GPU acceleration | Modern, cross-platform, and safer than other GPU APIs.                    |
| **GPU Backend**   | `wgpu`     | 0.20.0  | Rust implementation of WebGPU               | The de-facto standard for WebGPU in Rust, providing portability.          |
| **CPU Parallelism**| `rayon`    | 1.10.0  | Data parallelism library for CPUs           | Easy to use and provides excellent performance for parallelizing iterators. |
| **Async Runner**  | `pollster` | 0.3.0   | Simple executor for blocking on futures     | Used to run `wgpu`'s async initialization functions in a sync context.    |
| **Testing**       | `criterion`| 0.5.1   | Benchmarking library                        | For performance testing and regression analysis.                          |
| **CI/CD**         | GitHub Actions | -   | Automation of builds, tests, and publishing | Integrates seamlessly with the GitHub repository.                         |

---

## 4. Components

### 4.1. `lodestone` (Public API)

- **Responsibility:** Provides the public-facing, ergonomic API for users. This component will contain modules (`array`, `collection`, etc.) that group Lodash functions. It acts as a facade, delegating all calls to the `Dispatcher`.
- **Key Interfaces:** `lodestone::array::map()`, `lodestone::collection::filter()`, etc.
- **Dependencies:** `Dispatcher`.
- **Technology Stack:** Rust.

### 4.2. `Dispatcher`

- **Responsibility:** The brain of the library. It receives function calls from the Public API and decides which backend to use based on a set of rules (e.g., data size, GPU availability, user hints).
- **Key Interfaces:** `dispatch_unary_op()`, `dispatch_binary_op()`.
- **Dependencies:** `GpuBackend`, `CpuBackend`, `GpuContext`.
- **Technology Stack:** Rust.

### 4.3. `GpuContext`

- **Responsibility:** Manages the global state for the WebGPU interface, including the `wgpu` device, queue, and adapter. It will be initialized lazily on the first GPU-bound call.
- **Key Interfaces:** `get_device()`, `get_queue()`.
- **Dependencies:** `wgpu`, `pollster`, `once_cell`, `thiserror`.
- **Technology Stack:** Rust, `wgpu`.

### 4.4. `GpuBackend`

- **Responsibility:** Executes operations on the GPU. This component is responsible for managing compute shaders, creating pipelines, managing buffers, and dispatching compute jobs.
- **Key Interfaces:** `execute_map()`, `execute_filter()`.
- **Dependencies:** `GpuContext`, `wgpu`.
- **Technology Stack:** Rust, `wgpu`, WGSL.

### 4.5. `CpuBackend`

- **Responsibility:** Executes operations on the CPU using parallel processing.
- **Key Interfaces:** `execute_map()`, `execute_filter()`.
- **Dependencies:** `rayon`.
- **Technology Stack:** Rust, `rayon`.

---

## 5. Source Tree

```plaintext
rust_webgpu_lodash/
├── .cargo/                 # Cargo configuration
├── .github/                # GitHub Actions CI/CD workflows
│   └── workflows/
│       └── ci.yml
├── docs/                   # Project documentation
│   ├── prd.md
│   └── architecture.md
├── examples/               # Usage examples for the library
│   └── basic_map.rs
├── src/                    # Library source code
│   ├── array/              # Lodash array functions
│   │   └── mod.rs
│   ├── collection/         # Lodash collection functions
│   │   └── mod.rs
│   ├── gpu/                # GPU-specific logic
│   │   ├── backend.rs      # GpuBackend component
│   │   ├── context.rs      # GpuContext component
│   │   ├── mod.rs
│   │   └── shaders/        # WGSL compute shaders
│   │       └── map.wgsl
│   ├── cpu/                # CPU-specific logic
│   │   ├── backend.rs      # CpuBackend component
│   │   └── mod.rs
│   ├── dispatcher.rs       # Dispatcher component
│   └── lib.rs              # Crate root and public API
├── tests/                  # Integration tests
│   └── map_test.rs
├── benches/                # Criterion benchmarks
│   └── map_benchmark.rs
├── Cargo.toml              # Crate manifest
└── README.md
```

---

## 6. Infrastructure and Deployment

### 6.1. Infrastructure as Code

- **Tool:** N/A. As a library, it does not manage its own infrastructure. Consumers of the library will manage their own infrastructure.

### 6.2. Deployment Strategy

- **Strategy:** The library will be published to `crates.io`.
- **CI/CD Platform:** GitHub Actions.
- **Pipeline Configuration:** The CI/CD pipeline, defined in `.github/workflows/ci.yml`, will be responsible for:
    1.  **Linting:** Running `cargo clippy`.
    2.  **Testing:** Running `cargo test` for all unit and integration tests.
    3.  **Benchmarking:** Running `cargo bench` to detect performance regressions (on a schedule or specific trigger).
    4.  **Publishing:** A manual or tag-triggered workflow will publish the crate to `crates.io`.

### 6.3. Environments

- **Development:** Local developer machines.
- **CI:** GitHub Actions runners.
- **Production:** `crates.io` serves as the production registry.

---

## 7. Error Handling Strategy

- **Error Type:** A custom, comprehensive `Error` enum will be created for the library. This enum will encapsulate different failure modes, including:
    - `GpuError(String)`: For GPU-specific issues like shader compilation failures, buffer creation errors, or out-of-memory conditions.
    - `IoError(std::io::Error)`: For any I/O related issues.
    - `ShapeError(String)`: For errors related to incompatible data shapes or sizes.
- **Result Type:** All fallible public functions will return a `Result<T, lodestone::Error>`.
- **Logging:** The `log` crate will be used to provide structured logging. Users of the library can then integrate with their own logging solutions (e.g., `env_logger`, `tracing`). Verbose logs will be available behind a feature flag to debug GPU interactions.
