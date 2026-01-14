#!/usr/bin/env python3
"""
Simple test script to verify the simulator builds and runs correctly.
"""

from accelerator_sim import Simulator, SimConfig, run_simulation
import json

print("=" * 60)
print("AcceleratorSim - Basic Functionality Test")
print("=" * 60)

# Test 1: Default configuration
print("\n[Test 1] Creating simulator with default configuration...")
config = SimConfig()
print(f"Config: {json.loads(config.to_json())}")

try:
    sim = Simulator(config.to_json())
    print("✓ Simulator created successfully")
    print(f"  Initial cycle count: {sim.get_cycle_count()}")
except Exception as e:
    print(f"✗ Failed to create simulator: {e}")
    exit(1)

# Test 2: Custom configuration
print("\n[Test 2] Creating simulator with custom configuration...")
custom_config = SimConfig() \
    .set_mac_array_size(32) \
    .set_tile_size(128) \
    .set_cache_size(128)

print(f"Custom config: {json.loads(custom_config.to_json())}")

try:
    sim2 = Simulator(custom_config.to_json())
    print("✓ Custom simulator created successfully")
except Exception as e:
    print(f"✗ Failed to create custom simulator: {e}")
    exit(1)

# Test 3: Run a small GEMM simulation
print("\n[Test 3] Running small GEMM simulation (64x64x64)...")
try:
    # Note: The actual simulation loop is not fully implemented yet
    # This will return placeholder metrics
    metrics = run_simulation(64, 64, 64, config)
    print("✓ Simulation completed")
    print(f"  Metrics keys: {list(metrics.keys())}")
except Exception as e:
    print(f"✗ Simulation failed: {e}")
    print(f"  This is expected - full simulation loop not yet implemented")

print("\n" + "=" * 60)
print("Basic functionality tests complete!")
print("=" * 60)
print("\nNext steps:")
print("  - Implement full simulation loop in lib.rs")
print("  - Connect all components (compute, memory, scheduler)")
print("  - Add comprehensive testing")
