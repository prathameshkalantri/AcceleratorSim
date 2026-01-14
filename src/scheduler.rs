// Instruction scheduler
//
// Implements in-order instruction issue with stall handling.
// Issues one instruction per cycle when resources are available.

/// Instruction types that the accelerator can execute
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Instruction {
    /// Load data from memory to scratchpad
    Load { address: u64, size: usize },

    /// Execute computation on MAC array
    Compute { tile_size: usize },

    /// Store results from scratchpad to memory
    Store { address: u64, size: usize },

    /// No operation (used for stalls)
    Nop,
}

/// Scheduler state for tracking instruction pipeline
pub struct Scheduler {
    /// Queue of instructions waiting to execute
    instruction_queue: Vec<Instruction>,

    /// Current instruction being executed
    current_instruction: Option<Instruction>,

    /// Cycles remaining for current instruction to complete
    cycles_remaining: u64,

    /// Total number of stall cycles (when waiting for resources)
    total_stall_cycles: u64,

    /// Total instructions issued
    instructions_issued: u64,
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            instruction_queue: Vec::new(),
            current_instruction: None,
            cycles_remaining: 0,
            total_stall_cycles: 0,
            instructions_issued: 0,
        }
    }

    /// Add an instruction to the queue
    pub fn enqueue(&mut self, instruction: Instruction) {
        self.instruction_queue.push(instruction);
    }

    /// Try to issue the next instruction (in-order)
    /// Returns true if instruction was issued, false if stalled
    pub fn try_issue(&mut self) -> bool {
        // If currently executing an instruction, can't issue new one
        if self.current_instruction.is_some() && self.cycles_remaining > 0 {
            self.total_stall_cycles += 1;
            return false;
        }

        // Try to issue next instruction from queue
        if let Some(instruction) = self.instruction_queue.first() {
            self.current_instruction = Some(*instruction);
            self.instruction_queue.remove(0);
            self.instructions_issued += 1;

            // Set initial cycles for this instruction
            // (actual latency will be determined by memory/compute units)
            self.cycles_remaining = 1;
            true
        } else {
            false
        }
    }

    /// Advance scheduler by one cycle
    pub fn tick(&mut self) {
        if self.cycles_remaining > 0 {
            self.cycles_remaining -= 1;
        }

        // If instruction completed, clear current instruction
        if self.cycles_remaining == 0 {
            self.current_instruction = None;
        }
    }

    /// Set remaining cycles for current instruction (used by execution units)
    pub fn set_latency(&mut self, cycles: u64) {
        self.cycles_remaining = cycles;
    }

    /// Check if scheduler is idle (no current instruction, empty queue)
    pub fn is_idle(&self) -> bool {
        self.current_instruction.is_none() && self.instruction_queue.is_empty()
    }

    /// Get total stall cycles for metrics
    pub fn get_stall_cycles(&self) -> u64 {
        self.total_stall_cycles
    }

    /// Reset scheduler state
    pub fn reset(&mut self) {
        self.instruction_queue.clear();
        self.current_instruction = None;
        self.cycles_remaining = 0;
        self.total_stall_cycles = 0;
        self.instructions_issued = 0;
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}
