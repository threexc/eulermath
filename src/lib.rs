use std::io::{self, BufRead};
use std::fmt;

/// Custom error type for library operations
#[derive(Debug, Clone, PartialEq)]
pub enum EulerMathError {
    IoError(String),
    ParseError(String),
    InvalidInput(String),
}

impl fmt::Display for EulerMathError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EulerMathError::IoError(msg) => write!(f, "IO error: {}", msg),
            EulerMathError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            EulerMathError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
        }
    }
}

impl std::error::Error for EulerMathError {}

/// Reads an integer from the provided reader.
/// 
/// # Arguments
/// * `reader` - Any type implementing BufRead (stdin, file, string, etc.)
/// 
/// # Returns
/// * `Ok(i64)` - Successfully parsed integer
/// * `Err(EulerMathError)` - Error if reading or parsing fails
/// 
/// # Examples
/// ```
/// use std::io::Cursor;
/// use eulermath::read_integer;
/// let input = Cursor::new(b"42\n");
/// let result = read_integer(input);
/// assert_eq!(result, Ok(42));
/// ```
pub fn read_integer<R: BufRead>(mut reader: R) -> Result<i64, EulerMathError> {
    let mut input = String::new();
    reader
        .read_line(&mut input)
        .map_err(|e| EulerMathError::IoError(e.to_string()))?;

    input
        .trim()
        .parse::<i64>()
        .map_err(|e| EulerMathError::ParseError(e.to_string()))
}

pub fn read_integer_from_stdin() -> Result<i64, EulerMathError> {
    let stdin = io::stdin();
    read_integer(stdin.lock())
}

/// Computes the nth Fibonacci number using an iterative approach.
///
/// # Time Complexity
/// O(n)
///
/// # Space Complexity
/// O(1)
///
/// # Arguments
/// * `n` - The position in the Fibonacci sequence (0-indexed)
///
/// # Returns
/// * `Some(i64)` - The nth Fibonacci number if it fits in i64
/// * `None` - If n is negative or the result would overflow
///
/// # Examples
/// ```
/// use eulermath::fibonacci;
///
/// assert_eq!(fibonacci(0), Some(0));
/// assert_eq!(fibonacci(1), Some(1));
/// assert_eq!(fibonacci(10), Some(55));
/// assert_eq!(fibonacci(-1), None);
/// ```
pub fn fibonacci(n: i64) -> Option<i64> {
    if n < 0 {
        return None;
    }

    if n <= 1 {
        return Some(n);
    }

    let mut prev = 0i64;
    let mut curr = 1i64;

    for _ in 2..=n {
        let next = prev.checked_add(curr)?;
        prev = curr;
        curr = next;
    }

    Some(curr)
}

/// Computes the reversed value of the number n.
/// # Returns
/// * `Some(i64)` - If the reverse of n fits in i64
/// * `None` - If the result would overflow
///
/// # Examples
/// ```
/// use eulermath::reversed_number;
///
/// assert_eq!(reversed_number(0), Some(0));
/// assert_eq!(reversed_number(123), Some(321));
/// assert_eq!(reversed_number(-456), Some(-654));
/// assert_eq!(reversed_number(1000), Some(1));
/// assert_eq!(reversed_number(1001), Some(1001));
/// ```
pub fn reversed_number(n: i64) -> Option<i64> {
    let mut num = n;
    let is_negative = num < 0;

    if num == i64::MIN {
        return None;
    }

    if is_negative {
        num = -num;
    }

    let mut reversed_num = 0i64;
    while num != 0 {
        reversed_num = reversed_num.checked_mul(10)?.checked_add(num % 10)?;
        num /= 10;
    }

    if is_negative {
        reversed_num.checked_neg()
    } else {
        Some(reversed_num)
    }
}

pub fn is_prime(n: i64) -> bool {
    if n <= 1 {
        return false;
    }
    if n <= 3 {
        return true;
    }
    if n % 2 == 0 || n % 3 == 0 {
        return false;
    }

    // Check for divisors of the form 6k ± 1 up to sqrt(n)
    let mut i = 5;
    while i * i <= n {
        if n % i == 0 || n % (i + 2) == 0 {
            return false;
        }
        i += 6;
    }

    true
}

pub fn sum_primes_to_n(n: i64) -> Option<i64> {
    if n <= 2 {
        return Some(0);
    }

    let mut sum: i64 = 0;
    for i in 2..n {
        if is_prime(i) {
            sum = sum.checked_add(i)?;
        }
    }

    Some(sum)
}

pub fn largest_prime_factor(n: i64) -> Option<i64> {
    if n <= 1 {
        return None;
    }

    let mut target = n;
    let mut largest_factor = None;

    // Handle factor of 2
    if target % 2 == 0 {
        largest_factor = Some(2);
        while target % 2 == 0 {
            target /= 2;
        }
    }

    // Check odd factors from 3 onwards
    let mut current_factor = 3;
    while current_factor * current_factor <= target {
        if target % current_factor == 0 {
            largest_factor = Some(current_factor);
            while target % current_factor == 0 {
                target /= current_factor;
            }
        }
        current_factor += 2;
    }

    // If target > 1, then it's a prime factor
    if target > 1 {
        largest_factor = Some(target);
    }

    largest_factor
}
