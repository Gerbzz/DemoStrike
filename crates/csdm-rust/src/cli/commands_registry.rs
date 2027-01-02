// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands.ts

use crate::cli::commands::{
    AnalyzeCommand, Download5EPlayCommand, DownloadFaceitCommand, DownloadRenownCommand,
    DownloadValveCommand, HelpCommand, JsonCommand, VideoCommand, WatchCommand, XlsxCommand,
};
use crate::cli::help_formatter::HelpFormatter;

/// All registered top-level CLI commands in upstream `src/cli/commands.ts` order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CliCommandKind {
    Analyze,
    DownloadFaceit,
    DownloadValve,
    DownloadRenown,
    Download5EPlay,
    Help,
    Json,
    Xlsx,
    Video,
    Watch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandDescriptor {
    pub kind: CliCommandKind,
    pub name: &'static str,
    pub description: &'static str,
}

/// Ordered registry matching `export const commands = { ... }` in `src/cli/commands.ts`.
pub const REGISTERED_COMMANDS: &[CommandDescriptor] = &[
    CommandDescriptor {
        kind: CliCommandKind::Analyze,
        name: AnalyzeCommand::NAME,
        description: AnalyzeCommand::DESCRIPTION,
    },
    CommandDescriptor {
        kind: CliCommandKind::DownloadFaceit,
        name: DownloadFaceitCommand::NAME,
        description: DownloadFaceitCommand::DESCRIPTION,
    },
    CommandDescriptor {
        kind: CliCommandKind::DownloadValve,
        name: DownloadValveCommand::NAME,
        description: DownloadValveCommand::DESCRIPTION,
    },
    CommandDescriptor {
        kind: CliCommandKind::DownloadRenown,
        name: DownloadRenownCommand::NAME,
        description: DownloadRenownCommand::DESCRIPTION,
    },
    CommandDescriptor {
        kind: CliCommandKind::Download5EPlay,
        name: Download5EPlayCommand::NAME,
        description: Download5EPlayCommand::DESCRIPTION,
    },
    CommandDescriptor {
        kind: CliCommandKind::Help,
        name: HelpCommand::NAME,
        description: HelpCommand::DESCRIPTION,
    },
    CommandDescriptor {
        kind: CliCommandKind::Json,
        name: JsonCommand::NAME,
        description: JsonCommand::DESCRIPTION,
    },
    CommandDescriptor {
        kind: CliCommandKind::Xlsx,
        name: XlsxCommand::NAME,
        description: XlsxCommand::DESCRIPTION,
    },
    CommandDescriptor {
        kind: CliCommandKind::Video,
        name: VideoCommand::NAME,
        description: VideoCommand::DESCRIPTION,
    },
    CommandDescriptor {
        kind: CliCommandKind::Watch,
        name: WatchCommand::NAME,
        description: WatchCommand::DESCRIPTION,
    },
];

pub fn command_names() -> Vec<&'static str> {
    REGISTERED_COMMANDS.iter().map(|c| c.name).collect()
}

pub fn find_command(name: &str) -> Option<&'static CommandDescriptor> {
    REGISTERED_COMMANDS.iter().find(|c| c.name == name)
}

pub fn format_command_help_by_name(name: &str, formatter: &HelpFormatter) -> Option<String> {
    let desc = find_command(name)?;
    Some(format_command_help_by_kind(desc.kind, formatter))
}

pub fn format_command_help_by_kind(kind: CliCommandKind, formatter: &HelpFormatter) -> String {
    match kind {
        CliCommandKind::Analyze => {
            let mut cmd = AnalyzeCommand::new(vec![]);
            cmd.base.help_formatter = formatter.clone();
            cmd.format_help()
        }
        CliCommandKind::DownloadFaceit => {
            let mut cmd = DownloadFaceitCommand::new(vec![]);
            cmd.download.base.help_formatter = formatter.clone();
            cmd.format_help()
        }
        CliCommandKind::DownloadValve => {
            let mut cmd = DownloadValveCommand::new(vec![]);
            cmd.download.base.help_formatter = formatter.clone();
            cmd.format_help()
        }
        CliCommandKind::DownloadRenown => {
            let mut cmd = DownloadRenownCommand::new(vec![]);
            cmd.download.base.help_formatter = formatter.clone();
            cmd.format_help()
        }
        CliCommandKind::Download5EPlay => {
            let mut cmd = Download5EPlayCommand::new(vec![]);
            cmd.download.base.help_formatter = formatter.clone();
            cmd.format_help()
        }
        CliCommandKind::Help => {
            let mut cmd = HelpCommand::new(vec![]);
            cmd.base.help_formatter = formatter.clone();
            cmd.format_help()
        }
        CliCommandKind::Json => {
            let mut cmd = JsonCommand::new(vec![]);
            cmd.export.base.help_formatter = formatter.clone();
            cmd.format_help()
        }
        CliCommandKind::Xlsx => {
            let mut cmd = XlsxCommand::new(vec![]);
            cmd.export.base.help_formatter = formatter.clone();
            cmd.format_help()
        }
        CliCommandKind::Video => {
            let mut cmd = VideoCommand::new(vec![]);
            cmd.base.help_formatter = formatter.clone();
            cmd.format_help()
        }
        CliCommandKind::Watch => {
            let mut cmd = WatchCommand::new(vec![]);
            cmd.base.help_formatter = formatter.clone();
            cmd.format_help()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_all_ten_upstream_commands_in_order() {
        assert_eq!(
            command_names(),
            vec![
                "analyze",
                "dl-faceit",
                "dl-valve",
                "dl-renown",
                "dl-5eplay",
                "help",
                "json",
                "xlsx",
                "video",
                "watch",
            ]
        );
    }
}
