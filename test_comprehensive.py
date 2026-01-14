#!/usr/bin/env python3
"""
Comprehensive test suite for AcceleratorSim.
Tests different GEMM sizes and analyzes performance metrics.
"""

from accelerator_sim import Simulator, SimConfig, run_simulation
import json
import time

def print_separator():
    print("=" * 70)

def print_metrics(metrics, title="Simulation Results"):
    print(f"\n{title}")
    print("-" * 70)
    print(f"Total Cycles:          {metrics['total_cycles']:,}")
    print(f"Compute Cycles:        {metrics['compute_cycles']:,}")
    print(f"Stall Cycles:          {metrics['stall_cycles']:,}")
    print(f"Total Operations:      {metrics['total_operations']:,}")
    print(f"MAC Utilization:       {metrics['mac_utilization']*100:.2f}%")
    print(f"Cache Hit Rate:        {metrics['cache_hit_rate']*100:.2f}%")
    print(f"Cache Hits:            {metrics['cache_hits']:,}")
    print(f"Cache Misses:          {metrics['cache_misses']:,}")
    print(f"Cache Evictions:       {metrics['cache_evictions']:,}")
    print(f"Operations/Cycle:      {metrics['operations_per_cycle']:.2f}")
    print("-" * 70)

print_separator()
print("AcceleratorSim - Comprehensive Test Suite")
print_separator()

# Test configurations
test_cases = [
    ("Tiny GEMM (64×64×64)", 64, 64, 64),
    ("Small GEMM (128×128×128)", 128, 128, 128),
    ("Medium GEMM (256×256×256)", 256, 256, 256),
    ("Large GEMM (512×512×512)", 512, 512, 512),
]

# Run tests with default configuration
print("\n[Phase 1] Testing with Default Configuration (16×16 MAC, 64×64 tiles)")
print_separator()

config = SimConfig()
print(f"Configuration: {json.dumps(json.loads(config.to_json()), indent=2)}\n")

for name, m, n, k in test_cases:
    print(f"\nRunning: {name}")
    start_time = time.time()
    
    try:
        metrics = run_simulation(m, n, k, config)
        elapsed = time.time() - start_time
        
        print(f"✓ Completed in {elapsed:.3f}s")
        print_metrics(metrics, f"{name} - Metrics")
        
    except Exception as e:
        print(f"✗ Failed: {e}")

# Test with custom configuration
print("\n\n[Phase 2] Testing with Custom Configuration (32×32 MAC, 128×128 tiles)")
print_separator()

custom_config = SimConfig() \
    .set_mac_array_size(32) \
    .set_tile_size(128) \
    .set_cache_size(128)

print(f"Configuration: {json.dumps(json.loads(custom_config.to_json()), indent=2)}\n")

# Test medium GEMM with custom config
name, m, n, k = test_cases[2]  # 256×256×256
print(f"\nRunning: {name} with custom config")
start_time = time.time()

try:
    metrics = run_simulation(m, n, k, custom_config)
    elapsed = time.time() - start_time
    
    print(f"✓ Completed in {elapsed:.3f}s")
    print_metrics(metrics, f"{name} (Custom Config) - Metrics")
    
except Exception as e:
    print(f"✗ Failed: {e}")

# Performance comparison
print("\n\n[Phase 3] Performance Analysis")
print_separator()

print("\nComparing different tile sizes for 256×256×256 GEMM:")
tile_sizes = [32, 64, 128, 256]

for tile_size in tile_sizes:
    config_test = SimConfig().set_tile_size(tile_size)
    start_time = time.time()
    
    try:
        metrics = run_simulation(256, 256, 256, config_test)
        elapsed = time.time() - start_time
        
        print(f"\nTile Size {tile_size}×{tile_size}:")
        print(f"  Total Cycles:      {metrics['total_cycles']:,}")
        print(f"  Cache Hit Rate:    {metrics['cache_hit_rate']*100:.1f}%")
        print(f"  MAC Utilization:   {metrics['mac_utilization']*100:.1f}%")
        print(f"  Sim Time:          {elapsed:.3f}s")
        
    except Exception as e:
        print(f"  ✗ Failed: {e}")

print("\n")
print_separator()
print("Test Suite Complete!")
print_separator()
