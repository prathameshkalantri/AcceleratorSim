// Configuration validation to catch errors early
//
// Validates simulator configurations to prevent runtime failures
// and ensure sensible parameter combinations

use crate::config::SimulatorConfig;

/// Validation error types
#[derive(Debug)]
pub enum ValidationError {
    InvalidArraySize(String),
    InvalidMatrixDimensions(String),
    InvalidTileSize(String),
    InvalidMemoryHierarchy(String),
    InvalidLatency(String),
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ValidationError::InvalidArraySize(msg) => write!(f, "Invalid MAC array size: {}", msg),
            ValidationError::InvalidMatrixDimensions(msg) => write!(f, "Invalid matrix dimensions: {}", msg),
            ValidationError::InvalidTileSize(msg) => write!(f, "Invalid tile size: {}", msg),
            ValidationError::InvalidMemoryHierarchy(msg) => write!(f, "Invalid memory hierarchy: {}", msg),
            ValidationError::InvalidLatency(msg) => write!(f, "Invalid latency: {}", msg),
        }
    }
}

impl std::error::Error for ValidationError {}

/// Validates a simulator configuration
/// Returns Ok(()) if valid, Err with details if invalid
pub fn validate_config(config: &SimulatorConfig) -> Result<(), ValidationError> {
    // Validate MAC array size
    if config.mac_array_size == 0 {
        return Err(ValidationError::InvalidArraySize(
            "MAC array size must be greater than 0".to_string()
        ));
    }
    
    if config.mac_array_size > 128 {
        return Err(ValidationError::InvalidArraySize(
            format!("MAC array size {} exceeds reasonable limit (128)", config.mac_array_size)
        ));
    }
    
    // Validate tile size
    if config.tile_size == 0 {
        return Err(ValidationError::InvalidTileSize(
            "Tile size must be greater than 0".to_string()
        ));
    }
    
    // Validate memory hierarchy (scratchpad should be faster than cache than DRAM)
    if config.scratchpad_latency >= config.cache_hit_latency {
        return Err(ValidationError::InvalidMemoryHierarchy(
            format!(
                "Scratchpad latency ({}) must be less than cache latency ({})",
                config.scratchpad_latency, config.cache_hit_latency
            )
        ));
    }
    
    if config.cache_hit_latency >= config.cache_miss_latency {
        return Err(ValidationError::InvalidMemoryHierarchy(
            format!(
                "Cache latency ({}) must be less than DRAM latency ({})",
                config.cache_hit_latency, config.cache_miss_latency
            )
        ));
    }
    
    // Validate latency values are reasonable
    if config.scratchpad_latency == 0 {
        return Err(ValidationError::InvalidLatency(
            "Scratchpad latency must be at least 1 cycle".to_string()
        ));
    }
    
    if config.cache_miss_latency > 1000 {
        return Err(ValidationError::InvalidLatency(
            format!("DRAM latency {} exceeds reasonable limit (1000 cycles)", config.cache_miss_latency)
        ));
    }
    
    // Validate memory sizes
    if config.cache_size == 0 {
        return Err(ValidationError::InvalidMemoryHierarchy(
            "Cache size must be greater than 0".to_string()
        ));
    }
    
    if config.cache_line_size == 0 || (config.cache_line_size & (config.cache_line_size - 1)) != 0 {
        return Err(ValidationError::InvalidMemoryHierarchy(
            "Cache line size must be a power of 2".to_string()
        ));
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    fn default_config() -> SimulatorConfig {
        SimulatorConfig {
            mac_array_size: 16,
            scratchpad_latency: 2,
            cache_hit_latency: 5,
            cache_miss_latency: 50,
            cache_size: 65536,
            cache_line_size: 64,
            tile_size: 64,
        }
    }
    
    #[test]
    fn test_valid_config() {
        let config = default_config();
        assert!(validate_config(&config).is_ok());
    }
    
    #[test]
    fn test_zero_array_size() {
        let mut config = default_config();
        config.mac_array_size = 0;
        assert!(validate_config(&config).is_err());
    }
    
    #[test]
    fn test_invalid_memory_hierarchy() {
        let mut config = default_config();
        config.scratchpad_latency = 10;
        config.cache_hit_latency = 5;
        assert!(validate_config(&config).is_err());
    }
}
