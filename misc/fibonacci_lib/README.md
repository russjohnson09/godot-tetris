# fibonacci_lib

A simple Rust library providing Fibonacci number calculations.

## Features

- Pure Rust implementation with no external dependencies
- Simple and efficient `fib` function for computing the nth Fibonacci number
- Includes comprehensive test suite

## Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
fibonacci_lib = "0.1"
```

### Basic Example

```rust
use fibonacci_lib::fib;

let fifth_fib = fib(5); // returns 5
```

### Fibonacci Sequence Reference

- F(0) = 0
- F(1) = 1
- F(2) = 1
- F(3) = 2
- F(4) = 3
- F(5) = 5
- ...and so on

## Examples

```rust
use fibonacci_lib::fib;

assert_eq!(fib(0), 0);      // returns 0
assert_eq!(fib(1), 1);      // returns 1
assert_eq!(fib(2), 1);      // returns 1
assert_eq!(fib(3), 2);      // returns 2
assert_eq!(fib(5), 5);      // returns 5
```

## License

MIT
