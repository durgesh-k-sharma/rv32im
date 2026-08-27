//! Rich diagnostic reporting using `codespan-reporting`.

use crate::span::Span;
use codespan_reporting::diagnostic::{Diagnostic, Label};
use codespan_reporting::files::SimpleFiles;
use codespan_reporting::term::{self, termcolor::Buffer};

#[derive(Debug, Clone, PartialEq)]
pub enum DiagnosticLevel {
    Error,
    Warning,
    Note,
}

#[derive(Debug, Clone)]
pub struct AsmDiagnostic {
    pub level: DiagnosticLevel,
    pub message: String,
    pub span: Span,
    pub notes: Vec<String>,
}

impl AsmDiagnostic {
    pub fn error(message: impl Into<String>, span: Span) -> Self {
        Self {
            level: DiagnosticLevel::Error,
            message: message.into(),
            span,
            notes: Vec::new(),
        }
    }

    pub fn warning(message: impl Into<String>, span: Span) -> Self {
        Self {
            level: DiagnosticLevel::Warning,
            message: message.into(),
            span,
            notes: Vec::new(),
        }
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }
}

pub struct DiagnosticReporter<'a> {
    file_name: &'a str,
    source: &'a str,
}

impl<'a> DiagnosticReporter<'a> {
    pub fn new(file_name: &'a str, source: &'a str) -> Self {
        Self { file_name, source }
    }

    pub fn render(&self, diagnostics: &[AsmDiagnostic]) -> String {
        let mut files = SimpleFiles::new();
        let file_id = files.add(self.file_name, self.source);

        let mut buffer = Buffer::no_color();
        let config = codespan_reporting::term::Config::default();

        for diag in diagnostics {
            let label = Label::primary(file_id, diag.span.to_range()).with_message(&diag.message);

            let codespan_diag = match diag.level {
                DiagnosticLevel::Error => Diagnostic::error(),
                DiagnosticLevel::Warning => Diagnostic::warning(),
                DiagnosticLevel::Note => Diagnostic::note(),
            }
            .with_message(&diag.message)
            .with_labels(vec![label])
            .with_notes(diag.notes.clone());

            let _ = term::emit(&mut buffer, &config, &files, &codespan_diag);
        }

        String::from_utf8_lossy(buffer.as_slice()).to_string()
    }
}
