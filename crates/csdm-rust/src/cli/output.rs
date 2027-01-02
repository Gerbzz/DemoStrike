// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/output.ts

use crate::cli::format::{align_columns, truncate};
use serde::{Deserialize, Serialize};
use std::io::{self, IsTerminal, Write};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verbosity {
    /// Only the errors and the data requested, such as the JSON or a table.
    Quiet,
    Normal,
    /// Debug messages too.
    Verbose,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextStyle {
    Bold,
    Dim,
    Red,
    Green,
    Yellow,
    Cyan,
}

impl TextStyle {
    fn ansi_codes(self) -> (&'static str, &'static str) {
        match self {
            Self::Bold => ("\x1b[1m", "\x1b[22m"),
            Self::Dim => ("\x1b[2m", "\x1b[22m"),
            Self::Red => ("\x1b[31m", "\x1b[39m"),
            Self::Green => ("\x1b[32m", "\x1b[39m"),
            Self::Yellow => ("\x1b[33m", "\x1b[39m"),
            Self::Cyan => ("\x1b[36m", "\x1b[39m"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableCell {
    Plain(String),
    Styled { text: String, style: TextStyle },
}

impl TableCell {
    pub fn plain(text: impl Into<String>) -> Self {
        Self::Plain(text.into())
    }

    pub fn styled(text: impl Into<String>, style: TextStyle) -> Self {
        Self::Styled {
            text: text.into(),
            style,
        }
    }

    pub fn text(&self) -> &str {
        match self {
            Self::Plain(text) | Self::Styled { text, .. } => text,
        }
    }

    pub fn style(&self) -> Option<TextStyle> {
        match self {
            Self::Plain(_) => None,
            Self::Styled { style, .. } => Some(*style),
        }
    }
}

impl From<String> for TableCell {
    fn from(value: String) -> Self {
        Self::Plain(value)
    }
}

impl From<&str> for TableCell {
    fn from(value: &str) -> Self {
        Self::Plain(value.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FailedDemo {
    pub demo_path: String,
    /// Details such as the analyzer output, printed at the end so long outputs do not interleave with progress.
    pub details: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub succeeded: usize,
    /// Describes the succeeded items, e.g. `"analyzed"` or `"downloaded"`.
    pub label: String,
    pub skipped: usize,
    pub failed: usize,
}

impl Summary {
    pub fn new(succeeded: usize, label: impl Into<String>) -> Self {
        Self {
            succeeded,
            label: label.into(),
            skipped: 0,
            failed: 0,
        }
    }

    pub fn with_counts(
        succeeded: usize,
        label: impl Into<String>,
        skipped: usize,
        failed: usize,
    ) -> Self {
        Self {
            succeeded,
            label: label.into(),
            skipped,
            failed,
        }
    }
}

enum OutputSink {
    Stdio,
    Buffer { stdout: String, stderr: String },
}

/// CLI terminal output controller mirroring `csdm/cli/output.ts`:
/// - Supports JSON mode (redirects normal logs/progress to stderr so stdout carries only JSON).
/// - Supports quiet/normal/verbose verbosity levels.
/// - Manages interactive single-line progress updates and clean erasure before writes.
/// - Supports in-memory capture (`Output::buffered`) for deterministic tests and embedding.
pub struct Output {
    sink: OutputSink,
    is_json_mode: bool,
    verbosity: Verbosity,
    progress_message: String,
    is_progress_displayed: bool,
    interactive_stdout: bool,
    interactive_stderr: bool,
    columns: usize,
    started_at: Instant,
}

impl Default for Output {
    fn default() -> Self {
        Self::stdio()
    }
}

impl Output {
    pub fn stdio() -> Self {
        let ci = std::env::var_os("CI").is_some();
        let dumb = std::env::var("TERM").ok().as_deref() == Some("dumb");
        let allow_tty = !ci && !dumb;
        let columns = std::env::var("COLUMNS")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|&n| n > 0)
            .unwrap_or(80);
        Self {
            sink: OutputSink::Stdio,
            is_json_mode: false,
            verbosity: Verbosity::Normal,
            progress_message: String::new(),
            is_progress_displayed: false,
            interactive_stdout: allow_tty && io::stdout().is_terminal(),
            interactive_stderr: allow_tty && io::stderr().is_terminal(),
            columns,
            started_at: Instant::now(),
        }
    }

    pub fn buffered(interactive: bool, columns: usize) -> Self {
        Self {
            sink: OutputSink::Buffer {
                stdout: String::new(),
                stderr: String::new(),
            },
            is_json_mode: false,
            verbosity: Verbosity::Normal,
            progress_message: String::new(),
            is_progress_displayed: false,
            interactive_stdout: interactive,
            interactive_stderr: interactive,
            columns: columns.max(1),
            started_at: Instant::now(),
        }
    }

    pub fn stdout_buffer(&self) -> Option<&str> {
        match &self.sink {
            OutputSink::Buffer { stdout, .. } => Some(stdout.as_str()),
            OutputSink::Stdio => None,
        }
    }

    pub fn stderr_buffer(&self) -> Option<&str> {
        match &self.sink {
            OutputSink::Buffer { stderr, .. } => Some(stderr.as_str()),
            OutputSink::Stdio => None,
        }
    }

    pub fn is_json_mode(&self) -> bool {
        self.is_json_mode
    }

    pub fn verbosity(&self) -> Verbosity {
        self.verbosity
    }

    fn is_interactive(&self) -> bool {
        if self.is_json_mode {
            self.interactive_stderr
        } else {
            self.interactive_stdout
        }
    }

    /// Prints messages and progress on stderr so stdout contains only JSON printed with `json()`.
    pub fn enable_json_mode(&mut self) {
        self.clear_progress();
        self.is_json_mode = true;
    }

    pub fn set_verbosity(&mut self, verbosity: Verbosity) {
        self.verbosity = verbosity;
    }

    pub fn json<T: Serialize>(&mut self, data: &T) -> Result<(), serde_json::Error> {
        self.clear_progress();
        let serialized = serde_json::to_string_pretty(data)?;
        self.write_raw_stdout(&format!("{serialized}\n"));
        Ok(())
    }

    pub fn flush(&mut self) {
        if let OutputSink::Stdio = self.sink {
            let _ = io::stdout().flush();
            let _ = io::stderr().flush();
        }
    }

    pub fn log(&mut self, message: &str) {
        if self.verbosity != Verbosity::Quiet {
            self.print(message);
        }
    }

    pub fn print(&mut self, message: &str) {
        let line = format!("{message}\n");
        self.write_intercepted_message(&line);
    }

    pub fn debug(&mut self, message: &str) {
        if self.verbosity == Verbosity::Verbose {
            let elapsed = self.started_at.elapsed().as_secs_f64();
            let formatted = format!("[{elapsed:.2}s] {message}");
            let styled = self.style_for_stderr(TextStyle::Dim, &formatted);
            self.write_intercepted_stderr(&format!("{styled}\n"));
        }
    }

    pub fn success(&mut self, message: &str) {
        let check = self.style_for_message(TextStyle::Green, "✔");
        self.log(&format!("{check} {message}"));
    }

    pub fn error(&mut self, message: &str) {
        let mut lines = message.split('\n');
        let first = lines.next().unwrap_or("");
        let styled_first = self.style_for_stderr(TextStyle::Red, first);
        let mut out = vec![styled_first];
        out.extend(lines.map(ToString::to_string));
        self.write_intercepted_stderr(&format!("{}\n", out.join("\n")));
    }

    pub fn hint(&mut self, message: &str) {
        let styled = self.style_for_stderr(TextStyle::Dim, message);
        self.write_intercepted_stderr(&format!("{styled}\n"));
    }

    pub fn format_path(&self, path: &str) -> String {
        self.style_for_message(TextStyle::Dim, path)
    }

    pub fn progress(&mut self, message: &str) {
        if self.verbosity == Verbosity::Quiet {
            return;
        }
        if self.is_interactive() {
            self.render_progress(message);
        } else {
            self.log(message);
        }
    }

    pub fn live_progress(&mut self, message: &str) {
        if self.is_interactive() && self.verbosity != Verbosity::Quiet {
            self.render_progress(message);
        }
    }

    pub fn clear_progress(&mut self) {
        self.erase_progress_line();
        self.progress_message.clear();
    }

    /// Prints a line such as `"✔ 480 analyzed · ↷ 15 skipped · ✖ 5 failed"`, omitting 0 counts
    /// except the succeeded count.
    pub fn summary(&mut self, summary: &Summary) {
        let mut parts = vec![self.style_for_message(
            TextStyle::Green,
            &format!("✔ {} {}", summary.succeeded, summary.label),
        )];
        if summary.skipped > 0 {
            parts.push(self.style_for_message(
                TextStyle::Yellow,
                &format!("↷ {} skipped", summary.skipped),
            ));
        }
        if summary.failed > 0 {
            parts.push(self.style_for_message(
                TextStyle::Red,
                &format!("✖ {} failed", summary.failed),
            ));
        }
        self.clear_progress();
        self.log(&parts.join(" · "));
    }

    pub fn failed_demos(&mut self, failed_demos: &[FailedDemo]) {
        if failed_demos.is_empty() {
            return;
        }

        let mut lines = vec!["Failed demos:".to_string()];
        for demo in failed_demos {
            lines.push(format!("  {}", demo.demo_path));
            for line in demo.details.trim_end().split('\n') {
                lines.push(format!("    {line}"));
            }
        }
        self.error(&lines.join("\n"));
    }

    pub fn table(&mut self, headers: &[&str], rows: &[Vec<TableCell>]) {
        let mut cells: Vec<Vec<TableCell>> = Vec::with_capacity(rows.len() + 1);
        cells.push(
            headers
                .iter()
                .map(|h| TableCell::styled(*h, TextStyle::Bold))
                .collect(),
        );
        cells.extend(rows.iter().cloned());

        let raw_rows: Vec<Vec<String>> = cells
            .iter()
            .map(|row| row.iter().map(|c| c.text().to_string()).collect())
            .collect();
        let max_width = if self.is_interactive() {
            Some(self.columns.saturating_sub(1))
        } else {
            None
        };
        let aligned_rows = align_columns(&raw_rows, max_width);

        for (row_idx, row) in aligned_rows.iter().enumerate() {
            let line: String = row
                .iter()
                .enumerate()
                .map(|(col_idx, text)| match cells[row_idx][col_idx].style() {
                    Some(style) => self.style_for_message(style, text),
                    None => text.clone(),
                })
                .collect();
            self.print(&line);
        }
    }

    fn style_text(style: TextStyle, text: &str, colorize: bool) -> String {
        if !colorize {
            return text.to_string();
        }
        let (open, close) = style.ansi_codes();
        format!("{open}{text}{close}")
    }

    fn style_for_message(&self, style: TextStyle, text: &str) -> String {
        Self::style_text(style, text, self.is_interactive())
    }

    fn style_for_stderr(&self, style: TextStyle, text: &str) -> String {
        Self::style_text(style, text, self.interactive_stderr)
    }

    fn write_raw_stdout(&mut self, text: &str) {
        match &mut self.sink {
            OutputSink::Stdio => {
                let _ = io::stdout().write_all(text.as_bytes());
            }
            OutputSink::Buffer { stdout, .. } => stdout.push_str(text),
        }
    }

    fn write_raw_stderr(&mut self, text: &str) {
        match &mut self.sink {
            OutputSink::Stdio => {
                let _ = io::stderr().write_all(text.as_bytes());
            }
            OutputSink::Buffer { stderr, .. } => stderr.push_str(text),
        }
    }

    fn write_progress(&mut self, text: &str) {
        if self.is_json_mode {
            self.write_raw_stderr(text);
        } else {
            self.write_raw_stdout(text);
        }
    }

    fn render_progress(&mut self, message: &str) {
        let max_length = self.columns.saturating_sub(1);
        self.progress_message = truncate(message, max_length);
        let msg = self.progress_message.clone();
        self.write_progress(&format!("\r\x1b[2K{msg}"));
        self.is_progress_displayed = true;
    }

    fn erase_progress_line(&mut self) {
        if self.is_progress_displayed {
            self.write_progress("\r\x1b[2K");
            self.is_progress_displayed = false;
        }
    }

    fn write_intercepted_message(&mut self, chunk: &str) {
        self.erase_progress_line();
        if self.is_json_mode {
            self.write_raw_stderr(chunk);
        } else {
            self.write_raw_stdout(chunk);
        }
        if !self.progress_message.is_empty() && chunk.ends_with('\n') {
            let msg = self.progress_message.clone();
            self.write_progress(&msg);
            self.is_progress_displayed = true;
        }
    }

    fn write_intercepted_stderr(&mut self, chunk: &str) {
        self.erase_progress_line();
        self.write_raw_stderr(chunk);
        if !self.progress_message.is_empty() && chunk.ends_with('\n') {
            let msg = self.progress_message.clone();
            self.write_progress(&msg);
            self.is_progress_displayed = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_mode_routes_logs_to_stderr_and_json_to_stdout() {
        let mut out = Output::buffered(false, 80);
        out.enable_json_mode();
        out.log("progress message");
        out.json(&serde_json::json!({ "ok": true })).unwrap();

        assert_eq!(out.stderr_buffer().unwrap(), "progress message\n");
        assert_eq!(out.stdout_buffer().unwrap(), "{\n  \"ok\": true\n}\n");
    }

    #[test]
    fn summary_omits_zero_skipped_and_failed_counts() {
        let mut out = Output::buffered(false, 80);
        out.summary(&Summary::new(3, "analyzed"));
        out.summary(&Summary::with_counts(10, "downloaded", 2, 1));

        assert_eq!(
            out.stdout_buffer().unwrap(),
            "✔ 3 analyzed\n✔ 10 downloaded · ↷ 2 skipped · ✖ 1 failed\n"
        );
    }

    #[test]
    fn quiet_mode_suppresses_logs_but_keeps_errors_and_print() {
        let mut out = Output::buffered(false, 80);
        out.set_verbosity(Verbosity::Quiet);
        out.log("hidden");
        out.print("visible");
        out.error("boom");

        assert_eq!(out.stdout_buffer().unwrap(), "visible\n");
        assert_eq!(out.stderr_buffer().unwrap(), "boom\n");
    }
}
