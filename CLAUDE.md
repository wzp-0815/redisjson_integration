# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

# RedisJSON Module for Redis 7

## Project Overview

RedisJSON is a Redis module that implements ECMA-404 The JSON Data Interchange Standard as a native data type. It allows storing, updating, and fetching JSON values from Redis keys (documents).

## Architecture & Code Structure

The RedisJSON module is implemented in Rust and integrates with Redis as a module. Key components:

- `redis_json/src/lib.rs` - Main module entry point with Redis command definitions
- `redis_json/src/commands.rs` - Implementation of RedisJSON commands (JSON.GET, JSON.SET, etc.)
- `redis_json/src/redisjson.rs` - Core RedisJSON data structure and type methods
- `json_path/` - JSONPath query engine for navigating JSON structures
- `redis_json/src/key_value.rs` - Interface between Redis operations and JSON values
- `redis_json/src/manager.rs` - Abstraction layer for different JSON storage implementations
- `redis_json/src/memory_optimizer.rs` - Optimized memory management functions
- `redis_json/src/optimized_integration.rs` - Integration extensions for enhanced performance

## Key Features

- Full support of the JSON standard
- JSONPath syntax for selecting elements inside documents
- Documents stored as binary data in a tree structure for fast access
- Typed atomic operations for all JSON values types
- Support for RESP3 protocol
- Optimized memory usage and reduced fragmentation
- Path-based caching for frequently accessed data
- Enhanced performance for large JSON documents

## Command Structure

The module exposes numerous JSON-specific commands:
- JSON.GET - retrieve JSON values
- JSON.SET - set JSON values
- JSON.MGET - get multiple JSON values
- JSON.DEL - delete JSON values
- JSON.TYPE - get JSON value types
- JSON.NUMINCRBY/NUMMULTBY/NUMPOWBY - numeric operations
- JSON.TOGGLE - boolean toggle operations
- JSON.STRAPPEND/STRLEN - string operations
- JSON.ARRAPPEND/ARRINDEX/ARRINSERT/ARRLEN/ARRPOP/ARRTRIM - array operations
- JSON.OBJKEYS/OBJLEN - object operations
- JSON.CLEAR - clear operations
- JSON.DEBUG - debug/memory operations
- JSON.RESP - RESP serialization
- JSON.MERGE - merge JSON objects

## Development Setup

### Prerequisites
- Rust toolchain (rustc, cargo)
- Redis 7.x

### Build Commands
```bash
# Install prerequisites
make setup

# Build the module (debug version)
make build

# Build the module (release version)
make build DEBUG=1

# Clean builds
make clean
make clean ALL=1  # remove binary directories
```

### Testing Commands
```bash
# Run all tests (cargo tests + python tests)
make test

# Run cargo tests only
make cargo_test

# Run python/flow tests only
make pytest

# Run specific test
make pytest TEST=filename:testname

# Run tests with various configurations
make pytest QUICK=1    # general tests only
make pytest GEN=1      # standalone Redis topology
make pytest AOF=1      # AOF persistency tests
make pytest CLUSTER=1  # Redis Cluster topology
```

### Running Commands
```bash
# Run redis-server with RedisJSON module loaded
make run

# Run benchmarks
make bench
```

### Advanced Build Options
```bash
# Build with nightly toolchain
make build NIGHTLY=1

# Build debug variant
make build DEBUG=1

# Build with LLVM sanitizer
make build SAN=address    # address sanitizer
make build SAN=memory     # memory sanitizer
make build SAN=leak       # leak sanitizer
make build SAN=thread     # thread sanitizer

# Build for Valgrind testing
make build VALGRIND=1
```

## Code Style & Conventions

- Follows Rust coding conventions
- Uses Redis module API via the `redis-module` crate
- Implements RedisType with proper RDB save/load methods
- Uses JSONPath query engine for path-based operations
- Leverages ijson for efficient JSON operations
- All code must be compatible with Redis 7 module interface
- Memory optimizations using custom memory calculation algorithms

## Important Files & Directories

- `Cargo.toml` - Workspace definition and dependencies
- `redis_json/Cargo.toml` - Main module crate configuration
- `json_path/Cargo.toml` - JSONPath query engine crate
- `commands.json` - Command definitions (if exists)
- `tests/` - Integration and unit tests
- `sbin/` - Helper scripts for building and packaging

## Development Guidelines

- When modifying commands, ensure both legacy path (.) and JSONPath ($) support
- Respect RESP3 protocol capabilities where applicable
- Maintain backward compatibility with existing RedisJSON 1.x clients
- Properly handle error conditions and return appropriate Redis error codes
- Follow the existing pattern for opening keys (read vs write) to prevent locking issues
- Ensure all RDB persistence functions are properly implemented and tested
- Use the existing Manager trait for abstracting different JSON storage implementations
- Apply memory optimizations when working with large JSON documents
- Implement path-based caching for frequently accessed data
- Follow efficient string storage patterns (conditional interning)

## Testing Considerations

- Both unit tests (cargo test) and integration tests (pytest) should pass
- Tests must validate both RESP2 and RESP3 behavior where applicable
- Pay attention to edge cases with JSONPath selectors
- Test with various JSON structures (objects, arrays, primitives)
- Verify proper memory management and prevent memory leaks
- Validate optimized memory calculation functions
- Confirm performance improvements with large JSON documents