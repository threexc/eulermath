use std::io::{self, BufRead};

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
pub fn read_integer<R: BufRead>(mut reader: R) -> Result<i64, String> {
    let mut input = String::new();
    
    reader
        .read_line(&mut input)
        .map_err(|e| format!("Failed to read input: {}", e))?;
    
    input
        .trim()
        .parse::<i64>()
        .map_err(|e| format!("Failed to parse integer: {}", e))
}

/// Convenience function for reading from stdin.
/// This is what you'd typically call in your main program.
pub fn read_integer_from_stdin() -> Result<i64, String> {
    let stdin = io::stdin();
    read_integer(stdin.lock())
}

pub fn fibonacci(n: i64) -> i64 {
    if n <= 1 {
        return n;
    }
    fibonacci(n - 1) + fibonacci(n - 2)
}

pub fn is_prime(n: i64) -> bool {
    if n <= 1 {
        return false;
    }

    let mut i = 2;
    while i*i <= n {
        if n % i == 0 {
            return false;
        }
        i += 1;
    }
    println!("{} is prime", n);
    true
}

pub fn sum_primes_to_n(n: i64) -> i64 {
    let mut sum: i64 = 0;
    for i in 2..n {
        match is_prime(i) {
            true => sum += i,
            false => continue,
        }
    }
    sum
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
