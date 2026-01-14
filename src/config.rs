// Configuration structures for simulator parameters
//
// Defines all configurable aspects of the accelerator model including
// compute capabilities, memory latencies, and cache characteristics.

use serde::{Deserialize, Serialize};

/// Top-level simulator configuration
/// All parameters can be overridden via JSON input from Python frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulatorConfig {
    /// Size of the MAC array (e.g., 16 means 16x16 = 256 MACs)
    pub mac_array_size: usize,

    /// Latency in cycles to access scratchpad SRAM
    pub scratchpad_latency: u64,

    /// Latency in cycles for cache hit
    pub cache_hit_latency: u64,

    /// Latency in cycles for cache miss (DRAM access)
    pub cache_miss_latency: u64,

    /// Total cache size in bytes
    pub cache_size: usize,

    /// Cache line size in bytes
    pub cache_line_size: usize,

    /// Default tile size for GEMM tiling (e.g., 64x64)
    pub tile_size: usize,
}

impl Default for SimulatorConfig {
    /// Default configuration matching the project specification
    fn default() -> Self {
        Self {
            mac_array_size: 16,     // 16x16 MAC array
            scratchpad_latency: 2,  // 2 cycles for scratchpad access
            cache_hit_latency: 5,   // 5 cycles for L1 cache hit
            cache_miss_latency: 50, // 50 cycles for DRAM access
            cache_size: 64 * 1024,  // 64 KB cache
            cache_line_size: 64,    // 64-byte cache lines
            tile_size: 64,          // 64x64 tiles for GEMM
        }
    }
}

impl SimulatorConfig {
    /// Validate configuration parameters for consistency
    pub fn validate(&self) -> Result<(), String> {
        if self.mac_array_size == 0 {
            return Err("MAC array size must be greater than 0".to_string());
        }
        if self.cache_size % self.cache_line_size != 0 {
            return Err("Cache size must be a multiple of cache line size".to_string());
        }
        if self.tile_size == 0 {
            return Err("Tile size must be greater than 0".to_string());
        }
        if self.scratchpad_latency >= self.cache_hit_latency {
            return Err("Scratchpad should be faster than cache".to_string());
        }
        if self.cache_hit_latency >= self.cache_miss_latency {
            return Err("Cache hit should be faster than cache miss".to_string());
        }
        Ok(())
    }
}
