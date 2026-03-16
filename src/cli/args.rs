use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "cron-human")]
#[command(author = "Katie")]
#[command(version)]
#[command(about = "Bidirectional cron expression translator")]
#[command(
    long_about = "Translate between human-readable scheduling descriptions and cron expressions.\n\n\
    Examples:\n  \
    cron-human \"every weekday at 9am\"        -> 0 9 * * 1-5\n  \
    cron-human \"0 9 * * 1-5\"                 -> Every weekday at 9:00 AM\n  \
    cron-human next \"0 9 * * 1-5\" --count 5  -> Next 5 run times"
)]
pub struct Args {
    /// Input expression (cron or natural language)
    #[arg(value_name = "EXPRESSION")]
    pub expression: Option<String>,

    #[command(subcommand)]
    pub command: Option<Command>,

    /// Timezone for calculations (default: local)
    #[arg(short = 'z', long, global = true)]
    pub timezone: Option<String>,

    /// Use 24-hour time format in output
    #[arg(long = "24h", global = true)]
    pub use_24h: bool,

    /// Output as JSON
    #[arg(long, global = true)]
    pub json: bool,

    /// Minimal output (just the result)
    #[arg(short, long, global = true)]
    pub quiet: bool,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Parse natural language to cron
    Parse {
        /// Natural language expression
        expression: String,
    },

    /// Convert cron to natural language
    English {
        /// Cron expression
        expression: String,
    },

    /// Show next N run times
    Next {
        /// Cron expression
        expression: String,

        /// Number of runs to show
        #[arg(short, long, default_value = "5")]
        count: usize,

        /// Start date for calculation (ISO 8601)
        #[arg(long)]
        from: Option<String>,

        /// End date for calculation (ISO 8601)
        #[arg(long)]
        until: Option<String>,
    },

    /// Time until next run
    Until {
        /// Cron expression
        expression: String,
    },

    /// Validate a cron expression
    Validate {
        /// Cron expression
        expression: String,

        /// Enable strict validation with warnings
        #[arg(long)]
        strict: bool,
    },

    /// Detailed field breakdown
    Explain {
        /// Cron expression
        expression: String,
    },

    /// Compare two expressions
    Diff {
        /// First cron expression
        expr1: String,

        /// Second cron expression
        expr2: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_auto_detect() {
        let args = Args::parse_from(["cron-human", "* * * * *"]);
        assert_eq!(args.expression, Some("* * * * *".to_string()));
    }

    #[test]
    fn test_parse_subcommand() {
        let args = Args::parse_from(["cron-human", "parse", "every day"]);
        assert!(matches!(args.command, Some(Command::Parse { .. })));
    }

    #[test]
    fn test_next_with_options() {
        let args = Args::parse_from(["cron-human", "next", "* * * * *", "--count", "10"]);
        if let Some(Command::Next { count, .. }) = args.command {
            assert_eq!(count, 10);
        } else {
            panic!("Expected Next command");
        }
    }

    #[test]
    fn test_global_options() {
        let args = Args::parse_from(["cron-human", "--json", "--24h", "* * * * *"]);
        assert!(args.json);
        assert!(args.use_24h);
    }
}
