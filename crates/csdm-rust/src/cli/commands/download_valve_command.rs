// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/commands/download-valve-command.ts

use crate::cli::commands::command::OptionParseOutcome;
use crate::cli::commands::download_base_command::DownloadBase;
use crate::cli::errors::{CliError, InvalidArgument};
use crate::cli::exit_code::ExitCode;
use crate::cli::help_formatter::{CommandExample, CommandHelp, HelpRow};
use crate::cli::output::Output;
use crate::cli::parse_command_args::CommandOptions;
use serde::{Deserialize, Serialize};
use std::path::Path;

const SHARECODE_DICTIONARY: &str = "ABCDEFGHJKLMNOPQRSTUVWXYZabcdefhijkmnopqrstuvwxyz23456789";
const SHARECODE_BASE: u32 = 57;

/// Decoded CS:GO / CS2 match share code fields (mirrors `csgo-sharecode`'s `MatchInformation`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecodedShareCode {
    pub match_id: u64,
    pub reservation_id: u64,
    pub tv_port: u16,
}

/// Validates and decodes a Valve match share code (`CSGO-XXXXX-XXXXX-XXXXX-XXXXX-XXXXX`)
/// using the exact base-57 dictionary and byte layout of `csgo-sharecode`.
pub fn decode_match_share_code(share_code: &str) -> Result<DecodedShareCode, InvalidArgument> {
    let Some(mut rest) = share_code.strip_prefix("CSGO") else {
        return Err(InvalidArgument::new(format!(
            "Invalid share code: {share_code}"
        )));
    };

    let mut chars = String::with_capacity(25);
    for _ in 0..5 {
        if let Some(after_dash) = rest.strip_prefix('-') {
            rest = after_dash;
        }
        if rest.len() < 5 {
            return Err(InvalidArgument::new(format!(
                "Invalid share code: {share_code}"
            )));
        }
        let (group, tail) = rest.split_at(5);
        if !group.chars().all(|c| SHARECODE_DICTIONARY.contains(c)) {
            return Err(InvalidArgument::new(format!(
                "Invalid share code: {share_code}"
            )));
        }
        chars.push_str(group);
        rest = tail;
    }

    if !rest.is_empty() {
        return Err(InvalidArgument::new(format!(
            "Invalid share code: {share_code}"
        )));
    }

    let mut bytes = [0u8; 18];
    for ch in chars.chars().rev() {
        let digit = SHARECODE_DICTIONARY
            .find(ch)
            .ok_or_else(|| InvalidArgument::new(format!("Invalid share code: {share_code}")))?
            as u32;
        let mut carry = digit;
        for byte in bytes.iter_mut().rev() {
            let acc = (*byte as u32) * SHARECODE_BASE + carry;
            *byte = (acc & 0xff) as u8;
            carry = acc >> 8;
        }
    }

    let match_id = u64::from_le_bytes(bytes[0..8].try_into().unwrap());
    let reservation_id = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
    let tv_port = u16::from_le_bytes(bytes[16..18].try_into().unwrap());

    Ok(DecodedShareCode {
        match_id,
        reservation_id,
        tv_port,
    })
}

/// Encodes match coordinates back into a canonical `CSGO-XXXXX-XXXXX-XXXXX-XXXXX-XXXXX` share code.
pub fn encode_match_share_code(info: DecodedShareCode) -> String {
    let mut bytes = [0u8; 18];
    bytes[0..8].copy_from_slice(&info.match_id.to_le_bytes());
    bytes[8..16].copy_from_slice(&info.reservation_id.to_le_bytes());
    bytes[16..18].copy_from_slice(&info.tv_port.to_le_bytes());

    let dict_bytes = SHARECODE_DICTIONARY.as_bytes();
    let mut chars = String::with_capacity(25);
    for _ in 0..25 {
        let mut rem: u32 = 0;
        for byte in bytes.iter_mut() {
            let acc = (rem << 8) | (*byte as u32);
            *byte = (acc / SHARECODE_BASE) as u8;
            rem = acc % SHARECODE_BASE;
        }
        chars.push(dict_bytes[rem as usize] as char);
    }

    format!(
        "CSGO-{}-{}-{}-{}-{}",
        &chars[0..5],
        &chars[5..10],
        &chars[10..15],
        &chars[15..20],
        &chars[20..25]
    )
}

/// Builds the Valve demo filename stem `match730_<reservationId>_<tvPort>_<serverIp>` (padded).
pub fn build_valve_match_name(reservation_id: u64, tv_port: u32, server_ip: u32) -> String {
    format!("match730_{reservation_id:021}_{tv_port:010}_{server_ip}")
}

/// Port of `DownloadValveCommand` (`src/cli/commands/download-valve-command.ts`).
#[derive(Debug, Clone)]
pub struct DownloadValveCommand {
    pub download: DownloadBase,
    pub share_codes: Vec<String>,
}

impl DownloadValveCommand {
    pub const NAME: &'static str = "dl-valve";
    pub const DESCRIPTION: &'static str =
        "Download the last MM demos of the current Steam account or from share codes.";

    pub fn new(args: Vec<String>) -> Self {
        Self {
            download: DownloadBase::new(args),
            share_codes: Vec::new(),
        }
    }

    pub fn options() -> CommandOptions {
        DownloadBase::download_options()
    }

    pub fn format_help(&self) -> String {
        let f = &self.download.base.help_formatter;
        self.download.base.format_command_help(&CommandHelp {
            name: Self::NAME.to_string(),
            description: Self::DESCRIPTION.to_string(),
            usages: vec!["[share-codes...] [options]".to_string()],
            notes: vec![],
            arguments: vec![HelpRow::new(
                "[share-codes...]",
                "Share codes of the matches to download, the last MM matches of the current Steam account by default.",
            )],
            sub_commands: vec![],
            options: Self::options(),
            examples: vec![
                CommandExample::new(
                    "Download the last MM demos of the current Steam account",
                    "",
                ),
                CommandExample::new(
                    "Download demos from share codes",
                    "CSGO-XXXXX-XXXXX-XXXXX-XXXXX-XXXXX CSGO-XXXXX-XXXXX-XXXXX-XXXXX-XXXXX",
                ),
                CommandExample::new(
                    "Download demos in a specific folder",
                    format!("--output {}", f.format_example_path(&["Downloads"])),
                ),
            ],
        })
    }

    pub fn print_help(&self, output: &mut Output) {
        output.print(&self.format_help());
    }

    pub fn parse_args(&mut self, output: &mut Output) -> Result<Option<ExitCode>, CliError> {
        let parsed = match self
            .download
            .base
            .parse_options(&Self::options(), true, output)?
        {
            OptionParseOutcome::HelpRequested => {
                self.print_help(output);
                return Ok(Some(ExitCode::Success));
            }
            OptionParseOutcome::Parsed(p) => p,
        };
        self.download.parse_download_options(&parsed, output);
        for share_code in &parsed.positionals {
            decode_match_share_code(share_code)?;
            self.share_codes.push(share_code.clone());
        }
        Ok(None)
    }

    pub fn boiler_args_for_share_code(share_code: &str) -> Result<Vec<String>, InvalidArgument> {
        let decoded = decode_match_share_code(share_code)?;
        Ok(vec![
            decoded.match_id.to_string(),
            decoded.reservation_id.to_string(),
            decoded.tv_port.to_string(),
        ])
    }

    pub fn demo_path_for_name(&self, demo_name: &str) -> String {
        Path::new(&self.download.output_folder_path)
            .join(format!("{demo_name}.dem"))
            .to_string_lossy()
            .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_code_encode_decode_round_trips() {
        let info = DecodedShareCode {
            match_id: 3_482_918_472_918_472_910,
            reservation_id: 9_123_456_789_012_345_678,
            tv_port: 27015,
        };
        let encoded = encode_match_share_code(info);
        assert!(encoded.starts_with("CSGO-"));
        assert_eq!(decode_match_share_code(&encoded).unwrap(), info);
    }

    #[test]
    fn parses_valid_share_codes_and_rejects_invalid_ones() {
        let valid = encode_match_share_code(DecodedShareCode {
            match_id: 123456,
            reservation_id: 789012,
            tv_port: 27020,
        });
        let mut cmd = DownloadValveCommand::new(vec![valid.clone(), "--json".into()]);
        let mut out = Output::buffered(false, 80);
        assert_eq!(cmd.parse_args(&mut out).unwrap(), None);
        assert_eq!(cmd.share_codes, vec![valid]);
        assert!(cmd.download.is_json_output);

        let mut bad_cmd = DownloadValveCommand::new(vec!["NOT-A-SHARECODE".into()]);
        let err = bad_cmd.parse_args(&mut out).unwrap_err();
        assert_eq!(err.to_string(), "Invalid share code: NOT-A-SHARECODE");
    }
}
