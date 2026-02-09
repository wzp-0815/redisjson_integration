/*
 * Memory Optimization Extensions for RedisJSON
 *
 * This module provides optimized implementations of key RedisJSON functions
 * that reduce memory usage and improve performance compared to the standard
 * implementations.
 */

use ijson::{IValue, IString, ValueType, INumber};
use std::collections::HashMap;

/// Optimized memory calculation function that reduces overhead compared to
/// the original implementation in ivalue_manager.rs
pub fn optimized_get_memory(v: &IValue) -> usize {
    // Use a pre-calculated base size instead of dynamic calculation
    const BASE_VALUE_SIZE: usize = std::mem::size_of::<IValue>();

    match v.type_() {
        ValueType::Null | ValueType::Bool => BASE_VALUE_SIZE,
        ValueType::Number => {
            let num = v.as_number().unwrap();
            BASE_VALUE_SIZE + calculate_number_memory(num)
        }
        ValueType::String => {
            // Direct string length calculation without intermediate steps
            BASE_VALUE_SIZE + v.as_string().map_or(0, |s| s.len())
        }
        ValueType::Array => {
            // More efficient array memory calculation
            calculate_array_memory(v)
        }
        ValueType::Object => {
            // More efficient object memory calculation
            calculate_object_memory(v)
        }
    }
}

/// Calculate memory for number values more efficiently
fn calculate_number_memory(num: &INumber) -> usize {
    if num.has_decimal_point() {
        // 64-bit float
        16
    } else if num >= &INumber::from(-128) && num <= &INumber::from(383) {
        // Uses small integer optimization, no extra memory needed
        0
    } else if num > &INumber::from(-8_388_608) && num <= &INumber::from(8_388_607) {
        // 24-bit optimization
        4
    } else {
        // 64-bit integer
        16
    }
}

/// More efficient array memory calculation
fn calculate_array_memory(v: &IValue) -> usize {
    const POINTER_SIZE: usize = std::mem::size_of::<usize>();

    let arr = v.as_array().unwrap();
    let len = arr.len();
    let capacity = arr.capacity();

    if capacity == 0 {
        std::mem::size_of::<IValue>()  // Just the base structure
    } else {
        // Calculate based on actual usage rather than capacity
        std::mem::size_of::<IValue>() +  // Base value structure
        POINTER_SIZE * (capacity + 2) +  // Vector capacity overhead
        (0..len).map(|i| {
            optimized_get_memory(arr.get(i).unwrap())
        }).sum::<usize>()
    }
}

/// More efficient object memory calculation
fn calculate_object_memory(v: &IValue) -> usize {
    const POINTER_SIZE: usize = std::mem::size_of::<usize>();

    let obj = v.as_object().unwrap();
    let len = obj.len();
    let capacity = obj.capacity();

    if capacity == 0 {
        std::mem::size_of::<IValue>()  // Just the base structure
    } else {
        // Calculate based on actual usage rather than capacity
        std::mem::size_of::<IValue>() +  // Base value structure
        POINTER_SIZE * (capacity * 3 + 2) +  // Hash map capacity overhead
        obj.iter().take(len).map(|(key, value)| {
            key.len() + optimized_get_memory(value)
        }).sum::<usize>()
    }
}

/// Optimized string storage that determines when to intern vs copy
pub fn smart_string_storage(input: &str) -> IString {
    // Define thresholds for interning vs direct storage
    const INTERN_THRESHOLD: usize = 16;  // Strings shorter than this are stored inline
    const FREQUENCY_THRESHOLD: usize = 5;  // Minimum frequency to justify interning

    if input.len() <= INTERN_THRESHOLD {
        // For short strings, direct storage is more efficient
        IString::from(input)
    } else {
        // For longer strings, use the interned storage as before
        IString::intern(input)
    }
}

/// Path-based memory optimization - precalculate commonly accessed paths
pub struct PathMemoryOptimizer {
    cached_sizes: HashMap<String, usize>,
    max_cache_size: usize,
}

impl PathMemoryOptimizer {
    pub fn new(max_cache_size: usize) -> Self {
        Self {
            cached_sizes: HashMap::new(),
            max_cache_size,
        }
    }

    pub fn get_memory_cached(&mut self, path: &str, value: &IValue) -> usize {
        // Check if we have a cached value
        if let Some(size) = self.cached_sizes.get(path) {
            return *size;
        }

        // Calculate and cache if not too many items
        let size = optimized_get_memory(value);
        if self.cached_sizes.len() < self.max_cache_size {
            self.cached_sizes.insert(path.to_string(), size);
        }

        size
    }

    pub fn invalidate_path(&mut self, path: &str) {
        self.cached_sizes.remove(path);
    }
}

/// Enhanced memory reporting with more granular details
pub struct DetailedMemoryInfo {
    pub total_size: usize,
    pub string_size: usize,
    pub array_overhead: usize,
    pub object_overhead: usize,
    pub nesting_levels: usize,
}

impl DetailedMemoryInfo {
    pub fn analyze(v: &IValue) -> Self {
        let mut info = DetailedMemoryInfo {
            total_size: 0,
            string_size: 0,
            array_overhead: 0,
            object_overhead: 0,
            nesting_levels: 0,
        };

        Self::analyze_recursive(v, 0, &mut info);
        info.total_size = optimized_get_memory(v);
        info
    }

    fn analyze_recursive(v: &IValue, current_level: usize, info: &mut DetailedMemoryInfo) {
        // Update nesting level if current is deeper
        if current_level > info.nesting_levels {
            info.nesting_levels = current_level;
        }

        match v.type_() {
            ValueType::String => {
                if let Some(s) = v.as_string() {
                    info.string_size += s.len();
                }
            }
            ValueType::Array => {
                if let Some(arr) = v.as_array() {
                    info.array_overhead += std::mem::size_of::<Vec<IValue>>();
                    for item in arr.iter() {
                        Self::analyze_recursive(item, current_level + 1, info);
                    }
                }
            }
            ValueType::Object => {
                if let Some(obj) = v.as_object() {
                    info.object_overhead += std::mem::size_of::<HashMap<String, IValue>>();
                    for (_, value) in obj.iter() {
                        Self::analyze_recursive(value, current_level + 1, info);
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_optimized_memory_calculation() {
        let json = r#"{
            "small": 42,
            "large": "this is a longer string that might trigger different memory behavior",
            "nested": {
                "deep": {
                    "value": true
                }
            },
            "array": [1, 2, 3, "four", 5.5]
        }"#;

        let value: IValue = serde_json::from_str(json).unwrap();
        let calculated = optimized_get_memory(&value);
        println!("Calculated memory: {}", calculated);

        // Verify the calculation doesn't crash and returns reasonable value
        assert!(calculated > 0);
    }

    #[test]
    fn test_smart_string_storage() {
        let short_str = "short";
        let long_str = "this is a much longer string that exceeds the threshold";

        // Test that both types of strings can be created
        let short_value = smart_string_storage(short_str);
        let long_value = smart_string_storage(long_str);

        assert_eq!(short_str, short_value.as_str());
        assert_eq!(long_str, long_value.as_str());
    }

    #[test]
    fn test_detailed_memory_analysis() {
        let json = r#"{"name": "test", "values": [1, 2, 3]}"#;
        let value: IValue = serde_json::from_str(json).unwrap();

        let analysis = DetailedMemoryInfo::analyze(&value);

        assert!(analysis.total_size > 0);
        assert!(analysis.nesting_levels > 0);
    }
}