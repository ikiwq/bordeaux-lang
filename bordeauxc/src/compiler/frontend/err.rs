use std::fmt;

use crate::compiler::frontend::{scanner::span::Span, source::SourceManager};

pub struct FrontendErr {
    pub span: Span,
    pub error: String,
}

impl FrontendErr {
    pub fn new(span: Span, error: String) -> Self {
        return FrontendErr { span, error };
    }
}

impl fmt::Display for FrontendErr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let source = SourceManager::get_source(self.span.source_id)
            .expect("unknown source id in error span");

        let line_text = source
            .content
            .lines()
            .nth(self.span.line as usize - 1)
            .unwrap_or("");

        let line_start_byte: usize = source
            .content
            .lines()
            .take(self.span.line as usize - 1)
            .map(|l| l.len() + 1)
            .sum();

        let col = self
            .span
            .start
            .saturating_sub(line_start_byte as u32)
            .saturating_add(1) as usize;

        let line_no = self.span.line.to_string();
        let margin: String = " ".repeat(line_no.len() + 1);
        let padding = " ".repeat(col - 1);
        let carets = "^".repeat(self.span.len.max(1) as usize);

        writeln!(f, "error: {}", self.error)?;
        writeln!(
            f,
            "{margin}--> {}:{}:{}",
            source.path.display(),
            self.span.line,
            col
        )?;
        writeln!(f, "{margin}|")?;
        writeln!(f, "{line_no} | {line_text}")?;
        writeln!(f, "{margin}| {padding}{carets}")?;

        Ok(())
    }
}
