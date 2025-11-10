use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "jsmm")]
#[command(author = "Your Name")]
#[command(version = "0.1.0")]
#[command(about = "JavaScript Memory Management Tool", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Analyze JavaScript memory usage
    Analyze {
        /// Path to the JavaScript file or project
        #[arg(short, long)]
        path: String,

        /// Show detailed analysis
        #[arg(short, long)]
        verbose: bool,
    },

    /// Detect memory leaks in JavaScript code
    Detect {
        /// Path to the JavaScript file
        #[arg(short, long)]
        path: String,
    },

    /// Generate memory usage report
    Report {
        /// Output format (json, html, text)
        #[arg(short, long, default_value = "text")]
        format: String,

        /// Output file path
        #[arg(short, long)]
        output: Option<String>,
    },

    /// Show memory optimization suggestions
    Optimize {
        /// Path to the JavaScript file
        #[arg(short, long)]
        path: String,
    },
}
