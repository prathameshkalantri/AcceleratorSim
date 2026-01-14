// AcceleratorSim - Cycle-accurate ML accelerator simulator
//
// This module provides the core simulation engine for modeling a simplified
// ML accelerator with MAC arrays, memory hierarchy, and cache behavior.

use pyo3::prelude::*;

mod cache;
mod compute;
mod config;
mod cycle_engine;
mod memory;
mod metrics;
mod scheduler;
mod workload;
mod validation;

pub use cache::Cache;
pub use compute::{ComputeUnit, ExecutionMode};
pub use config::SimulatorConfig;
pub use cycle_engine::CycleEngine;
pub use validation::{validate_config, ValidationError};
pub use memory::MemorySubsystem;
pub use metrics::SimulationMetrics;
pub use scheduler::Scheduler;
pub use workload::GemmWorkload;

/// Main simulator interface exposed to Python
/// Orchestrates all components and manages simulation lifecycle
#[pyclass]
pub struct Simulator {
    config: SimulatorConfig,
    engine: CycleEngine,
    compute: ComputeUnit,
    memory: MemorySubsystem,
    scheduler: Scheduler,
    metrics: SimulationMetrics,
}

#[pymethods]
impl Simulator {
    #[new]
    fn new(config_json: &str) -> PyResult<Self> {
        let config: SimulatorConfig = serde_json::from_str(config_json)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;

        Ok(Simulator {
            engine: CycleEngine::new(),
            compute: ComputeUnit::new(config.mac_array_size),
            memory: MemorySubsystem::new(
                config.scratchpad_latency,
                config.cache_hit_latency,
                config.cache_miss_latency,
            ),
            scheduler: Scheduler::new(),
            metrics: SimulationMetrics::new(),
            config,
        })
    }

    /// Execute a GEMM workload and return metrics as JSON
    fn run_gemm(&mut self, m: usize, n: usize, k: usize) -> PyResult<String> {
        // Validate configuration before running
        if let Err(e) = validate_config(&self.config) {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "Invalid configuration: {}", e
            )));
        }
        
        let mut workload = GemmWorkload::new(m, n, k, self.config.tile_size);
        let mut compute_cycles_total = 0u64;

        // Main simulation loop - process each tile with full memory modeling
        while let Some((_m_start, _n_start, _k_start, tile_m, tile_n, tile_k)) =
            workload.next_tile()
        {
            // Step 1: Load tile A from memory to scratchpad
            // Simulate loading tile_m * tile_k elements
            let load_a_addr = (_m_start * k + _k_start) as u64;
            let load_a_latency = self.memory.access(load_a_addr, false);

            for _ in 0..load_a_latency {
                self.engine.tick();
            }

            // Step 2: Load tile B from memory to scratchpad
            // Simulate loading tile_k * tile_n elements
            let load_b_addr = (_k_start * n + _n_start) as u64;
            let load_b_latency = self.memory.access(load_b_addr, false);

            for _ in 0..load_b_latency {
                self.engine.tick();
            }

            // Step 3: Execute tile computation on MAC array
            // The actual tile size for computation is the minimum dimension
            let compute_cycles = self.compute.execute_tile(tile_m.min(tile_n).min(tile_k));
            compute_cycles_total += compute_cycles;

            for _ in 0..compute_cycles {
                self.engine.tick();
            }

            // Step 4: Store result tile C back to memory
            // Simulate storing tile_m * tile_n elements
            let store_c_addr = (_m_start * n + _n_start) as u64;
            let store_c_latency = self.memory.access(store_c_addr, false);

            for _ in 0..store_c_latency {
                self.engine.tick();
            }
        }

        // Collect final statistics from all components
        let (cache_hits, cache_misses, cache_evictions) = self.memory.get_cache_stats();
        let scratchpad_accesses = self.memory.get_scratchpad_accesses();

        // Update metrics with final statistics
        self.metrics.update(
            self.engine.get_cycle(),
            self.scheduler.get_stall_cycles(),
            compute_cycles_total,
            workload.get_total_operations(),
            self.compute.get_utilization(),
            cache_hits,
            cache_misses,
            cache_evictions,
            scratchpad_accesses,
        );

        // Serialize metrics to JSON for Python consumption
        let metrics_json = serde_json::to_string_pretty(&self.metrics)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;

        Ok(metrics_json)
    }

    /// Return current cycle count
    fn get_cycle_count(&self) -> u64 {
        self.engine.get_cycle()
    }
}

/// Python module definition
#[pymodule]
fn _core(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<Simulator>()?;
    Ok(())
}
