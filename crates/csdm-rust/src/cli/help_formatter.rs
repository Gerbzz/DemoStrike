// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/help-formatter.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/help-formatter.test.ts

use crate::cli::parse_command_args::{CommandOption, CommandOptions, OptionType};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpRow {
    pub label: String,
    pub description: String,
}

impl HelpRow {
    pub fn new(label: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            description: description.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandExample {
    pub description: String,
    pub args: String,
}

impl CommandExample {
    pub fn new(description: impl Into<String>, args: impl Into<String>) -> Self {
        Self {
            description: description.into(),
            args: args.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CommandHelp {
    pub name: String,
    pub description: String,
    /// Usages without the `"csdm <name>"` prefix.
    pub usages: Vec<String>,
    pub notes: Vec<String>,
    pub arguments: Vec<HelpRow>,
    pub sub_commands: Vec<HelpRow>,
    pub options: CommandOptions,
    /// Example args without the `"csdm <name>"` prefix.
    pub examples: Vec<CommandExample>,
}

#[derive(Debug, Clone)]
pub struct HelpFormatter {
    indent: &'static str,
    column_gap: usize,
    max_label_width: usize,
    min_description_width: usize,
    terminal_columns_override: Option<usize>,
    is_windows: bool,
}

impl Default for HelpFormatter {
    fn default() -> Self {
        Self::new()
    }
}

impl HelpFormatter {
    pub fn new() -> Self {
        Self {
            indent: "  ",
            column_gap: 2,
            max_label_width: 40,
            min_description_width: 30,
            terminal_columns_override: None,
            is_windows: cfg!(windows),
        }
    }

    pub fn with_terminal_width(mut self, columns: usize) -> Self {
        self.terminal_columns_override = Some(columns);
        self
    }

    pub fn with_windows(mut self, is_windows: bool) -> Self {
        self.is_windows = is_windows;
        self
    }

    fn help_option() -> CommandOption {
        CommandOption::boolean("Show this help.").short('h')
    }

    pub fn format_command_help(&self, help: &CommandHelp) -> String {
        let mut options = help.options.clone();
        options.insert("help", Self::help_option());

        // Maintain insertion order of option groups just like JS Map.
        let mut option_rows_per_group: Vec<(String, Vec<HelpRow>)> = Vec::new();
        for (name, option) in options.iter() {
            let group = option.group.as_deref().unwrap_or("Options");
            let row = HelpRow {
                label: self.format_option_label(name, option),
                description: self.format_option_description(option),
            };
            if let Some((_, rows)) = option_rows_per_group
                .iter_mut()
                .find(|(g, _)| g == group)
            {
                rows.push(row);
            } else {
                option_rows_per_group.push((group.to_string(), vec![row]));
            }
        }

        let mut all_rows: Vec<&HelpRow> = Vec::new();
        all_rows.extend(help.arguments.iter());
        all_rows.extend(help.sub_commands.iter());
        for (_, rows) in &option_rows_per_group {
            all_rows.extend(rows.iter());
        }
        let label_width = self.get_label_width(&all_rows);

        let usage_lines: Vec<String> = help
            .usages
            .iter()
            .map(|usage| format!("{}csdm {} {}", self.indent, help.name, usage).trim_end().to_string())
            .collect();

        let mut sections = vec![
            help.description.clone(),
            self.format_section("Usage", &usage_lines),
        ];

        for note in &help.notes {
            sections.push(self.wrap_text(note, self.get_terminal_width()).join("\n"));
        }

        if !help.arguments.is_empty() {
            sections.push(self.format_section(
                "Arguments",
                &self.format_rows(&help.arguments, label_width),
            ));
        }

        if !help.sub_commands.is_empty() {
            sections.push(self.format_section(
                "Commands",
                &self.format_rows(&help.sub_commands, label_width),
            ));
        }

        for (group, rows) in &option_rows_per_group {
            sections.push(self.format_section(group, &self.format_rows(rows, label_width)));
        }

        if !help.examples.is_empty() {
            let mut lines = Vec::with_capacity(help.examples.len() * 2);
            for example in &help.examples {
                lines.push(format!("{}{}:", self.indent, example.description));
                let cmd_line = format!(
                    "{}{}csdm {} {}",
                    self.indent, self.indent, help.name, example.args
                );
                lines.push(cmd_line.trim_end().to_string());
            }
            sections.push(self.format_section("Examples", &lines));
        }

        sections.join("\n\n")
    }

    pub fn format_options_section(&self, title: &str, options: &CommandOptions) -> String {
        let rows: Vec<HelpRow> = options
            .iter()
            .map(|(name, option)| HelpRow {
                label: self.format_option_label(name, option),
                description: self.format_option_description(option),
            })
            .collect();

        self.format_rows_section(title, &rows)
    }

    pub fn format_rows_section(&self, title: &str, rows: &[HelpRow]) -> String {
        let row_refs: Vec<&HelpRow> = rows.iter().collect();
        let label_width = self.get_label_width(&row_refs);
        self.format_section(title, &self.format_rows(rows, label_width))
    }

    pub fn format_example_path(&self, segments: &[&str]) -> String {
        if self.is_windows {
            format!("\"C:\\Users\\username\\{}\"", segments.join("\\"))
        } else {
            format!("~/{}", segments.join("/"))
        }
    }

    fn get_terminal_width(&self) -> usize {
        let cols = self
            .terminal_columns_override
            .or_else(|| {
                std::env::var("COLUMNS")
                    .ok()
                    .and_then(|v| v.parse::<usize>().ok())
                    .filter(|&n| n > 0)
            })
            .unwrap_or(80);
        cols.min(100)
    }

    fn wrap_text(&self, text: &str, width: usize) -> Vec<String> {
        let mut lines = Vec::new();
        for paragraph in text.split('\n') {
            let mut line = String::new();
            for word in paragraph.split(' ') {
                if line.is_empty() {
                    line = word.to_string();
                } else if line.chars().count() + 1 + word.chars().count() <= width {
                    line.push(' ');
                    line.push_str(word);
                } else {
                    lines.push(line);
                    line = word.to_string();
                }
            }
            lines.push(line);
        }
        lines
    }

    fn get_label_width(&self, rows: &[&HelpRow]) -> usize {
        let longest = rows
            .iter()
            .map(|row| row.label.chars().count())
            .max()
            .unwrap_or(0);
        longest.min(self.max_label_width)
    }

    fn format_rows(&self, rows: &[HelpRow], label_width: usize) -> Vec<String> {
        let description_column = self.indent.len() + label_width + self.column_gap;
        let description_width = self
            .get_terminal_width()
            .saturating_sub(description_column)
            .max(self.min_description_width);
        let description_indent = " ".repeat(description_column);
        let mut lines = Vec::new();

        for row in rows {
            let mut description_lines = self.wrap_text(&row.description, description_width);
            let label_len = row.label.chars().count();
            // Labels too long to be aligned have their description starting on the next line.
            if label_len > label_width {
                lines.push(format!("{}{}", self.indent, row.label));
            } else {
                let first_line = if description_lines.is_empty() {
                    String::new()
                } else {
                    description_lines.remove(0)
                };
                let pad_len = (label_width + self.column_gap).saturating_sub(label_len);
                let line = format!(
                    "{}{}{}{}",
                    self.indent,
                    row.label,
                    " ".repeat(pad_len),
                    first_line
                );
                lines.push(line.trim_end().to_string());
            }
            for line in description_lines {
                lines.push(format!("{description_indent}{line}"));
            }
        }

        lines
    }

    fn format_section(&self, title: &str, lines: &[String]) -> String {
        let mut out = Vec::with_capacity(lines.len() + 1);
        out.push(format!("{title}:"));
        out.extend(lines.iter().cloned());
        out.join("\n")
    }

    fn format_option_label(&self, name: &str, option: &CommandOption) -> String {
        let short = match option.short {
            Some(ch) => format!("-{ch}, "),
            None => "    ".to_string(),
        };
        let long_name = if option.negatable {
            format!("--[no-]{name}")
        } else {
            format!("--{name}")
        };
        let value = if option.option_type == OptionType::String {
            format!(" <{}>", option.value_name.as_deref().unwrap_or("value"))
        } else {
            String::new()
        };

        format!("{short}{long_name}{value}")
    }

    fn format_option_description(&self, option: &CommandOption) -> String {
        let mut description = option.description.clone();
        if let Some(choices) = &option.choices {
            description.push_str(&format!("\nAllowed values: {}", choices.join(", ")));
        }
        if let Some(default_value) = &option.default_value {
            description.push_str(&format!("\nDefault: {default_value}"));
        }
        if option.multiple {
            description.push_str("\nCan be repeated.");
        }
        description
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_command_help_matches_upstream_snapshot() {
        let formatter = HelpFormatter::new().with_terminal_width(80);
        let options = CommandOptions::new()
            .with(
                "source",
                CommandOption::string("Demo source.")
                    .value_name("source")
                    .choices(&["valve", "esl"])
                    .default_value("valve"),
            )
            .with("output", CommandOption::string("Output folder.").short('o'))
            .with(
                "show-x-ray",
                CommandOption::boolean("Show the X-Ray.").negatable(),
            )
            .with("tag", CommandOption::string("Tag.").multiple())
            .with(
                "ffmpeg-crf",
                CommandOption::string("CRF.")
                    .value_name("number")
                    .group("FFmpeg options"),
            );

        let help = formatter.format_command_help(&CommandHelp {
            name: "analyze".to_string(),
            description: "Analyze demos.".to_string(),
            usages: vec!["<demo-paths...> [options]".to_string()],
            notes: vec!["Demos already analyzed are skipped.".to_string()],
            arguments: vec![HelpRow::new("<demo-paths...>", ".dem files or folders.")],
            sub_commands: vec![],
            options,
            examples: vec![CommandExample::new("Analyze 1 demo", "demo.dem")],
        });

        let expected = [
            "Analyze demos.",
            "",
            "Usage:",
            "  csdm analyze <demo-paths...> [options]",
            "",
            "Demos already analyzed are skipped.",
            "",
            "Arguments:",
            "  <demo-paths...>            .dem files or folders.",
            "",
            "Options:",
            "      --source <source>      Demo source.",
            "                             Allowed values: valve, esl",
            "                             Default: valve",
            "  -o, --output <value>       Output folder.",
            "      --[no-]show-x-ray      Show the X-Ray.",
            "      --tag <value>          Tag.",
            "                             Can be repeated.",
            "  -h, --help                 Show this help.",
            "",
            "FFmpeg options:",
            "      --ffmpeg-crf <number>  CRF.",
            "",
            "Examples:",
            "  Analyze 1 demo:",
            "    csdm analyze demo.dem",
        ]
        .join("\n");

        assert_eq!(help, expected);
    }

    #[test]
    fn format_rows_section_wraps_long_descriptions() {
        let formatter = HelpFormatter::new().with_terminal_width(40);
        let section = formatter.format_rows_section(
            "Commands",
            &[
                HelpRow::new("json", "Export demos into JSON files."),
                HelpRow::new(
                    "video",
                    "Generate videos from demos and control the video generation queue.",
                ),
            ],
        );

        let expected = [
            "Commands:",
            "  json   Export demos into JSON files.",
            "  video  Generate videos from demos and",
            "         control the video generation",
            "         queue.",
        ]
        .join("\n");

        assert_eq!(section, expected);
    }

    #[test]
    fn format_rows_section_starts_description_on_next_line_when_label_too_long() {
        let label = format!("--{}", "a".repeat(45));
        let formatter = HelpFormatter::new().with_terminal_width(100);
        let section = formatter.format_rows_section(
            "Options",
            &[
                HelpRow::new(&label, "Long option."),
                HelpRow::new("--short", "Short option."),
            ],
        );

        let expected = [
            "Options:".to_string(),
            format!("  {label}"),
            format!("{}Long option.", " ".repeat(44)),
            format!("  --short{}Short option.", " ".repeat(35)),
        ]
        .join("\n");

        assert_eq!(section, expected);
    }
}
