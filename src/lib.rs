#![allow(dead_code)]

pub mod config;
pub mod cron;
pub mod english;
pub mod error;
pub mod natural;
pub mod output;

// Core types
pub use cron::ast::{CronExpression, CronField};
pub use error::CronHumanError;

// Cron parsing and validation
pub use cron::iterator::{next_runs, runs_until, time_until_next};
pub use cron::parser::{is_cron_expression, parse_cron};
pub use cron::validator::{validate_cron, validate_strict};

// Natural language parsing
pub use natural::converter::to_cron;
pub use natural::parser::{parse_natural, parse_natural_with_config};
pub use natural::schedule::{Schedule, Time, Days, Frequency};

// English generation
pub use english::generator::{to_english, to_english_detailed};

// Configuration
pub use config::loader::{Config, load_config, load_config_with_path};
