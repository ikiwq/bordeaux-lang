use std::{fs, path::PathBuf};

use crate::{
    cli::BuildOpts,
    compiler::frontend::{
        ast::{AstParser, statement::Statement},
        checker::Checker,
        scanner::Scanner,
        source::SourceManager,
    },
};

pub mod ast;
pub mod checker;
pub mod err;
pub mod project;
pub mod scanner;
pub mod source;

type Result<T> = std::result::Result<T, ()>;

pub fn emit_ast(opts: &BuildOpts) -> Result<Vec<Box<Statement>>> {
    let path = PathBuf::from("src").join("main.bdx");
    let source = fs::read_to_string(opts.dir.join(&path))
        .expect("Cannot open file src/main.bdx. Does the file exist?");

    let source_id = SourceManager::put_source(path.clone(), source);
    let source = SourceManager::get_source(source_id).unwrap();

    let (tokens, scan_errors) = Scanner::scan(source_id, &source.content);
    if opts.emit_tokens {
        print!("\n\n=== Output tokens for {} ===\n\n", &path.display());
        for token in &tokens {
            print!("{token}\n");
        }
    }

    let (mut statements, ast_errors) = AstParser::parse(tokens);
    let checker_errors = Checker::check(&mut statements);
    if opts.emit_ast {
        print!("\n\n=== Output AST for {} ===\n\n", &path.display());
        for statement in &statements {
            print!("{statement}\n");
        }
    }

    let mut has_error = false;
    if !scan_errors.is_empty() {
        has_error = true;
        for error in scan_errors {
            print!("{error}\n");
        }
    }
    if !ast_errors.is_empty() {
        has_error = true;
        for error in ast_errors {
            print!("{error}\n");
        }
    }
    if !checker_errors.is_empty() {
        has_error = true;
        for error in checker_errors {
            print!("{error}\n");
        }
    }

    if has_error {
        return Err(());
    }

    return Ok(statements);
}
