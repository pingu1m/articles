/// Variables, mutability, shadowing, type annotations, tuples, and arrays.
pub fn run() -> (String, u32, f64, i32) {
    // Immutable by default — uncomment the next line to see the compiler error:
    // x = 10; // error[E0384]: cannot assign twice to immutable variable
    let x = 5;

    // `mut` opts in to mutability
    let mut counter: u32 = 0;
    counter += 1;
    counter += 1;
    println!("counter = {counter}");

    // Shadowing: reuse the name with a *different type*
    let x = x + 1;                       // still i32, value 6
    let x = format!("value is {x}");     // now a String
    println!("{x}");

    // Tuple: fixed-size, mixed-type collection
    let point: (f64, f64, &str) = (3.0, 4.5, "origin");
    let (px, py, label) = point;
    println!("point ({px}, {py}) label={label}");

    // Array: fixed-size, same-type, stack-allocated
    let scores = [10, 20, 30, 40, 50];
    let first_three = &scores[0..3];
    println!("first three scores: {first_three:?}");

    (x, counter, px, scores[2])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run_returns_expected_values() {
        let (shadow, counter, px, third_score) = run();
        assert_eq!(shadow, "value is 6");
        assert_eq!(counter, 2);
        assert!((px - 3.0).abs() < f64::EPSILON);
        assert_eq!(third_score, 30);
    }
}
