/*
 * Integration test for RedisJSON memory optimizations
 *
 * This demonstrates how the new memory optimizer can be integrated
 * with the existing RedisJSON infrastructure to provide better
 * memory efficiency and performance.
 */

use crate::manager::{Manager, ReadHolder};
use crate::memory_optimizer::{optimized_get_memory, PathMemoryOptimizer, DetailedMemoryInfo};
use json_path::select_value::SelectValue;
use redis_module::rediserror::RedisError;
use std::collections::HashMap;

/// Extension trait to add optimization capabilities to existing managers
pub trait OptimizedManagerExt<O, V: SelectValue>: Manager<O = O, V = V> {
    /// Get optimized memory usage for a value
    fn get_optimized_memory(&self, v: &V) -> Result<usize, RedisError> {
        // Use our optimized calculation instead of the basic one
        Ok(optimized_get_memory(v))
    }

    /// Get detailed memory analysis
    fn get_detailed_memory_info(&self, v: &V) -> Result<DetailedMemoryInfo, RedisError> {
        Ok(DetailedMemoryInfo::analyze(v))
    }
}

/// Implementation for any manager that implements the Manager trait
impl<M, O, V> OptimizedManagerExt<O, V> for M
where
    M: Manager<O = O, V = V>,
    V: SelectValue,
{
    // Default implementations are provided in the trait
}

/// Enhanced memory manager that wraps an existing manager with optimization features
pub struct OptimizedMemoryManager<M> {
    inner: M,
    path_optimizer: PathMemoryOptimizer,
}

impl<M> OptimizedMemoryManager<M> {
    pub fn new(inner: M) -> Self {
        Self {
            inner,
            path_optimizer: PathMemoryOptimizer::new(100), // Cache up to 100 paths
        }
    }

    pub fn get_path_memory(&mut self, path: &str, value: &M::V) -> usize {
        self.path_optimizer.get_memory_cached(path, value)
    }
}

impl<M: Manager> Manager for OptimizedMemoryManager<M> {
    type V = M::V;
    type O = M::O;
    type WriteHolder = M::WriteHolder;
    type ReadHolder = M::ReadHolder;

    fn open_key_read(
        &self,
        ctx: &redis_module::Context,
        key: &redis_module::RedisString,
    ) -> Result<Self::ReadHolder, RedisError> {
        self.inner.open_key_read(ctx, key)
    }

    fn open_key_read_with_flags(
        &self,
        ctx: &redis_module::Context,
        key: &redis_module::RedisString,
        flags: redis_module::key::KeyFlags,
    ) -> Result<Self::ReadHolder, RedisError> {
        self.inner.open_key_read_with_flags(ctx, key, flags)
    }

    fn open_key_write(
        &self,
        ctx: &redis_module::Context,
        key: redis_module::RedisString,
    ) -> Result<Self::WriteHolder, RedisError> {
        self.inner.open_key_write(ctx, key)
    }

    fn from_str(
        &self,
        val: &str,
        format: crate::Format,
        limit_depth: bool,
    ) -> Result<Self::O, crate::error::Error> {
        self.inner.from_str(val, format, limit_depth)
    }

    fn get_memory(&self, v: &Self::V) -> Result<usize, RedisError> {
        // Use our optimized memory calculation
        Ok(optimized_get_memory(v))
    }

    fn is_json(&self, key: *mut redis_module::raw::RedisModuleKey) -> Result<bool, RedisError> {
        self.inner.is_json(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ivalue_manager::RedisIValueJsonKeyManager;
    use std::marker::PhantomData;

    #[test]
    fn test_optimized_memory_manager() {
        let basic_manager = RedisIValueJsonKeyManager {
            phantom: PhantomData,
        };
        let mut opt_manager = OptimizedMemoryManager::new(basic_manager);

        // Create a sample JSON value
        let sample_json = r#"{
            "name": "test",
            "values": [1, 2, 3, "four", 5.5],
            "nested": {
                "deep": {
                    "value": true
                }
            }
        }"#;

        let value = opt_manager.from_str(sample_json, crate::Format::JSON, true).unwrap();

        // Test that the optimized manager can calculate memory
        let memory_result = opt_manager.get_memory(&value);
        assert!(memory_result.is_ok());
        assert!(memory_result.unwrap() > 0);
    }

    #[test]
    fn test_path_based_caching() {
        let basic_manager = RedisIValueJsonKeyManager {
            phantom: PhantomData,
        };
        let mut opt_manager = OptimizedMemoryManager::new(basic_manager);

        let sample_json = r#"{"user": {"profile": {"name": "Alice"}}}"#;
        let value = opt_manager.from_str(sample_json, crate::Format::JSON, true).unwrap();

        // Test path-based memory calculation
        let memory1 = opt_manager.get_path_memory("$.user.profile", &value);
        let memory2 = opt_manager.get_path_memory("$.user.profile", &value);

        // Both calls should work and return consistent results
        assert!(memory1 > 0);
        assert_eq!(memory1, memory2);  // Should be cached on second call
    }
}