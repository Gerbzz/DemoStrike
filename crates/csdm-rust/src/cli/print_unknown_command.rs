// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/print-unknown-command.ts

use crate::cli::commands_registry::command_names;
use crate::cli::find_similar_name::find_similar_name;
use crate::cli::output::Output;

/// Prints an unknown command error with a typo suggestion (when Levenshtein distance <= 2)
/// followed by the usage hint.
pub fn print_unknown_command(command_name: &str, output: &mut Output) {
    let mut lines = vec![format!("Unknown command: {command_name}")];
    let names = command_names();
    if let Some(similar) = find_similar_name(command_name, &names) {
        lines.push(format!("Did you mean \"csdm {similar}\"?"));
    }
    output.error(&lines.join("\n"));
    output.hint("Run \"csdm help\" for usage.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prints_suggestion_for_close_typo_and_omits_for_distant_name() {
        let mut out = Output::buffered(false, 80);
        print_unknown_command("vidoe", &mut out);
        assert_eq!(
            out.stderr_buffer().unwrap(),
            "Unknown command: vidoe\nDid you mean \"csdm video\"?\nRun \"csdm help\" for usage.\n"
        );

        let mut out2 = Output::buffered(false, 80);
        print_unknown_command("foobar", &mut out2);
        assert_eq!(
            out2.stderr_buffer().unwrap(),
            "Unknown command: foobar\nRun \"csdm help\" for usage.\n"
        );
    }
}
