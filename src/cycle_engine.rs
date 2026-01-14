// Cycle-level simulation engine
//
// Provides the fundamental timing mechanism for the simulator.
// Tracks current cycle count and enables cycle-accurate modeling.

/// Core timing engine that advances simulation one clock cycle at a time
/// This is the heartbeat of the entire simulator - all components synchronize to this clock
pub struct CycleEngine {
    current_cycle: u64,
}

impl CycleEngine {
    /// Create a new cycle engine starting at cycle 0
    pub fn new() -> Self {
        Self { current_cycle: 0 }
    }

    /// Advance simulation by one clock cycle
    /// All components should update their state when this is called
    pub fn tick(&mut self) {
        self.current_cycle += 1;
    }

    /// Get the current simulation cycle count
    pub fn get_cycle(&self) -> u64 {
        self.current_cycle
    }

    /// Reset the cycle counter (useful for testing or multiple runs)
    pub fn reset(&mut self) {
        self.current_cycle = 0;
    }
}

impl Default for CycleEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cycle_engine_initialization() {
        let engine = CycleEngine::new();
        assert_eq!(engine.get_cycle(), 0);
    }

    #[test]
    fn test_cycle_engine_tick() {
        let mut engine = CycleEngine::new();
        engine.tick();
        assert_eq!(engine.get_cycle(), 1);
        engine.tick();
        assert_eq!(engine.get_cycle(), 2);
    }

    #[test]
    fn test_cycle_engine_reset() {
        let mut engine = CycleEngine::new();
        engine.tick();
        engine.tick();
        engine.reset();
        assert_eq!(engine.get_cycle(), 0);
    }
}
