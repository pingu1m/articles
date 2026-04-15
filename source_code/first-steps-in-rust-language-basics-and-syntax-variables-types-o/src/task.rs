// task_struct: struct definition, impl block, derived traits
// enums_and_matching: Priority enum, TaskFilter enum, exhaustive match, if let

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
    pub priority: Priority,
}

impl Task {
    pub fn new(title: &str, priority: Priority) -> Self {
        Task {
            title: String::from(title),
            done: false,
            priority,
        }
    }

    pub fn summary(&self) -> String {
        let status = if self.done { "done" } else { "pending" };
        format!("[{}] {} ({})", status, self.title, self.priority.label())
    }

    pub fn complete(&mut self) {
        self.done = true;
    }
}

// --- Enums ---

#[derive(Debug, Clone, PartialEq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    pub fn label(&self) -> &str {
        match self {
            Priority::Low => "low",
            Priority::Medium => "medium",
            Priority::High => "high",
        }
    }
}

#[derive(Debug)]
pub enum TaskFilter {
    All,
    ByPriority(Priority),
    ByStatus(bool),
}

pub fn filter_tasks<'a>(tasks: &'a [Task], filter: &TaskFilter) -> Vec<&'a Task> {
    tasks
        .iter()
        .filter(|t| match filter {
            TaskFilter::All => true,
            TaskFilter::ByPriority(p) => &t.priority == p,
            TaskFilter::ByStatus(done) => t.done == *done,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tasks() -> Vec<Task> {
        vec![
            Task::new("Buy groceries", Priority::Low),
            Task::new("Fix bug", Priority::High),
            {
                let mut t = Task::new("Write docs", Priority::Medium);
                t.complete();
                t
            },
            Task::new("Deploy app", Priority::High),
        ]
    }

    #[test]
    fn test_task_complete() {
        let mut task = Task::new("Test task", Priority::Medium);
        assert!(!task.done);
        task.complete();
        assert!(task.done);
        assert!(task.summary().contains("done"));
    }

    #[test]
    fn test_filter_all() {
        let tasks = sample_tasks();
        let result = filter_tasks(&tasks, &TaskFilter::All);
        assert_eq!(result.len(), 4);
    }

    #[test]
    fn test_filter_by_priority() {
        let tasks = sample_tasks();
        let result = filter_tasks(&tasks, &TaskFilter::ByPriority(Priority::High));
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_filter_by_status_done() {
        let tasks = sample_tasks();
        let result = filter_tasks(&tasks, &TaskFilter::ByStatus(true));
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].title, "Write docs");
    }

    #[test]
    fn test_filter_by_status_pending() {
        let tasks = sample_tasks();
        let result = filter_tasks(&tasks, &TaskFilter::ByStatus(false));
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_priority_label() {
        assert_eq!(Priority::Low.label(), "low");
        assert_eq!(Priority::Medium.label(), "medium");
        assert_eq!(Priority::High.label(), "high");
    }

    #[test]
    fn test_if_let_priority() {
        let task = Task::new("Check email", Priority::Low);
        if let Priority::Low = task.priority {
            // correctly matched
        } else {
            panic!("expected Low priority");
        }
    }
}
