// Memory subsystem modeling scratchpad, cache, and DRAM
//
// Implements the memory hierarchy with different latency tiers.
// Coordinates between fast scratchpad SRAM and slower cache/DRAM.

use crate::cache::Cache;

/// Memory access type for tracking different latency paths
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MemoryAccessType {
    Scratchpad,
    Cache,
    Dram,
}

/// Memory subsystem managing the complete storage hierarchy
/// Scratchpad -> Cache -> DRAM with increasing latency
pub struct MemorySubsystem {
    /// Latency for scratchpad (SRAM) access in cycles
    scratchpad_latency: u64,

    /// Latency for cache hit in cycles
    cache_hit_latency: u64,

    /// Latency for cache miss (DRAM access) in cycles
    cache_miss_latency: u64,

    /// The actual cache structure with LRU eviction
    cache: Cache,

    /// Statistics
    scratchpad_accesses: u64,
    cache_hits: u64,
    cache_misses: u64,
}

impl MemorySubsystem {
    pub fn new(scratchpad_latency: u64, cache_hit_latency: u64, cache_miss_latency: u64) -> Self {
        // Cache will be properly initialized with size parameters
        Self {
            scratchpad_latency,
            cache_hit_latency,
            cache_miss_latency,
            cache: Cache::new(65536, 64), // 64KB cache, 64-byte lines
            scratchpad_accesses: 0,
            cache_hits: 0,
            cache_misses: 0,
        }
    }

    /// Access memory and return the latency incurred
    /// Address determines whether this hits cache or goes to DRAM
    pub fn access(&mut self, address: u64, is_scratchpad: bool) -> u64 {
        if is_scratchpad {
            self.scratchpad_accesses += 1;
            return self.scratchpad_latency;
        }

        // Check cache for the address
        if self.cache.access(address) {
            self.cache_hits += 1;
            self.cache_hit_latency
        } else {
            self.cache_misses += 1;
            self.cache_miss_latency
        }
    }

    /// Get cache hit rate for metrics
    pub fn get_cache_hit_rate(&self) -> f64 {
        let total = self.cache_hits + self.cache_misses;
        if total == 0 {
            return 0.0;
        }
        self.cache_hits as f64 / total as f64
    }

    /// Get cache statistics (hits, misses, evictions)
    pub fn get_cache_stats(&self) -> (u64, u64, u64) {
        (
            self.cache_hits,
            self.cache_misses,
            self.cache.get_evictions(),
        )
    }

    /// Get scratchpad access count
    pub fn get_scratchpad_accesses(&self) -> u64 {
        self.scratchpad_accesses
    }

    /// Reset all statistics
    pub fn reset(&mut self) {
        self.scratchpad_accesses = 0;
        self.cache_hits = 0;
        self.cache_misses = 0;
        self.cache.reset();
    }
}
