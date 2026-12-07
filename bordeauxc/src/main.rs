use crate::{
    cli::{Cli, Command},
    compiler::compile,
    project::Project,
};
use clap::Parser;

mod cli;
mod compiler;
mod project;

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::New { name } => {
            Project::default(&name);
        }
        Command::Build(build_opts) => {
            compile(build_opts, false);
        }
        Command::Run(build_opts) => {
            compile(build_opts, true);
        }
    }
}
