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
