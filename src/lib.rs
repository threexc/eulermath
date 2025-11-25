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
/// * `Err(String)` - Error message if reading or parsing fails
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

pub fn fibonacci_linear(n: i64) -> i64 {
    if n <= 1 {
        return n;
    }

    let mut prev = 0i64;
    let mut curr = 1i64;

    for _ in 2..=n {
        let next = prev + curr;
        prev = curr;
        curr = next;
    }

    curr
}
pub fn fibonacci_factorial(n: i64) -> i64 {
    if n <= 1 {
        return n;
    }
    fibonacci_factorial(n - 1) + fibonacci_factorial(n - 2)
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

fn find_largest_integer(numbers: &[i64]) -> Option<&i64> {
    numbers.iter().max()
}

pub fn largest_prime_factor(n: i64) -> i64 {
    let mut target = n;
    let mut factors = vec![];
    let mut current_factor = 2;
    while target > 1 {
        if target % current_factor == 0 {
            factors.push(current_factor);
            target = target / current_factor;
        } else {
            current_factor += 1;
        }
    }
    
    if let Some(largest) = find_largest_integer(&factors) {
        *largest
    } else {
        n
    }
}
