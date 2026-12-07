use std::{
    env,
    process::{Command, exit},
};

use crate::{
    cli::BuildOpts,
    compiler::{backend::transpile, frontend::emit_ast},
};

mod backend;
mod frontend;

pub fn compile(opts: BuildOpts, run: bool) {
    let statements = match emit_ast(&opts) {
        Ok(statements) => statements,
        _ => exit(1),
    };

    match transpile(&statements, &opts) {
        Ok(main_c) => {
            let exe = env::current_exe().expect("Cannot resolve current exe");

            let bordeauxc_dir = exe
                .parent()
                .and_then(|p| p.parent())
                .and_then(|p| p.parent())
                .expect("Cannot resolve bordeauxc/ directory");

            let runtime_dir = bordeauxc_dir.join("runtime");
            let runtime_c = runtime_dir.join("runtime.c");

            let out_file = opts.dir.join("target").join(opts.output);

            let status = Command::new("gcc")
                .arg("-O2")
                .arg(&main_c)
                .arg(&runtime_c)
                .arg("-I")
                .arg(bordeauxc_dir)
                .arg("-o")
                .arg(&out_file)
                .status()
                .expect("Failed to execute compiler");

            if !status.success() {
                eprintln!("C compilation failed");
                std::process::exit(1);
            }

            if run {
                let status = Command::new(&out_file)
                    .status()
                    .expect("Failed to execute program");

                if !status.success() {
                    eprintln!("Program exited with non-zero code");
                }
            }
        }
        Err(err) => {
            eprintln!("Error during transpiling: {}", err);
            std::process::exit(1);
        }
    }
}
