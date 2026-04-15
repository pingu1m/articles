// variables_and_types: immutable/mutable bindings, shadowing, tuple destructuring, array slicing
pub fn variables_and_types() {
    let x = 5;
    // x = 6; // error: cannot assign twice to immutable variable
    let x = x + 1; // shadowing: creates a new binding with a different type allowed
    let x = format!("shadowed to string: {}", x); // shadow with new type
    println!("{x}");

    let mut counter = 0u32;
    counter += 1;
    println!("counter = {counter}");

    let point: (f64, f64, &str) = (1.0, 2.5, "origin");
    let (px, py, label) = point;
    println!("point ({px}, {py}) label={label}");

    let arr = [10i32, 20, 30, 40, 50];
    let slice = &arr[1..4];
    println!("slice = {:?}", slice);
}

// control_flow: fizzbuzz with if/else expression, find_first_multiple with loop-break
pub fn fizzbuzz(n: u32) -> String {
    if n % 15 == 0 {
        String::from("FizzBuzz")
    } else if n % 3 == 0 {
        String::from("Fizz")
    } else if n % 5 == 0 {
        String::from("Buzz")
    } else {
        n.to_string()
    }
}

pub fn find_first_multiple(divisor: u32, limit: u32) -> Option<u32> {
    let mut n = 1u32;
    loop {
        if n > limit {
            break None;
        }
        if n % divisor == 0 {
            break Some(n);
        }
        n += 1;
    }
}

pub fn print_range_with_index(start: u32, end: u32) {
    for (i, val) in (start..end).enumerate() {
        println!("[{i}] {val}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shadowing_and_mutation() {
        // variables_and_types runs without panic
        variables_and_types();
    }

    #[test]
    fn test_fizzbuzz() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(5), "Buzz");
        assert_eq!(fizzbuzz(15), "FizzBuzz");
        assert_eq!(fizzbuzz(9), "Fizz");
        assert_eq!(fizzbuzz(10), "Buzz");
    }

    #[test]
    fn test_find_first_multiple() {
        assert_eq!(find_first_multiple(7, 100), Some(7));
        assert_eq!(find_first_multiple(13, 100), Some(13));
        assert_eq!(find_first_multiple(101, 100), None);
    }
}
