use eulermath::{fibonacci, is_prime, largest_prime_factor, sum_primes_to_n, reversed_number};

#[test]
fn test_fibonacci_basic() {
    assert_eq!(fibonacci(0), Some(0));
    assert_eq!(fibonacci(1), Some(1));
    assert_eq!(fibonacci(2), Some(1));
    assert_eq!(fibonacci(10), Some(55));
    assert_eq!(fibonacci(20), Some(6765));
}

#[test]
fn test_fibonacci_negative() {
    assert_eq!(fibonacci(-1), None);
    assert_eq!(fibonacci(-10), None);
}

#[test]
fn test_fibonacci_overflow() {
    // The 93rd Fibonacci number is the largest that fits in i64
    assert!(fibonacci(92).is_some());
    // The 94th should overflow
    assert_eq!(fibonacci(93), None);
}

#[test]
fn test_is_prime_small_primes() {
    let primes = vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29];
    for prime in primes {
        assert!(is_prime(prime), "{} should be prime", prime);
    }
}

#[test]
fn test_is_prime_larger_primes() {
    let primes = vec![97, 1823, 7919, 104729];
    for prime in primes {
        assert!(is_prime(prime), "{} should be prime", prime);
    }
}

#[test]
fn test_is_prime_composites() {
    let composites = vec![4, 6, 8, 9, 10, 15, 49, 100, 6608];
    for composite in composites {
        assert!(!is_prime(composite), "{} should not be prime", composite);
    }
}

#[test]
fn test_is_prime_edge_cases() {
    assert!(!is_prime(0));
    assert!(!is_prime(1));
    assert!(!is_prime(-5));
}

#[test]
fn test_sum_primes_basic() {
    assert_eq!(sum_primes_to_n(2), Some(0));    // No primes < 2
    assert_eq!(sum_primes_to_n(3), Some(2));    // 2
    assert_eq!(sum_primes_to_n(5), Some(5));    // 2 + 3
    assert_eq!(sum_primes_to_n(10), Some(17));  // 2 + 3 + 5 + 7
}

#[test]
fn test_sum_primes_larger() {
    assert_eq!(sum_primes_to_n(50), Some(328));
    assert_eq!(sum_primes_to_n(100), Some(1060));
    assert_eq!(sum_primes_to_n(1000), Some(76127));
}

#[test]
fn test_sum_primes_edge_cases() {
    assert_eq!(sum_primes_to_n(0), Some(0));
    assert_eq!(sum_primes_to_n(1), Some(0));
}

#[test]
fn test_largest_prime_factor_basic() {
    assert_eq!(largest_prime_factor(2), Some(2));
    assert_eq!(largest_prime_factor(3), Some(3));
    assert_eq!(largest_prime_factor(4), Some(2));    // 2²
    assert_eq!(largest_prime_factor(15), Some(5));   // 3 × 5
}

#[test]
fn test_largest_prime_factor_larger() {
    assert_eq!(largest_prime_factor(28), Some(7));      // 2² × 7
    assert_eq!(largest_prime_factor(13195), Some(29));  // 5 × 7 × 13 × 29
}

#[test]
fn test_largest_prime_factor_primes() {
    // For prime numbers, the largest prime factor is the number itself
    assert_eq!(largest_prime_factor(17), Some(17));
    assert_eq!(largest_prime_factor(97), Some(97));
}

#[test]
fn test_largest_prime_factor_edge_cases() {
    assert_eq!(largest_prime_factor(0), None);
    assert_eq!(largest_prime_factor(1), None);
    assert_eq!(largest_prime_factor(-5), None);
}

#[test]
fn test_largest_prime_factor_powers() {
    assert_eq!(largest_prime_factor(8), Some(2));    // 2³
    assert_eq!(largest_prime_factor(27), Some(3));   // 3³
    assert_eq!(largest_prime_factor(32), Some(2));   // 2⁵
}

#[test]
fn test_reversed_number_basic_reversal() {
    assert_eq!(reversed_number(123), Some(321));
    assert_eq!(reversed_number(456), Some(654));
}

#[test]
fn test_reversed_number_zero() {
    assert_eq!(reversed_number(0), Some(0));
}

#[test]
fn test_reversed_number_single_digit() {
    assert_eq!(reversed_number(7), Some(7));
}

#[test]
fn test_reversed_number_trailing_zeros() {
    assert_eq!(reversed_number(1200), Some(21));
    assert_eq!(reversed_number(100), Some(1));
}

#[test]
fn test_reversed_number_negative_numbers() {
    assert_eq!(reversed_number(-123), Some(-321));
    assert_eq!(reversed_number(-456), Some(-654));
}

#[test]
fn test_reversed_number_overflow() {
    // i64::MAX = 9223372036854775807
    // We need a number that when reversed exceeds i64::MAX
    // 8085774586302733229 reversed = 9223372036854775808 which is > i64::MAX
    assert_eq!(reversed_number(8085774586302733229), None);

    // Another example: 9085774586302733229 reversed would also overflow
    assert_eq!(reversed_number(9085774586302733229), None);
}

#[test]
fn test_reversed_number_near_overflow() {
    // A number that reverses without overflow
    assert_eq!(reversed_number(123456789012345), Some(543210987654321));
    // i64::MAX reversed is valid
    assert_eq!(reversed_number(9223372036854775807), Some(7085774586302733229));
}

#[test]
fn test_reversed_number_negative_overflow() {
    // i64::MIN is -9223372036854775808
    assert_eq!(reversed_number(i64::MIN), None);
}
