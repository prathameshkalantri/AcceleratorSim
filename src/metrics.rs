// Metrics collection and reporting
//
// Aggregates performance statistics from all simulator components
// and provides JSON serialization for output.

use serde::{Deserialize, Serialize};

/// Complete simulation metrics exported to Python
/// All fields are serializable to JSON for easy analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationMetrics {
    /// Total cycles elapsed in simulation
    pub total_cycles: u64,

    /// Cycles spent waiting for resources (stalls)
    pub stall_cycles: u64,

    /// Cycles where compute units were active
    pub compute_cycles: u64,

    /// Total MAC operations performed
    pub total_operations: u64,

    /// Average MAC array utilization (0.0 to 1.0)
    pub mac_utilization: f64,

    /// Cache statistics
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub cache_hit_rate: f64,
    pub cache_evictions: u64,

    /// Memory access counts by type
    pub scratchpad_accesses: u64,
    pub dram_accesses: u64,

    /// Throughput metric (operations per cycle)
    pub operations_per_cycle: f64,
}

impl SimulationMetrics {
    pub fn new() -> Self {
        Self {
            total_cycles: 0,
            stall_cycles: 0,
            compute_cycles: 0,
            total_operations: 0,
            mac_utilization: 0.0,
            cache_hits: 0,
            cache_misses: 0,
            cache_hit_rate: 0.0,
            cache_evictions: 0,
            scratchpad_accesses: 0,
            dram_accesses: 0,
            operations_per_cycle: 0.0,
        }
    }

    /// Update metrics from simulator components
    /// This would be called at the end of simulation
    pub fn update(
        &mut self,
        total_cycles: u64,
        stall_cycles: u64,
        compute_cycles: u64,
        total_operations: u64,
        mac_utilization: f64,
        cache_hits: u64,
        cache_misses: u64,
        cache_evictions: u64,
        scratchpad_accesses: u64,
    ) {
        self.total_cycles = total_cycles;
        self.stall_cycles = stall_cycles;
        self.compute_cycles = compute_cycles;
        self.total_operations = total_operations;
        self.mac_utilization = mac_utilization;
        self.cache_hits = cache_hits;
        self.cache_misses = cache_misses;
        self.cache_evictions = cache_evictions;
        self.scratchpad_accesses = scratchpad_accesses;
        self.dram_accesses = cache_misses; // Each miss goes to DRAM

        // Calculate derived metrics
        if self.total_cycles > 0 {
            self.operations_per_cycle = self.total_operations as f64 / self.total_cycles as f64;
        }

        let total_cache_accesses = cache_hits + cache_misses;
        if total_cache_accesses > 0 {
            self.cache_hit_rate = cache_hits as f64 / total_cache_accesses as f64;
        }
    }

    /// Create a summary string for console output
    pub fn summary(&self) -> String {
        format!(
            "Simulation Results:\n\
             ==================\n\
             Total Cycles:        {}\n\
             Stall Cycles:        {} ({:.1}%)\n\
             Compute Cycles:      {}\n\
             Total Operations:    {}\n\
             MAC Utilization:     {:.1}%\n\
             Cache Hit Rate:      {:.1}%\n\
             Cache Evictions:     {}\n\
             Ops/Cycle:           {:.2}",
            self.total_cycles,
            self.stall_cycles,
            (self.stall_cycles as f64 / self.total_cycles as f64) * 100.0,
            self.compute_cycles,
            self.total_operations,
            self.mac_utilization * 100.0,
            self.cache_hit_rate * 100.0,
            self.cache_evictions,
            self.operations_per_cycle
        )
    }
}

impl Default for SimulationMetrics {
    fn default() -> Self {
        Self::new()
    }
}
