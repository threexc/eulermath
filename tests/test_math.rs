use eulermath::{fibonacci_linear, fibonacci_factorial, is_prime, sum_primes_to_n};

#[test]
fn test_fibonacci() {
    let integers = vec![0, 1, 10];
    let sums = vec![0, 1, 55];
    for (i, _item) in integers.iter().enumerate() {
        assert_eq!(fibonacci_linear(integers[i]), sums[i], "fibonacci_linear() for {} is not {}", integers[i], sums[i]);
        assert_eq!(fibonacci_factorial(integers[i]), sums[i], "fibonacci_factorial() for {} is not {}", integers[i], sums[i]);
    }
}

#[test]
fn test_is_prime() {
    let primes = vec![2, 3, 5, 11, 29, 1823, 7919];
    let composites = vec![49, 100, 6608];
    for (i, _item) in primes.iter().enumerate() {
        assert!(is_prime(primes[i]));
    }

    for (i, _item) in composites.iter().enumerate() {
        assert!(!is_prime(composites[i]));
    }
}

#[test]
fn test_sum_primes() {
    assert_eq!(sum_primes_to_n(5), Some(5));
    assert_eq!(sum_primes_to_n(10), Some(17));
    assert_eq!(sum_primes_to_n(50), Some(328));
    assert_eq!(sum_primes_to_n(100), Some(1060));
}
