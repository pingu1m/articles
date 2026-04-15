mod basics;
mod ownership;
mod parser;
mod task;

use task::{Priority, Task, TaskFilter, filter_tasks};
use parser::parse_task;
use ownership::add_task;

fn main() {
    println!("=== Variables & Types ===");
    basics::variables_and_types();

    println!("\n=== FizzBuzz ===");
    for n in 1..=20 {
        print!("{} ", basics::fizzbuzz(n));
    }
    println!();

    println!("\n=== Ownership & Borrowing ===");
    let mut task_log: Vec<String> = Vec::new();
    add_task(&mut task_log, String::from("bootstrap project"));
    add_task(&mut task_log, String::from("write tests"));
    println!("Logged tasks: {:?}", task_log);

    println!("\n=== Structs & Enums ===");
    let mut tasks = vec![
        Task::new("Buy groceries", Priority::Low),
        Task::new("Fix critical bug", Priority::High),
        Task::new("Update README", Priority::Medium),
    ];
    tasks[1].complete();

    for t in &tasks {
        println!("{}", t.summary());
    }

    let high_priority = filter_tasks(&tasks, &TaskFilter::ByPriority(Priority::High));
    println!("\nHigh-priority tasks: {}", high_priority.len());

    println!("\n=== Parsing with Result ===");
    let inputs = ["Write article,medium", "Deploy to prod,high", "bad input", "Task,urgent"];
    for input in &inputs {
        match parse_task(input) {
            Ok(task) => println!("Parsed: {}", task.summary()),
            Err(e) => println!("Error parsing '{input}': {e}"),
        }
    }
}
