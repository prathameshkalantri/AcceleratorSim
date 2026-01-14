// LRU Cache implementation
//
// Models a set-associative cache with Least Recently Used eviction policy.
// Tracks cache lines and implements realistic replacement behavior.

use std::collections::{HashMap, VecDeque};

/// Cache structure with LRU eviction policy
/// Simplified model: assumes fully-associative for ease of implementation
/// In real hardware, this would be N-way set-associative
pub struct Cache {
    /// Total cache capacity in bytes
    capacity: usize,

    /// Size of each cache line in bytes
    line_size: usize,

    /// Number of cache lines that fit in the cache
    num_lines: usize,

    /// Map from cache line address to its position in LRU queue
    /// Cache line address = memory address / line_size
    cache_lines: HashMap<u64, usize>,

    /// LRU queue: most recently used at the back, least recently used at front
    lru_queue: VecDeque<u64>,

    /// Statistics
    total_accesses: u64,
    hits: u64,
    misses: u64,
    evictions: u64,
}

impl Cache {
    /// Create a new cache with specified capacity and line size
    pub fn new(capacity: usize, line_size: usize) -> Self {
        let num_lines = capacity / line_size;
        Self {
            capacity,
            line_size,
            num_lines,
            cache_lines: HashMap::new(),
            lru_queue: VecDeque::with_capacity(num_lines),
            total_accesses: 0,
            hits: 0,
            misses: 0,
            evictions: 0,
        }
    }

    /// Access a memory address and return true if hit, false if miss
    /// Updates LRU ordering on every access
    pub fn access(&mut self, address: u64) -> bool {
        self.total_accesses += 1;

        // Calculate cache line address
        let line_addr = address / self.line_size as u64;

        // Check if line is in cache
        if self.cache_lines.contains_key(&line_addr) {
            // Cache hit - update LRU position
            self.hits += 1;
            self.update_lru(line_addr);
            true
        } else {
            // Cache miss - bring line into cache
            self.misses += 1;
            self.insert_line(line_addr);
            false
        }
    }

    /// Update LRU queue: move accessed line to most-recently-used position
    fn update_lru(&mut self, line_addr: u64) {
        // Remove from current position
        self.lru_queue.retain(|&addr| addr != line_addr);
        // Add to back (most recently used)
        self.lru_queue.push_back(line_addr);
    }

    /// Insert a new cache line, evicting LRU line if cache is full
    fn insert_line(&mut self, line_addr: u64) {
        // Check if cache is full
        if self.cache_lines.len() >= self.num_lines {
            // Evict least recently used (front of queue)
            if let Some(evict_addr) = self.lru_queue.pop_front() {
                self.cache_lines.remove(&evict_addr);
                self.evictions += 1;
            }
        }

        // Insert new line
        self.cache_lines.insert(line_addr, self.cache_lines.len());
        self.lru_queue.push_back(line_addr);
    }

    /// Get cache hit rate
    pub fn get_hit_rate(&self) -> f64 {
        if self.total_accesses == 0 {
            return 0.0;
        }
        self.hits as f64 / self.total_accesses as f64
    }

    /// Get number of evictions
    pub fn get_evictions(&self) -> u64 {
        self.evictions
    }

    /// Reset cache state and statistics
    pub fn reset(&mut self) {
        self.cache_lines.clear();
        self.lru_queue.clear();
        self.total_accesses = 0;
        self.hits = 0;
        self.misses = 0;
        self.evictions = 0;
    }
}
