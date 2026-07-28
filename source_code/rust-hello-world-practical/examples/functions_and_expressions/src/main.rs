/// Classifies a number as "positive", "negative", or "zero"
/// using an if-else expression as the return value.
fn classify(n: i32) -> &'static str {
    if n > 0 {
        "positive"
    } else if n < 0 {
        "negative"
    } else {
        "zero"
    }
}

/// Computes the area of a rectangle using a block expression.
/// The block lets us group related setup logic and yield a final value.
fn rectangle_area(width: f64, height: f64) -> f64 {
    let area = {
        let w = width.abs();
        let h = height.abs();
        w * h // last expression in the block becomes its value
    };
    area
}

fn main() {
    let numbers = [42, -7, 0];

    for &n in &numbers {
        println!("{n} is {}", classify(n));
    }

    let (w, h) = (5.0, 3.5);
    println!("Rectangle {w}×{h} has area {}", rectangle_area(w, h));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_positive() {
        assert_eq!(classify(1), "positive");
        assert_eq!(classify(100), "positive");
        assert_eq!(classify(i32::MAX), "positive");
    }

    #[test]
    fn classify_negative() {
        assert_eq!(classify(-1), "negative");
        assert_eq!(classify(-999), "negative");
        assert_eq!(classify(i32::MIN), "negative");
    }

    #[test]
    fn classify_zero() {
        assert_eq!(classify(0), "zero");
    }

    #[test]
    fn area_basic() {
        let area = rectangle_area(5.0, 3.5);
        assert!((area - 17.5).abs() < f64::EPSILON);
    }

    #[test]
    fn area_zero_dimension() {
        assert!((rectangle_area(0.0, 10.0)).abs() < f64::EPSILON);
        assert!((rectangle_area(7.0, 0.0)).abs() < f64::EPSILON);
    }

    #[test]
    fn area_negative_dimensions_uses_absolute_values() {
        let area = rectangle_area(-4.0, -3.0);
        assert!((area - 12.0).abs() < f64::EPSILON);
    }
}
