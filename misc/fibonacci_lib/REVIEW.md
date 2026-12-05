# Code Review: fibonacci_lib

A Rust library implementing a Fibonacci sequence calculator with built-in overflow protection using `checked_add`.

---

## ✅ Strengths

1. **Clear Documentation** - Comprehensive doc comments explaining the algorithm, examples, and edge cases.
2. **Overflow Protection** - Uses `checked_add().unwrap_or(u64::MAX)` to safely handle potential overflows without panicking.
3. **Well-Tested** - Includes tests for zero, one, small numbers, and larger values.
4. **Useful Comments** - The commented-out code section explains the u64 limits nicely (F(93) is max fit).

---

## ⚠️ Issues & Suggestions

### 1. Algorithm Efficiency

The recursive implementation has exponential time complexity O(2ⁿ), which becomes impractical for n > 50.

Consider adding an iterative version for large values of `n`.

```rust
// Optional: Add an iterative version for performance
pub fn fib_iterative(n: u32) -> u64 { ... }
```

### 2. Test Coverage Gap

- The test for n=92 (the actual limit) is commented out and never actually run.
- The test for very large numbers is also disabled, which prevents verifying the overflow protection in action.

### 3. User Documentation Could Be Better

- There's no mention in the crate root about how to use the library or what values of `n` are reasonable to expect.

---

## 💡 Suggestions for Improvement

1. **Consider Iterative or Memoized Implementation** for performance on larger inputs
2. **Re-enable the test for n=92** to verify overflow protection is actually triggering
3. **Add a helper function** like `fib(n)` that warns users when they approach u64 limits, or document the limit clearly (n <= 92)
