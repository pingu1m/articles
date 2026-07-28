use std::env;
use std::fmt;

/// The style of greeting to produce.
#[derive(Debug, PartialEq)]
enum Greeting {
    Formal,
    Casual,
    Shout,
}

impl fmt::Display for Greeting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Greeting::Formal => write!(f, "formal"),
            Greeting::Casual => write!(f, "casual"),
            Greeting::Shout => write!(f, "shout"),
        }
    }
}

/// Holds everything needed to build a greeting message.
struct GreetConfig {
    name: String,
    style: Greeting,
}

/// Parses a style string into a `Greeting` variant.
fn parse_style(s: &str) -> Result<Greeting, String> {
    match s.to_lowercase().as_str() {
        "formal" => Ok(Greeting::Formal),
        "casual" => Ok(Greeting::Casual),
        "shout" => Ok(Greeting::Shout),
        other => Err(format!(
            "Unknown greeting style '{}'. Choose: formal, casual, shout",
            other
        )),
    }
}

/// Builds a greeting message from the given config.
/// Returns an error if the name is empty.
fn build_greeting(config: &GreetConfig) -> Result<String, String> {
    if config.name.trim().is_empty() {
        return Err("Name must not be empty".into());
    }

    let message = match config.style {
        Greeting::Formal => format!("Good day, {}. It is a pleasure to meet you.", config.name),
        Greeting::Casual => format!("Hey, {}! What's up?", config.name),
        Greeting::Shout => format!("HEY {}!!!", config.name.to_uppercase()),
    };
    Ok(message)
}

/// Parses CLI args into a `GreetConfig`.
/// Expected usage: cli_greeter <name> [style]
fn parse_args(args: &[String]) -> Result<GreetConfig, String> {
    if args.len() < 2 {
        return Err("Usage: cli_greeter <name> [formal|casual|shout]".into());
    }

    let name = args[1].clone();
    let style = if args.len() >= 3 {
        parse_style(&args[2])?
    } else {
        Greeting::Casual
    };

    Ok(GreetConfig { name, style })
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match parse_args(&args).and_then(|cfg| build_greeting(&cfg)) {
        Ok(msg) => println!("{}", msg),
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formal_greeting() {
        let cfg = GreetConfig {
            name: "Alice".into(),
            style: Greeting::Formal,
        };
        let result = build_greeting(&cfg).unwrap();
        assert_eq!(result, "Good day, Alice. It is a pleasure to meet you.");
    }

    #[test]
    fn casual_greeting() {
        let cfg = GreetConfig {
            name: "Bob".into(),
            style: Greeting::Casual,
        };
        let result = build_greeting(&cfg).unwrap();
        assert_eq!(result, "Hey, Bob! What's up?");
    }

    #[test]
    fn shout_greeting() {
        let cfg = GreetConfig {
            name: "Charlie".into(),
            style: Greeting::Shout,
        };
        let result = build_greeting(&cfg).unwrap();
        assert_eq!(result, "HEY CHARLIE!!!");
    }

    #[test]
    fn empty_name_returns_error() {
        let cfg = GreetConfig {
            name: "   ".into(),
            style: Greeting::Casual,
        };
        let err = build_greeting(&cfg).unwrap_err();
        assert_eq!(err, "Name must not be empty");
    }

    #[test]
    fn parse_style_valid() {
        assert_eq!(parse_style("Formal").unwrap(), Greeting::Formal);
        assert_eq!(parse_style("CASUAL").unwrap(), Greeting::Casual);
        assert_eq!(parse_style("shout").unwrap(), Greeting::Shout);
    }

    #[test]
    fn parse_style_invalid() {
        let err = parse_style("whisper").unwrap_err();
        assert!(err.contains("Unknown greeting style"));
    }

    #[test]
    fn parse_args_no_name() {
        let args = vec!["cli_greeter".into()];
        assert!(parse_args(&args).is_err());
    }

    #[test]
    fn parse_args_name_only_defaults_casual() {
        let args = vec!["cli_greeter".into(), "Dana".into()];
        let cfg = parse_args(&args).unwrap();
        assert_eq!(cfg.name, "Dana");
        assert_eq!(cfg.style, Greeting::Casual);
    }

    #[test]
    fn parse_args_name_and_style() {
        let args = vec!["cli_greeter".into(), "Eve".into(), "formal".into()];
        let cfg = parse_args(&args).unwrap();
        assert_eq!(cfg.name, "Eve");
        assert_eq!(cfg.style, Greeting::Formal);
    }

    #[test]
    fn parse_args_invalid_style() {
        let args = vec!["cli_greeter".into(), "Fay".into(), "whisper".into()];
        assert!(parse_args(&args).is_err());
    }
}
