use std::{
    fs::{File, create_dir_all},
    io::{BufWriter, Write},
    path::PathBuf,
};

use crate::{
    cli::BuildOpts,
    compiler::frontend::ast::{
        expression::{Expression, ExpressionKind},
        statement::{Statement, StatementKind},
        ty::Ty,
    },
};

pub fn transpile(statements: &Vec<Box<Statement>>, opts: &BuildOpts) -> std::io::Result<PathBuf> {
    let target_folder = opts.dir.join("target");
    let build_folder = target_folder.join("build");
    create_dir_all(&build_folder)
        .expect("Cannot create build folder. Does the program have enough permissions?");

    let out_path = build_folder.join("main.c");
    let mut out = BufWriter::new(File::create(&out_path)?);

    writeln!(out, "#include \"runtime/runtime.h\"\n")?;

    for statement in statements {
        transpile_statement(&mut out, statement, 0)?;
    }
    out.flush()?;

    Ok(out_path)
}

const SPACES_PER_LEVEL: u8 = 4;

fn indent(level: usize) -> String {
    " ".repeat(level * SPACES_PER_LEVEL as usize)
}

fn transpile_statement(
    out: &mut impl Write,
    stmt: &Box<Statement>,
    level: usize,
) -> std::io::Result<()> {
    match &stmt.kind {
        StatementKind::Import(_) => {
            // Write logic as soon as we add modules and imports
            Ok(())
        }

        StatementKind::Fun(fun) => {
            let ind = indent(level);

            if fun.is_extern {
                write!(out, "{}extern ", ind)?;
            }

            write!(
                out,
                "{}{} {}(",
                ind,
                fun.return_ty.c_type(),
                fun.name.lexeme()
            )?;

            for (i, param) in fun.params.iter().enumerate() {
                if i > 0 {
                    write!(out, ", ")?;
                }
                write!(out, "{} {}", param.ty.c_type(), param.name.lexeme())?;
            }

            write!(out, ")")?;

            if fun.is_extern {
                writeln!(out, ";")?;
            } else {
                writeln!(out, " {{")?;
                let body = fun.body.as_ref().unwrap();
                transpile_statement(out, body, level + 1)?;
                writeln!(out, "{}}}", indent(level))?;
            }

            writeln!(out)?;
            Ok(())
        }

        StatementKind::Var(var) => {
            let ind = indent(level);
            write!(out, "{}{} {} = ", ind, var.ty.c_type(), var.name.lexeme())?;
            transpile_expression(out, &var.init)?;
            writeln!(out, ";")?;
            Ok(())
        }

        StatementKind::If(if_stmt) => {
            let ind = indent(level);
            write!(out, "{}if (", ind)?;
            transpile_expression(out, &if_stmt.condition)?;
            writeln!(out, ") {{")?;

            transpile_statement(out, &if_stmt.then_branch, level + 1)?;

            writeln!(out, "{}}}", indent(level))?;

            if let Some(else_stmt) = &if_stmt.else_branch {
                writeln!(out, "{}else {{", indent(level))?;
                transpile_statement(out, else_stmt, level + 1)?;
                writeln!(out, "{}}}", indent(level))?;
            }

            Ok(())
        }

        StatementKind::For(for_stmt) => {
            let ind = indent(level);
            write!(out, "{}for (", ind)?;

            if let Some(init) = for_stmt.init.as_ref() {
                transpile_statement(out, init, level)?;
            }
            write!(out, ";")?;

            if let Some(condition) = for_stmt.condition.as_ref() {
                transpile_expression(out, condition)?;
            }
            write!(out, ";")?;

            if let Some(increment) = for_stmt.increment.as_ref() {
                transpile_expression(out, increment)?;
            }

            writeln!(out, ") {{")?;

            transpile_statement(out, &for_stmt.body, level + 1)?;

            writeln!(out, "{}}}", indent(level))?;

            Ok(())
        }

        StatementKind::While(while_stmt) => {
            let ind = indent(level);
            write!(out, "{}while (", ind)?;
            transpile_expression(out, &while_stmt.condition)?;
            writeln!(out, ") {{")?;

            transpile_statement(out, &while_stmt.body, level + 1)?;

            writeln!(out, "{}}}", indent(level))?;

            Ok(())
        }

        StatementKind::Return(expr) => {
            let ind = indent(level);
            match expr {
                Some(e) => {
                    write!(out, "{}return ", ind)?;
                    transpile_expression(out, e)?;
                    writeln!(out, ";")?;
                }
                None => {
                    writeln!(out, "{}return;", ind)?;
                }
            }
            Ok(())
        }

        StatementKind::Continue => {
            writeln!(out, "{}continue;", indent(level))?;
            Ok(())
        }

        StatementKind::Break => {
            writeln!(out, "{}break;", indent(level))?;
            Ok(())
        }

        StatementKind::Block(stmts) => {
            for stmt in stmts {
                transpile_statement(out, stmt, level)?;
            }
            Ok(())
        }

        StatementKind::Expr(expr) => {
            let ind = indent(level);
            write!(out, "{}", ind)?;
            transpile_expression(out, expr)?;
            writeln!(out, ";")?;
            Ok(())
        }
    }
}

fn transpile_expression(out: &mut impl Write, expression: &Box<Expression>) -> std::io::Result<()> {
    match &expression.kind {
        ExpressionKind::Primary(literal) => {
            write!(out, "{}", literal.c_value())?;
            Ok(())
        }

        ExpressionKind::Var(token) => {
            write!(out, "{}", token.lexeme())?;
            Ok(())
        }

        ExpressionKind::Unary { op, right } => {
            write!(out, "{}(", op.lexeme())?;
            transpile_expression(out, right)?;
            write!(out, ")")?;
            Ok(())
        }

        ExpressionKind::Binary { left, op, right } => {
            let op_lex = op.lexeme();

            if op_lex == "+" && expression.ty == Ty::String {
                write!(out, "str_concat(")?;
                transpile_expression(out, left)?;
                write!(out, ", ")?;
                transpile_expression(out, right)?;
                write!(out, ")")?;
            } else {
                write!(out, "(")?;
                transpile_expression(out, left)?;
                write!(out, " {} ", op_lex)?;
                transpile_expression(out, right)?;
                write!(out, ")")?;
            }

            Ok(())
        }

        ExpressionKind::Assign { target, value } => {
            write!(out, "{} = ", target.lexeme())?;
            transpile_expression(out, value)?;
            Ok(())
        }

        ExpressionKind::Call { callee, args } => {
            write!(out, "{}(", callee.lexeme())?;
            for (i, arg) in args.iter().enumerate() {
                if i > 0 {
                    write!(out, ", ")?;
                }
                transpile_expression(out, arg)?;
            }
            write!(out, ")")?;
            Ok(())
        }
    }
}
