use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Args, Clone)]
pub struct BuildOpts {
    /// Project directory containing project.toml
    #[arg(short = 'C', long, value_name = "DIR", default_value = ".")]
    pub dir: PathBuf,

    /// Write output to <FILE>
    #[arg(short, long, value_name = "FILE", default_value = "out")]
    pub output: PathBuf,

    /// Print the token stream
    #[arg(long)]
    pub emit_tokens: bool,

    /// Print the abstract syntax tree
    #[arg(long)]
    pub emit_ast: bool,
}

#[derive(Subcommand)]
pub enum Command {
    /// Creates a project
    New {
        #[arg(value_name = "NAME")]
        name: String,
    },
    /// Compile the project
    Build(BuildOpts),
    /// Compile and run the project
    Run(BuildOpts),
}
