//! Ported CLI commands from `src/cli/commands/` (13 TypeScript files).

pub mod analyze_command;
pub mod command;
pub mod download_5eplay_command;
pub mod download_base_command;
pub mod download_faceit_command;
pub mod download_renown_command;
pub mod download_valve_command;
pub mod export_command;
pub mod help_command;
pub mod json_command;
pub mod video_command;
pub mod watch_command;
pub mod xlsx_command;

pub use analyze_command::AnalyzeCommand;
pub use command::{CommandBase, OptionParseOutcome};
pub use download_5eplay_command::Download5EPlayCommand;
pub use download_base_command::DownloadBase;
pub use download_faceit_command::DownloadFaceitCommand;
pub use download_renown_command::DownloadRenownCommand;
pub use download_valve_command::{
    build_valve_match_name, decode_match_share_code, encode_match_share_code, DecodedShareCode,
    DownloadValveCommand,
};
pub use export_command::{DemoToExport, ExportBase};
pub use help_command::HelpCommand;
pub use json_command::JsonCommand;
pub use video_command::{
    strip_jsonc_comments, QueueSubCommand, VideoCommand, VideoCommandConfig, VideoMode,
    VideoParsedAction,
};
pub use watch_command::{WatchCommand, WatchParseOutcome};
pub use xlsx_command::{XlsxCommand, XlsxExportJob};
