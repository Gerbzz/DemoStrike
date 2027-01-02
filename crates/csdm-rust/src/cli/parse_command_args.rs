// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/parse-command-args.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/parse-command-args.test.ts

use crate::cli::errors::InvalidArgument;
use crate::cli::find_similar_name::find_similar_name;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OptionType {
    String,
    Boolean,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandOption {
    pub option_type: OptionType,
    pub short: Option<char>,
    pub description: String,
    /// Placeholder of the value in the help, e.g. `"path"` for `"--output <path>"`.
    pub value_name: Option<String>,
    /// Allowed values of a string option.
    pub choices: Option<Vec<String>>,
    /// Default value displayed in the help only; commands apply defaults themselves.
    pub default_value: Option<String>,
    /// Boolean option that can be disabled with `--no-<name>`.
    pub negatable: bool,
    /// String option that can be repeated, its values collected in an array.
    pub multiple: bool,
    /// Title of the help section where the option is listed (`"Options"` by default).
    pub group: Option<String>,
}

impl CommandOption {
    pub fn boolean(description: impl Into<String>) -> Self {
        Self {
            option_type: OptionType::Boolean,
            short: None,
            description: description.into(),
            value_name: None,
            choices: None,
            default_value: None,
            negatable: false,
            multiple: false,
            group: None,
        }
    }

    pub fn string(description: impl Into<String>) -> Self {
        Self {
            option_type: OptionType::String,
            short: None,
            description: description.into(),
            value_name: None,
            choices: None,
            default_value: None,
            negatable: false,
            multiple: false,
            group: None,
        }
    }

    pub fn short(mut self, short: char) -> Self {
        self.short = Some(short);
        self
    }

    pub fn value_name(mut self, name: impl Into<String>) -> Self {
        self.value_name = Some(name.into());
        self
    }

    pub fn choices<S: AsRef<str>>(mut self, choices: &[S]) -> Self {
        self.choices = Some(choices.iter().map(|s| s.as_ref().to_string()).collect());
        self
    }

    pub fn default_value(mut self, value: impl Into<String>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    pub fn negatable(mut self) -> Self {
        self.negatable = true;
        self
    }

    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }
}

/// Insertion-ordered map of CLI options (preserves JS `Record<string, CommandOption>` key ordering
/// for deterministic help sections and typo suggestions).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommandOptions {
    entries: Vec<(String, CommandOption)>,
}

impl CommandOptions {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn insert(&mut self, name: impl Into<String>, option: CommandOption) -> &mut Self {
        let name = name.into();
        if let Some((_, existing)) = self.entries.iter_mut().find(|(k, _)| k == &name) {
            *existing = option;
        } else {
            self.entries.push((name, option));
        }
        self
    }

    pub fn with(mut self, name: impl Into<String>, option: CommandOption) -> Self {
        self.insert(name, option);
        self
    }

    pub fn extend_from(&mut self, other: &CommandOptions) {
        for (name, option) in &other.entries {
            self.insert(name.clone(), option.clone());
        }
    }

    pub fn merged(&self, other: &CommandOptions) -> Self {
        let mut copy = self.clone();
        copy.extend_from(other);
        copy
    }

    pub fn get(&self, name: &str) -> Option<&CommandOption> {
        self.entries
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v)
    }

    pub fn find_by_short(&self, short: char) -> Option<(&str, &CommandOption)> {
        self.entries
            .iter()
            .find(|(_, v)| v.short == Some(short))
            .map(|(k, v)| (k.as_str(), v))
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &CommandOption)> {
        self.entries.iter().map(|(k, v)| (k.as_str(), v))
    }

    pub fn keys(&self) -> Vec<&str> {
        self.entries.iter().map(|(k, _)| k.as_str()).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedOptionValue {
    Bool(bool),
    String(String),
    Multiple(Vec<String>),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedCommandArgs {
    pub values: BTreeMap<String, ParsedOptionValue>,
    pub positionals: Vec<String>,
}

impl ParsedCommandArgs {
    pub fn get_bool(&self, name: &str) -> Option<bool> {
        match self.values.get(name) {
            Some(ParsedOptionValue::Bool(v)) => Some(*v),
            _ => None,
        }
    }

    pub fn get_str(&self, name: &str) -> Option<&str> {
        match self.values.get(name) {
            Some(ParsedOptionValue::String(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn get_multi(&self, name: &str) -> Option<&[String]> {
        match self.values.get(name) {
            Some(ParsedOptionValue::Multiple(v)) => Some(v.as_slice()),
            _ => None,
        }
    }
}

fn build_unknown_option_message(raw_name: &str, options: &CommandOptions) -> String {
    let message = format!("Unknown option: {raw_name}");
    if !raw_name.starts_with("--") {
        return message;
    }

    let keys = options.keys();
    match find_similar_name(&raw_name[2..], &keys) {
        Some(similar_name) => format!("{message}\nDid you mean --{similar_name}?"),
        None => message,
    }
}

fn store_string_value(
    values: &mut BTreeMap<String, ParsedOptionValue>,
    name: &str,
    option: &CommandOption,
    value: String,
) {
    if option.multiple {
        match values.entry(name.to_string()) {
            std::collections::btree_map::Entry::Occupied(mut entry) => {
                if let ParsedOptionValue::Multiple(vec) = entry.get_mut() {
                    vec.push(value);
                }
            }
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(ParsedOptionValue::Multiple(vec![value]));
            }
        }
    } else {
        values.insert(name.to_string(), ParsedOptionValue::String(value));
    }
}

fn validate_choices(
    raw_name: &str,
    option: &CommandOption,
    value: &str,
) -> Result<(), InvalidArgument> {
    if let Some(choices) = &option.choices {
        if !choices.iter().any(|choice| choice == value) {
            return Err(InvalidArgument::new(format!(
                "Invalid value \"{value}\" for {raw_name}, allowed values: {}",
                choices.join(", ")
            )));
        }
    }
    Ok(())
}

/// Parses command arguments and validates all options, negatable booleans, choices,
/// multiple values, and positional arguments with user-friendly error messages.
pub fn parse_command_args<S: AsRef<str>>(
    args: &[S],
    options: &CommandOptions,
    allow_positionals: bool,
) -> Result<ParsedCommandArgs, InvalidArgument> {
    let mut parsed = ParsedCommandArgs::default();
    let mut after_double_dash = false;
    let mut i = 0;

    while i < args.len() {
        let arg = args[i].as_ref();

        if after_double_dash {
            if !allow_positionals {
                return Err(InvalidArgument::new(format!("Unexpected argument: {arg}")));
            }
            parsed.positionals.push(arg.to_string());
            i += 1;
            continue;
        }

        if arg == "--" {
            after_double_dash = true;
            i += 1;
            continue;
        }

        if arg.starts_with("--") && arg.len() > 2 {
            let (raw_name, inline_value) = match arg.find('=') {
                Some(eq_idx) => (&arg[..eq_idx], Some(&arg[eq_idx + 1..])),
                None => (arg, None),
            };

            let (name, is_negated, option_opt) = if let Some(stripped) = raw_name.strip_prefix("--no-")
            {
                if let Some(exact) = options.get(&raw_name[2..]) {
                    (&raw_name[2..], false, Some(exact))
                } else {
                    (stripped, true, options.get(stripped))
                }
            } else {
                (&raw_name[2..], false, options.get(&raw_name[2..]))
            };

            let Some(option) = option_opt else {
                return Err(InvalidArgument::new(build_unknown_option_message(
                    raw_name, options,
                )));
            };

            if is_negated && (!option.negatable || option.option_type != OptionType::Boolean) {
                return Err(InvalidArgument::new(build_unknown_option_message(
                    raw_name, options,
                )));
            }

            if option.option_type == OptionType::Boolean {
                if inline_value.is_some() {
                    return Err(InvalidArgument::new(format!(
                        "The {raw_name} option does not take a value"
                    )));
                }
                parsed
                    .values
                    .insert(name.to_string(), ParsedOptionValue::Bool(!is_negated));
                i += 1;
                continue;
            }

            let value = if let Some(inline) = inline_value {
                inline.to_string()
            } else {
                let next = args.get(i + 1).map(AsRef::as_ref);
                // A value starting with a dash is likely the next option; the value was forgotten.
                match next {
                    Some(val) if !val.starts_with('-') => {
                        i += 1;
                        val.to_string()
                    }
                    _ => {
                        return Err(InvalidArgument::new(format!(
                            "Missing value for {raw_name}"
                        )));
                    }
                }
            };

            validate_choices(raw_name, option, &value)?;
            store_string_value(&mut parsed.values, name, option, value);
            i += 1;
            continue;
        }

        if arg.starts_with('-') && arg.len() > 1 {
            let short_cluster = &arg[1..];
            let mut char_indices = short_cluster.char_indices().peekable();
            while let Some((byte_idx, ch)) = char_indices.next() {
                let raw_name = format!("-{ch}");
                let Some((name, option)) = options.find_by_short(ch) else {
                    return Err(InvalidArgument::new(build_unknown_option_message(
                        &raw_name, options,
                    )));
                };

                if option.option_type == OptionType::Boolean {
                    parsed
                        .values
                        .insert(name.to_string(), ParsedOptionValue::Bool(true));
                    continue;
                }

                let rest = &short_cluster[byte_idx + ch.len_utf8()..];
                let value = if !rest.is_empty() {
                    rest.to_string()
                } else {
                    let next = args.get(i + 1).map(AsRef::as_ref);
                    match next {
                        Some(val) if !val.starts_with('-') => {
                            i += 1;
                            val.to_string()
                        }
                        _ => {
                            return Err(InvalidArgument::new(format!(
                                "Missing value for {raw_name}"
                            )));
                        }
                    }
                };

                validate_choices(&raw_name, option, &value)?;
                store_string_value(&mut parsed.values, name, option, value);
                break;
            }
            i += 1;
            continue;
        }

        if !allow_positionals {
            return Err(InvalidArgument::new(format!("Unexpected argument: {arg}")));
        }
        parsed.positionals.push(arg.to_string());
        i += 1;
    }

    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_options() -> CommandOptions {
        CommandOptions::new()
            .with("output", CommandOption::string("Output folder.").short('o'))
            .with(
                "source",
                CommandOption::string("Demo source.").choices(&["valve", "esl"]),
            )
            .with("force", CommandOption::boolean("Force."))
            .with(
                "show-x-ray",
                CommandOption::boolean("Show the X-Ray.").negatable(),
            )
            .with("exec", CommandOption::string("Command.").multiple())
    }

    fn get_error_message(args: &[&str], allow_positionals: bool) -> String {
        let err = parse_command_args(args, &test_options(), allow_positionals)
            .expect_err("Expected the args to be invalid");
        err.message
    }

    #[test]
    fn should_parse_options_and_positionals_in_any_order() {
        let parsed = parse_command_args(
            &["a.dem", "--force", "b.dem", "-o", "out", "--source=esl", "c.dem"],
            &test_options(),
            true,
        )
        .unwrap();

        assert_eq!(parsed.get_bool("force"), Some(true));
        assert_eq!(parsed.get_str("output"), Some("out"));
        assert_eq!(parsed.get_str("source"), Some("esl"));
        assert_eq!(parsed.positionals, vec!["a.dem", "b.dem", "c.dem"]);
    }

    #[test]
    fn should_set_negatable_options_to_false_with_no_prefix() {
        let parsed = parse_command_args(&["--no-show-x-ray"], &test_options(), false).unwrap();
        assert_eq!(parsed.get_bool("show-x-ray"), Some(false));
    }

    #[test]
    fn should_collect_values_of_repeated_multiple_options() {
        let parsed = parse_command_args(
            &["--exec", "100:quit", "--exec=50:status"],
            &test_options(),
            false,
        )
        .unwrap();

        assert_eq!(
            parsed.get_multi("exec"),
            Some(&["100:quit".to_string(), "50:status".to_string()][..])
        );
    }

    #[test]
    fn should_reject_multiple_options_without_value() {
        assert_eq!(
            get_error_message(&["--exec", "100:quit", "--exec"], true),
            "Missing value for --exec"
        );
    }

    #[test]
    fn should_reject_no_prefix_on_non_negatable_options() {
        assert_eq!(
            get_error_message(&["--no-force"], true),
            "Unknown option: --no-force"
        );
    }

    #[test]
    fn should_reject_unknown_options_and_suggest_closest_one() {
        assert_eq!(
            get_error_message(&["--outptu", "out"], true),
            "Unknown option: --outptu\nDid you mean --output?"
        );
        assert_eq!(
            get_error_message(&["--unknown"], true),
            "Unknown option: --unknown"
        );
        assert_eq!(get_error_message(&["-x"], true), "Unknown option: -x");
    }

    #[test]
    fn should_reject_string_options_without_value() {
        assert_eq!(
            get_error_message(&["--output"], true),
            "Missing value for --output"
        );
        assert_eq!(
            get_error_message(&["--output", "--force"], true),
            "Missing value for --output"
        );
        assert_eq!(get_error_message(&["-o"], true), "Missing value for -o");
    }

    #[test]
    fn should_accept_values_starting_with_dash_when_provided_inline() {
        let parsed = parse_command_args(&["--output=-folder"], &test_options(), false).unwrap();
        assert_eq!(parsed.get_str("output"), Some("-folder"));
    }

    #[test]
    fn should_reject_values_not_in_choices() {
        assert_eq!(
            get_error_message(&["--source", "faceit"], true),
            "Invalid value \"faceit\" for --source, allowed values: valve, esl"
        );
    }

    #[test]
    fn should_reject_boolean_options_with_value() {
        assert_eq!(
            get_error_message(&["--force=true"], true),
            "The --force option does not take a value"
        );
    }

    #[test]
    fn should_reject_positionals_when_not_allowed() {
        assert_eq!(
            get_error_message(&["a.dem"], false),
            "Unexpected argument: a.dem"
        );
    }
}
