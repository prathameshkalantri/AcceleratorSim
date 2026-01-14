#!/usr/bin/env python3
"""
Example usage script demonstrating AcceleratorSim capabilities.
Shows how to configure and run matrix multiplication simulations.
"""

from accelerator_sim import Simulator, SimConfig, run_simulation
import json

def example_1_basic_usage():
    """Example 1: Basic GEMM simulation with default settings"""
    print("=" * 70)
    print("Example 1: Basic Usage")
    print("=" * 70)
    
    # Run a simple 256×256×256 matrix multiplication
    metrics = run_simulation(256, 256, 256)
    
    print(f"\nSimulated C = A @ B where A, B are 256×256 matrices")
    print(f"Total cycles: {metrics['total_cycles']:,}")
    print(f"Operations/cycle: {metrics['operations_per_cycle']:.2f}")
    print(f"MAC utilization: {metrics['mac_utilization']*100:.1f}%")
    print(f"Cache hit rate: {metrics['cache_hit_rate']*100:.1f}%\n")


def example_2_custom_config():
    """Example 2: Custom accelerator configuration"""
    print("=" * 70)
    print("Example 2: Custom Configuration")
    print("=" * 70)
    
    # Create a more powerful accelerator
    config = SimConfig() \
        .set_mac_array_size(32) \
        .set_tile_size(128) \
        .set_cache_size(256)  # 256 KB cache
    
    print("\nCustom accelerator config:")
    print(f"  MAC array: 32×32 = 1024 MACs")
    print(f"  Tile size: 128×128")
    print(f"  Cache size: 256 KB\n")
    
    metrics = run_simulation(1024, 1024, 1024, config)
    
    print(f"Simulated 1024×1024×1024 GEMM")
    print(f"Total cycles: {metrics['total_cycles']:,}")
    print(f"Operations/cycle: {metrics['operations_per_cycle']:.2f}")
    print(f"Cache hit rate: {metrics['cache_hit_rate']*100:.1f}%\n")


def example_3_tiling_analysis():
    """Example 3: Analyzing impact of different tile sizes"""
    print("=" * 70)
    print("Example 3: Tile Size Analysis")
    print("=" * 70)
    
    print("\nComparing tile sizes for 256×256×256 GEMM:")
    print(f"{'Tile Size':>10} | {'Cycles':>10} | {'Cache Hit %':>12} | {'Ops/Cycle':>12}")
    print("-" * 70)
    
    for tile_size in [32, 64, 128]:
        config = SimConfig().set_tile_size(tile_size)
        metrics = run_simulation(256, 256, 256, config)
        
        print(f"{tile_size:>4}×{tile_size:<4} | "
              f"{metrics['total_cycles']:>10,} | "
              f"{metrics['cache_hit_rate']*100:>11.1f}% | "
              f"{metrics['operations_per_cycle']:>12.2f}")
    
    print("\nObservation: Larger tiles reduce total cycles but may lower cache hit rate\n")


def example_4_memory_hierarchy():
    """Example 4: Exploring memory hierarchy effects"""
    print("=" * 70)
    print("Example 4: Memory Hierarchy Analysis")
    print("=" * 70)
    
    # Test with different cache sizes
    print("\nEffect of cache size on 256×256×256 GEMM:")
    print(f"{'Cache Size':>12} | {'Cycles':>10} | {'Hit Rate':>10} | {'Misses':>10}")
    print("-" * 70)
    
    for cache_kb in [32, 64, 128, 256]:
        config = SimConfig().set_cache_size(cache_kb)
        metrics = run_simulation(256, 256, 256, config)
        
        print(f"{cache_kb:>8} KB | "
              f"{metrics['total_cycles']:>10,} | "
              f"{metrics['cache_hit_rate']*100:>9.1f}% | "
              f"{metrics['cache_misses']:>10,}")
    
    print("\nObservation: Larger cache improves hit rate and reduces cycles\n")


def example_5_detailed_metrics():
    """Example 5: Examining detailed performance metrics"""
    print("=" * 70)
    print("Example 5: Detailed Performance Metrics")
    print("=" * 70)
    
    metrics = run_simulation(256, 256, 256)
    
    print("\nComplete metrics for 256×256×256 GEMM:")
    print(json.dumps(metrics, indent=2))
    print()


def main():
    """Run all examples"""
    print("\n")
    print("*" * 70)
    print("*" + " " * 68 + "*")
    print("*" + "  AcceleratorSim - Example Usage Demonstrations".center(68) + "*")
    print("*" + " " * 68 + "*")
    print("*" * 70)
    print("\n")
    
    example_1_basic_usage()
    example_2_custom_config()
    example_3_tiling_analysis()
    example_4_memory_hierarchy()
    example_5_detailed_metrics()
    
    print("=" * 70)
    print("All examples completed successfully!")
    print("=" * 70)
    print()


if __name__ == "__main__":
    main()
