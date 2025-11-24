use eulermath::{fibonacci, is_prime, sum_primes_to_n};

#[test]
fn test_fibonacci() {
    assert_eq!(fibonacci(0), 0);
    assert_eq!(fibonacci(1), 1);
    assert_eq!(fibonacci(10), 55);
}

#[test]
fn test_is_prime() {
    assert!(is_prime(2));
    assert!(is_prime(3));
    assert!(is_prime(5));
    assert!(is_prime(11));
    assert!(is_prime(29));
    assert!(is_prime(1823));
    assert!(is_prime(7919));
    assert!(!is_prime(49));
    assert!(!is_prime(100));
    assert!(!is_prime(6608));
}

#[test]
fn test_sum_primes() {
    assert_eq!(sum_primes_to_n(5), 5);
    assert_eq!(sum_primes_to_n(10), 17);
    assert_eq!(sum_primes_to_n(50), 328);
    assert_eq!(sum_primes_to_n(100), 1060);
}
