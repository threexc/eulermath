use std::io::Cursor;

#[test]
fn test_read_valid_positive_integer() {
    let input = Cursor::new(b"42\n");
    assert_eq!(eulermath::read_integer(input), Ok(42));
}

#[test]
fn test_read_valid_negative_integer() {
    let input = Cursor::new(b"-123\n");
    assert_eq!(eulermath::read_integer(input), Ok(-123));
}

#[test]
fn test_read_zero() {
    let input = Cursor::new(b"0\n");
    assert_eq!(eulermath::read_integer(input), Ok(0));
}

#[test]
fn test_read_with_whitespace() {
    let input = Cursor::new(b"  456  \n");
    assert_eq!(eulermath::read_integer(input), Ok(456));
}

#[test]
fn test_read_invalid_input() {
    let input = Cursor::new(b"not a number\n");
    assert!(eulermath::read_integer(input).is_err());
}

#[test]
fn test_read_empty_input() {
    let input = Cursor::new(b"\n");
    assert!(eulermath::read_integer(input).is_err());
}

#[test]
fn test_read_overflow() {
    let input = Cursor::new(b"9999999999999999999\n");
    assert!(eulermath::read_integer(input).is_err());
}
