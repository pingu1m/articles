// ownership_demo: move semantics, immutable borrow, mutable borrow

/// Takes a &str borrow — the caller retains ownership of their String.
pub fn print_greeting(name: &str) {
    println!("Hello, {name}!");
}

/// Takes ownership of the String — the caller can no longer use it.
pub fn consume_string(s: String) -> usize {
    println!("Consumed: {s}");
    s.len()
}

/// Appends an item via mutable borrow — the vec is modified in place.
pub fn add_task(tasks: &mut Vec<String>, task: String) {
    tasks.push(task);
}

/// Returns the number of items without taking ownership.
pub fn count_tasks(tasks: &Vec<String>) -> usize {
    tasks.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_borrow_does_not_move() {
        let name = String::from("Alice");
        print_greeting(&name);
        // name is still valid here because we only borrowed
        assert_eq!(name, "Alice");
    }

    #[test]
    fn test_mutable_borrow_modifies_vec() {
        let mut tasks: Vec<String> = Vec::new();
        add_task(&mut tasks, String::from("Write tests"));
        add_task(&mut tasks, String::from("Cargo check"));
        assert_eq!(count_tasks(&tasks), 2);
        assert_eq!(tasks[0], "Write tests");
    }

    #[test]
    fn test_consume_string() {
        let s = String::from("owned");
        let len = consume_string(s);
        // s has been moved; we can still use len
        assert_eq!(len, 5);
    }
}
