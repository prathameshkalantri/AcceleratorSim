// Compute unit modeling the MAC array
//
// Simulates a 2D array of Multiply-Accumulate units that perform
// parallel matrix computations. Tracks utilization for performance analysis.

/// Execution mode for performance profiling
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExecutionMode {
    /// Hardware accelerator with parallel MAC array
    Accelerator,
    /// Sequential CPU execution baseline for comparison
    CpuBaseline,
}

/// Represents the hardware MAC (Multiply-Accumulate) array
/// Each MAC can perform one multiply-accumulate operation per cycle
pub struct ComputeUnit {
    /// Dimension of the MAC array (size x size)
    array_size: usize,

    /// Total number of MAC units available
    total_macs: usize,

    /// Number of MACs currently active in this cycle
    active_macs: usize,

    /// Cumulative count of MAC operations completed
    total_operations: u64,

    /// Number of cycles the compute unit has been busy
    busy_cycles: u64,

    /// Execution mode (accelerator or CPU baseline)
    mode: ExecutionMode,
}

impl ComputeUnit {
    /// Create a new compute unit with specified array dimensions
    pub fn new(array_size: usize) -> Self {
        Self::with_mode(array_size, ExecutionMode::Accelerator)
    }

    /// Create a new compute unit with specified execution mode
    pub fn with_mode(array_size: usize, mode: ExecutionMode) -> Self {
        Self {
            array_size,
            total_macs: array_size * array_size,
            active_macs: 0,
            total_operations: 0,
            busy_cycles: 0,
            mode,
        }
    }

    /// Execute a tile computation
    /// Supports both accelerator and CPU baseline modes for profiling comparison
    pub fn execute_tile(&mut self, tile_size: usize) -> u64 {
        // Compute operations needed for this tile
        let operations = tile_size * tile_size;

        // Calculate cycles based on execution mode
        let cycles_needed = match self.mode {
            ExecutionMode::Accelerator => {
                // Parallel execution: each cycle processes array_size x array_size MACs
                ((operations + self.total_macs - 1) / self.total_macs) as u64
            }
            ExecutionMode::CpuBaseline => {
                // Sequential CPU execution: one operation per cycle
                operations as u64
            }
        };

        self.total_operations += operations as u64;
        self.busy_cycles += cycles_needed;

        cycles_needed
    }

    /// Calculate current utilization (0.0 to 1.0)
    pub fn get_utilization(&self) -> f64 {
        if self.busy_cycles == 0 {
            return 0.0;
        }
        self.total_operations as f64 / (self.busy_cycles * self.total_macs as u64) as f64
    }

    /// Reset statistics
    pub fn reset(&mut self) {
        self.active_macs = 0;
        self.total_operations = 0;
        self.busy_cycles = 0;
    }
}
