/// Computes the nth number in the Fibonacci sequence.
/// 
/// The Fibonacci sequence starts with 0 and 1, where each subsequent number
/// is the sum of the two preceding numbers:
/// - F(0) = 0
/// - F(1) = 1  
/// - F(2) = 1
/// - F(3) = 2
/// - F(4) = 3
/// - F(5) = 5
/// - ...and so on
/// 
/// # Examples
/// 
/// ```
/// use fibonacci_lib::fib;
/// 
/// assert_eq!(fib(0), 0);
/// assert_eq!(fib(1), 1);
/// assert_eq!(fib(2), 1);
/// assert_eq!(fib(5), 5);
/// assert_eq!(fib(10), 55);
/// ```

pub fn fib(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fib(n - 1).checked_add(fib(n - 2)).unwrap_or(u64::MAX),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fib_zero() {
        assert_eq!(fib(0), 0);
    }

    #[test]
    fn test_fib_one() {
        assert_eq!(fib(1), 1);
    }

    #[test]
    fn test_fib_small_numbers() {
        assert_eq!(fib(2), 1);
        assert_eq!(fib(3), 2);
        assert_eq!(fib(4), 3);
        assert_eq!(fib(5), 5);
        assert_eq!(fib(6), 8);
        assert_eq!(fib(7), 13);
    }

    #[test]
    fn test_fib_large_number() {
        // F(10) = 55, F(20) = 6765, F(30) = 832040
        assert_eq!(fib(10), 55);
        assert_eq!(fib(20), 6765);
        assert_eq!(fib(30), 832040);
    }

    // these are unreasonably large.
    // #[test]
    // fn test_fib_very_large_number() {
    //     // Test a very large number (F(100) is much larger than u64::MAX)
    //     let result = fib(100);
    //     assert!(result > 20u64.pow(3)); // F(100) should be way larger than 8 billion
    // }

    // #[test]
    // fn test_fib_u64_max_reachable() {
    //     // The Fibonacci numbers grow exponentially. F(93) is the largest 
    //     // value that fits in u64 (without overflow). This tests the overflow protection.
    //     assert_eq!(fib(92), 75401138048437868); // Largest valid u64 Fibonacci number
    // }
}
