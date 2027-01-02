// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/replace-filename-placeholders.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/replace-filename-placeholders.test.ts

//! Output video filename placeholder expansion and filesystem-safe sanitization.

use super::super::super::types::{EncoderSoftware, Game};
use chrono::{Local, NaiveDateTime};

/// Placeholder values used to expand output video filename templates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilenamePlaceholderValues {
    pub map_name: String,
    pub checksum: String,
    pub game: Game,
    pub encoder_software: EncoderSoftware,
    pub width: u32,
    pub height: u32,
    pub framerate: u32,
}

/// Expands all `{placeholder}` tokens using an explicit `now` timestamp and sanitizes invalid
/// filename characters (`< > : " \ / | ? *`) to `_`.
pub fn replace_filename_placeholders_at(
    file_name: &str,
    values: &FilenamePlaceholderValues,
    now: NaiveDateTime,
) -> String {
    if file_name.is_empty() {
        return "output".to_string();
    }

    let date_str = now.format("%Y-%m-%d").to_string();
    let time_str = now.format("%H-%M-%S").to_string();
    let resolution = format!("{}x{}", values.width, values.height);
    let framerate = values.framerate.to_string();

    let expanded = file_name
        .replace("{map}", &values.map_name)
        .replace("{checksum}", &values.checksum)
        .replace("{game}", values.game.as_str())
        .replace("{date}", &date_str)
        .replace("{time}", &time_str)
        .replace("{encoder}", values.encoder_software.as_str())
        .replace("{resolution}", &resolution)
        .replace("{framerate}", &framerate);

    let sanitized: String = expanded
        .chars()
        .map(|ch| match ch {
            '<' | '>' | ':' | '"' | '\\' | '/' | '|' | '?' | '*' => '_',
            other => other,
        })
        .collect();

    let trimmed = sanitized.trim();
    if trimmed.is_empty() {
        "output".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Expands all `{placeholder}` tokens using the local wall-clock time.
pub fn replace_filename_placeholders(
    file_name: &str,
    values: &FilenamePlaceholderValues,
) -> String {
    replace_filename_placeholders_at(file_name, values, Local::now().naive_local())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn mock_video() -> FilenamePlaceholderValues {
        FilenamePlaceholderValues {
            checksum: "abc123xyz".to_string(),
            map_name: "de_mirage".to_string(),
            game: Game::Cs2,
            encoder_software: EncoderSoftware::FFmpeg,
            framerate: 60,
            width: 1920,
            height: 1080,
        }
    }

    fn fixed_time(y: i32, m: u32, d: u32, hh: u32, mm: u32, ss: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(y, m, d)
            .unwrap()
            .and_hms_opt(hh, mm, ss)
            .unwrap()
    }

    #[test]
    fn returns_output_when_filename_is_empty() {
        assert_eq!(replace_filename_placeholders("", &mock_video()), "output");
    }

    #[test]
    fn returns_custom_filename_as_is_when_no_placeholders() {
        assert_eq!(
            replace_filename_placeholders("my_video", &mock_video()),
            "my_video"
        );
    }

    #[test]
    fn replaces_map_placeholder() {
        assert_eq!(
            replace_filename_placeholders("{map}", &mock_video()),
            "de_mirage"
        );
    }

    #[test]
    fn replaces_map_with_other_text() {
        assert_eq!(
            replace_filename_placeholders("{map}_kills", &mock_video()),
            "de_mirage_kills"
        );
    }

    #[test]
    fn replaces_multiple_placeholders() {
        assert_eq!(
            replace_filename_placeholders("{game}_{map}", &mock_video()),
            "CS2_de_mirage"
        );
    }

    #[test]
    fn replaces_resolution_and_framerate() {
        assert_eq!(
            replace_filename_placeholders("{resolution}_{framerate}fps", &mock_video()),
            "1920x1080_60fps"
        );
    }

    #[test]
    fn replaces_encoder() {
        assert_eq!(
            replace_filename_placeholders("{encoder}_output", &mock_video()),
            "FFmpeg_output"
        );
    }

    #[test]
    fn replaces_checksum() {
        assert_eq!(
            replace_filename_placeholders("{checksum}", &mock_video()),
            "abc123xyz"
        );
    }

    #[test]
    fn replaces_date_in_yyyy_mm_dd_format() {
        let now = fixed_time(2025, 3, 29, 12, 0, 0);
        assert_eq!(
            replace_filename_placeholders_at("{date}", &mock_video(), now),
            "2025-03-29"
        );
    }

    #[test]
    fn replaces_time_in_hh_mm_ss_format() {
        let now = fixed_time(2025, 3, 29, 14, 30, 45);
        assert_eq!(
            replace_filename_placeholders_at("{time}", &mock_video(), now),
            "14-30-45"
        );
    }

    #[test]
    fn replaces_multiple_placeholders_including_date_and_time() {
        let now = fixed_time(2025, 3, 29, 14, 30, 45);
        assert_eq!(
            replace_filename_placeholders_at("{map}_{date}_{time}", &mock_video(), now),
            "de_mirage_2025-03-29_14-30-45"
        );
    }

    #[test]
    fn returns_output_when_whitespace_only() {
        assert_eq!(
            replace_filename_placeholders("   ", &mock_video()),
            "output"
        );
    }

    #[test]
    fn sanitizes_invalid_filename_characters() {
        assert_eq!(
            replace_filename_placeholders("video<bad>chars", &mock_video()),
            "video_bad_chars"
        );
    }

    #[test]
    fn handles_all_placeholders_together() {
        let now = fixed_time(2025, 3, 29, 14, 30, 45);
        assert_eq!(
            replace_filename_placeholders_at(
                "{map}_{game}_{encoder}_{resolution}_{framerate}fps_{checksum}",
                &mock_video(),
                now
            ),
            "de_mirage_CS2_FFmpeg_1920x1080_60fps_abc123xyz"
        );
    }

    #[test]
    fn sanitizes_colon_character() {
        assert_eq!(
            replace_filename_placeholders("clip:{map}", &mock_video()),
            "clip_de_mirage"
        );
    }
}
