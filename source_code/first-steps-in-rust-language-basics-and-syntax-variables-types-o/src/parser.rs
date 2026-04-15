// parse_task: custom error enum, Result<T,E>, ? operator, Display impl, FromStr

use std::fmt;
use std::str::FromStr;

use crate::task::{Priority, Task};

#[derive(Debug, PartialEq)]
pub enum ParseError {
    MissingField(String),
    InvalidPriority(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::MissingField(field) => write!(f, "missing field: {field}"),
            ParseError::InvalidPriority(val) => write!(f, "invalid priority: '{val}' (use low/medium/high)"),
        }
    }
}

/// Parses a comma-delimited string in the format `title,priority`.
/// Example: `"Buy milk,low"` → `Task { title: "Buy milk", priority: Low, done: false }`
pub fn parse_task(input: &str) -> Result<Task, ParseError> {
    let mut parts = input.splitn(2, ',');

    let title = parts
        .next()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| ParseError::MissingField("title".to_string()))?
        .trim();

    let priority_str = parts
        .next()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| ParseError::MissingField("priority".to_string()))?
        .trim();

    let priority = Priority::from_str(priority_str)
        .map_err(|_| ParseError::InvalidPriority(priority_str.to_string()))?;

    Ok(Task::new(title, priority))
}

impl FromStr for Priority {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "low" => Ok(Priority::Low),
            "medium" => Ok(Priority::Medium),
            "high" => Ok(Priority::High),
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::task::Priority;

    #[test]
    fn test_parse_valid_task() {
        let task = parse_task("Buy milk,low").unwrap();
        assert_eq!(task.title, "Buy milk");
        assert_eq!(task.priority, Priority::Low);
        assert!(!task.done);
    }

    #[test]
    fn test_parse_valid_high_priority() {
        let task = parse_task("Fix crash,high").unwrap();
        assert_eq!(task.priority, Priority::High);
    }

    #[test]
    fn test_parse_missing_priority() {
        let err = parse_task("No priority").unwrap_err();
        assert_eq!(err, ParseError::MissingField("priority".to_string()));
    }

    #[test]
    fn test_parse_missing_title() {
        let err = parse_task(",low").unwrap_err();
        assert_eq!(err, ParseError::MissingField("title".to_string()));
    }

    #[test]
    fn test_parse_invalid_priority() {
        let err = parse_task("Task,urgent").unwrap_err();
        assert_eq!(err, ParseError::InvalidPriority("urgent".to_string()));
    }

    #[test]
    fn test_display_errors() {
        assert_eq!(
            ParseError::MissingField("title".to_string()).to_string(),
            "missing field: title"
        );
        assert_eq!(
            ParseError::InvalidPriority("bad".to_string()).to_string(),
            "invalid priority: 'bad' (use low/medium/high)"
        );
    }
}
