/// Returns the nth number in the Fibonacci sequence (0-indexed).
/// 
/// # Arguments
/// * `n` - The position in the sequence (0 for F(0) = 0, 1 for F(1) = 1, etc.)
/// 
/// # Examples
/// ```
/// assert_eq!(math_misc::fib(0), 0);
/// assert_eq!(math_misc::fib(1), 1);
/// assert_eq!(math_misc::fib(5), 5);
/// assert_eq!(math_misc::fib(10), 55);
/// ```
pub fn fib(n: u32) -> u32 {
    match n {
        0 => 0,
        1 => 1,
        _ => (fib((n as usize - 1).try_into().unwrap()) + fib((n as usize - 2).try_into().unwrap())) as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fibonacci_sequence() {
        assert_eq!(fib(0), 0);
        assert_eq!(fib(1), 1);
        assert_eq!(fib(2), 1);
        assert_eq!(fib(3), 2);
        assert_eq!(fib(4), 3);
        assert_eq!(fib(5), 5);
        assert_eq!(fib(6), 8);
        assert_eq!(fib(10), 55);
        assert_eq!(fib(20), 6765);
    }

    #[test]
    fn test_large_input() {
        // Test that we handle larger inputs gracefully
        let result = fib(30);
        assert_eq!(result, 832040);
    }
}
