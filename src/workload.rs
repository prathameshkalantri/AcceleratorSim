// GEMM workload implementation
//
// Defines matrix multiplication workload with tiling strategy.
// Breaks large matrix multiply into smaller tiles for scratchpad reuse.

/// GEMM (General Matrix Multiply) workload: C = A × B
/// Models the computation C[M×N] = A[M×K] × B[K×N]
pub struct GemmWorkload {
    /// Number of rows in matrix A and output matrix C
    m: usize,

    /// Number of columns in matrix B and output matrix C
    n: usize,

    /// Shared dimension (columns of A, rows of B)
    k: usize,

    /// Tile size for blocking (same for all dimensions for simplicity)
    tile_size: usize,

    /// Current tile position in M dimension
    current_tile_m: usize,

    /// Current tile position in N dimension
    current_tile_n: usize,

    /// Current tile position in K dimension
    current_tile_k: usize,

    /// Total number of tiles to process
    total_tiles: usize,

    /// Number of tiles completed
    tiles_completed: usize,
}

impl GemmWorkload {
    /// Create a new GEMM workload with specified dimensions and tiling
    pub fn new(m: usize, n: usize, k: usize, tile_size: usize) -> Self {
        // Calculate number of tiles in each dimension
        let tiles_m = (m + tile_size - 1) / tile_size;
        let tiles_n = (n + tile_size - 1) / tile_size;
        let tiles_k = (k + tile_size - 1) / tile_size;

        Self {
            m,
            n,
            k,
            tile_size,
            current_tile_m: 0,
            current_tile_n: 0,
            current_tile_k: 0,
            total_tiles: tiles_m * tiles_n * tiles_k,
            tiles_completed: 0,
        }
    }

    /// Get the next tile to process
    /// Returns (m_start, n_start, k_start, actual_tile_m, actual_tile_n, actual_tile_k)
    /// or None if all tiles are complete
    pub fn next_tile(&mut self) -> Option<(usize, usize, usize, usize, usize, usize)> {
        if self.is_complete() {
            return None;
        }

        // Calculate actual tile dimensions (may be smaller at edges)
        let m_start = self.current_tile_m * self.tile_size;
        let n_start = self.current_tile_n * self.tile_size;
        let k_start = self.current_tile_k * self.tile_size;

        let actual_m = std::cmp::min(self.tile_size, self.m - m_start);
        let actual_n = std::cmp::min(self.tile_size, self.n - n_start);
        let actual_k = std::cmp::min(self.tile_size, self.k - k_start);

        // Advance to next tile (iterate in K, then N, then M)
        self.advance_tile();
        self.tiles_completed += 1;

        Some((m_start, n_start, k_start, actual_m, actual_n, actual_k))
    }

    /// Advance tile indices to next position
    fn advance_tile(&mut self) {
        let tiles_k = (self.k + self.tile_size - 1) / self.tile_size;
        let tiles_n = (self.n + self.tile_size - 1) / self.tile_size;

        self.current_tile_k += 1;
        if self.current_tile_k >= tiles_k {
            self.current_tile_k = 0;
            self.current_tile_n += 1;

            if self.current_tile_n >= tiles_n {
                self.current_tile_n = 0;
                self.current_tile_m += 1;
            }
        }
    }

    /// Check if all tiles have been processed
    pub fn is_complete(&self) -> bool {
        self.tiles_completed >= self.total_tiles
    }

    /// Get total number of operations for this GEMM
    /// Each output element requires K multiply-add operations
    pub fn get_total_operations(&self) -> u64 {
        (self.m * self.n * self.k * 2) as u64 // *2 for multiply + add
    }

    /// Get progress as a fraction (0.0 to 1.0)
    pub fn get_progress(&self) -> f64 {
        if self.total_tiles == 0 {
            return 1.0;
        }
        self.tiles_completed as f64 / self.total_tiles as f64
    }
}
