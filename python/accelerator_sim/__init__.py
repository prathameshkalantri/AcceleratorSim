"""
AcceleratorSim - Cycle-accurate ML accelerator simulator

This package provides a Python interface to a Rust-based simulator
for modeling ML accelerator performance at the cycle level.
"""

from accelerator_sim._core import Simulator
import json

__version__ = "0.1.0"
__all__ = ["Simulator", "run_simulation", "run_simulation_from_json", "SimConfig"]


class SimConfig:
    """
    Configuration builder for simulator parameters.
    Provides a Pythonic interface for creating configuration JSON.
    """
    
    def __init__(self):
        self.config = {
            "mac_array_size": 16,
            "scratchpad_latency": 2,
            "cache_hit_latency": 5,
            "cache_miss_latency": 50,
            "cache_size": 65536,  # 64 KB
            "cache_line_size": 64,
            "tile_size": 64,
        }
    
    def set_mac_array_size(self, size: int):
        """Set the MAC array dimension (size x size)"""
        self.config["mac_array_size"] = size
        return self
    
    def set_tile_size(self, size: int):
        """Set the GEMM tile size for blocking"""
        self.config["tile_size"] = size
        return self
    
    def set_cache_size(self, size_kb: int):
        """Set cache size in kilobytes"""
        self.config["cache_size"] = size_kb * 1024
        return self
    
    def set_latencies(self, scratchpad: int, cache_hit: int, cache_miss: int):
        """Set memory access latencies in cycles"""
        self.config["scratchpad_latency"] = scratchpad
        self.config["cache_hit_latency"] = cache_hit
        self.config["cache_miss_latency"] = cache_miss
        return self
    
    def to_json(self) -> str:
        """Convert configuration to JSON string"""
        return json.dumps(self.config)


def run_simulation(m: int, n: int, k: int, config: SimConfig = None) -> dict:
    """
    High-level function to run a GEMM simulation with the given dimensions.
    
    Args:
        m: Number of rows in matrix A (and output matrix C)
        n: Number of columns in matrix B (and output matrix C)
        k: Shared dimension (columns of A, rows of B)
        config: Optional SimConfig object (uses defaults if not provided)
    
    Returns:
        Dictionary containing simulation metrics
    """
    if config is None:
        config = SimConfig()
    
    sim = Simulator(config.to_json())
    metrics_json = sim.run_gemm(m, n, k)
    return json.loads(metrics_json)


def run_simulation_from_json(config_json: str) -> str:
    """
    Run simulation with full configuration specified in JSON format.
    
    Args:
        config_json: JSON string containing all configuration including matrix dimensions
                     Must include: mac_array_size, matrix_m, matrix_n, matrix_k, tile_size,
                     scratchpad_latency, cache_hit_latency, cache_miss_latency,
                     cache_size, cache_line_size
    
    Returns:
        JSON string containing simulation metrics
    """
    config = json.loads(config_json)
    
    # Extract matrix dimensions
    m = config.pop("matrix_m")
    n = config.pop("matrix_n")
    k = config.pop("matrix_k")
    
    # Create simulator with remaining config
    sim = Simulator(json.dumps(config))
    return sim.run_gemm(m, n, k)
