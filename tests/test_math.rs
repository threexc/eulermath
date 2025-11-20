use eulermath::fibonacci;

#[test]
fn test_fibonacci_zero() {
    assert_eq!(fibonacci(0), 0);
}

#[test]
fn test_fibonacci_one() {
    assert_eq!(fibonacci(1), 1);
}

#[test]
fn test_fibonacci_ten() {
    assert_eq!(fibonacci(10), 55);
}
