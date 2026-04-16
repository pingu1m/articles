use std::fmt;

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    /// Associated function (constructor) — called with Rectangle::new(...)
    pub fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }

    /// Immutable method — borrows self, returns computed area.
    pub fn area(&self) -> f64 {
        self.width * self.height
    }

    /// Mutable method — scales both dimensions in place.
    pub fn scale(&mut self, factor: f64) {
        self.width *= factor;
        self.height *= factor;
    }
}

impl fmt::Display for Rectangle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Rectangle({}×{}, area={})", self.width, self.height, self.area())
    }
}

pub fn run() {
    let mut rect = Rectangle::new(10.0, 5.0);
    println!("{rect}");
    println!("area = {}", rect.area());

    rect.scale(2.0);
    println!("after scale(2.0): {rect}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_area() {
        let rect = Rectangle::new(10.0, 5.0);
        assert!((rect.area() - 50.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_scale() {
        let mut rect = Rectangle::new(3.0, 4.0);
        rect.scale(2.5);
        assert!((rect.width - 7.5).abs() < f64::EPSILON);
        assert!((rect.height - 10.0).abs() < f64::EPSILON);
        assert!((rect.area() - 75.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_display() {
        let rect = Rectangle::new(6.0, 2.0);
        let s = format!("{rect}");
        assert!(s.contains("6"));
        assert!(s.contains("2"));
        assert!(s.contains("12"));
    }
}
