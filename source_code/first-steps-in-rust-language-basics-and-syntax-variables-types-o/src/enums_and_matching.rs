/// Each variant can carry different data — far more powerful than C-style enums.
pub enum Command {
    Quit,
    Echo(String),
    Move { x: i32, y: i32 },
}

/// `match` forces you to handle every variant — the compiler rejects incomplete matches.
pub fn process_command(cmd: Command) -> String {
    match cmd {
        Command::Quit => String::from("Quitting"),
        Command::Echo(msg) => format!("Echo: {msg}"),
        Command::Move { x, y } => format!("Moving to ({x}, {y})"),
    }
}

pub fn run() {
    let commands = vec![
        Command::Echo(String::from("hello")),
        Command::Move { x: 10, y: -3 },
        Command::Quit,
    ];

    for cmd in commands {
        println!("{}", process_command(cmd));
    }

    // `if let` is shorthand when you only care about one variant
    let maybe_msg = Command::Echo(String::from("ping"));
    if let Command::Echo(ref text) = maybe_msg {
        println!("got echo: {text}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quit() {
        assert_eq!(process_command(Command::Quit), "Quitting");
    }

    #[test]
    fn test_echo() {
        let result = process_command(Command::Echo(String::from("hello")));
        assert_eq!(result, "Echo: hello");
    }

    #[test]
    fn test_move() {
        let result = process_command(Command::Move { x: 5, y: -2 });
        assert_eq!(result, "Moving to (5, -2)");
    }

    #[test]
    fn test_run_does_not_panic() {
        run();
    }
}
