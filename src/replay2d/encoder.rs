//! External FFmpeg raw RGBA pipe encoder for `radar_pip.mp4` (ADR-3, Trap T-57).
//!
//! Uses FFmpeg strictly as an external subprocess (GPL-3.0 firewall, ADR-7 rule 3)
//! with the exact BT.709 color conversion and tagging filter required by FilmCraft.

use crate::error::{AppError, AppResult};
use crate::media_tools::ffmpeg_program;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Exact ADR-3 / Trap T-57 BT.709 color filter so FFmpeg 9.0 does not silently
/// encode raw RGBA with BT.601 matrices and leave the MP4 unlabeled.
pub const BT709_VIDEO_FILTER: &str = "scale=out_color_matrix=bt709:out_range=tv,setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709:range=tv";

/// Returns the scoped or PATH-resolved FFmpeg executable.
pub fn default_ffmpeg_path() -> PathBuf {
    ffmpeg_program()
}

/// Builds FFmpeg CLI arguments for encoding raw RGBA frames from `pipe:0` into
/// a BT.709 H.264 MP4 matching ADR-3 (`dsEdit1080p60` parameters).
pub fn build_ffmpeg_args(width: u32, height: u32, fps: u32, output_path: &Path) -> Vec<OsString> {
    vec![
        OsString::from("-n"),
        OsString::from("-loglevel"),
        OsString::from("error"),
        OsString::from("-f"),
        OsString::from("rawvideo"),
        OsString::from("-pixel_format"),
        OsString::from("rgba"),
        OsString::from("-video_size"),
        OsString::from(format!("{width}x{height}")),
        OsString::from("-framerate"),
        OsString::from(fps.to_string()),
        OsString::from("-i"),
        OsString::from("pipe:0"),
        OsString::from("-vf"),
        OsString::from(BT709_VIDEO_FILTER),
        OsString::from("-c:v"),
        OsString::from("libx264"),
        OsString::from("-pix_fmt"),
        OsString::from("yuv420p"),
        OsString::from("-preset"),
        OsString::from("veryfast"),
        OsString::from("-crf"),
        OsString::from("16"),
        OsString::from("-g"),
        OsString::from("30"),
        OsString::from("-bf"),
        OsString::from("0"),
        OsString::from("-movflags"),
        OsString::from("+faststart"),
        output_path.as_os_str().to_os_string(),
    ]
}

/// Encodes a sequence of raw RGBA frames (`width * height * 4` bytes each) into
/// `output_path` using external `ffmpeg_path`. Returns the encoded frame count.
pub fn encode_rgba_frames<I, B>(
    ffmpeg_path: &Path,
    output_path: &Path,
    width: u32,
    height: u32,
    fps: u32,
    frames: I,
) -> AppResult<u64>
where
    I: IntoIterator<Item = AppResult<B>>,
    B: AsRef<[u8]>,
{
    if width == 0 || height == 0 || fps == 0 {
        return Err(AppError::Invalid(
            "video width, height, and fps must be positive".into(),
        ));
    }
    let expected_bytes = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| AppError::Invalid("frame byte size overflows".into()))?;

    if let Some(parent) = output_path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let args = build_ffmpeg_args(width, height, fps, output_path);
    let mut child = Command::new(ffmpeg_path)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| {
            AppError::Render(format!(
                "failed to launch ffmpeg {}: {err}",
                ffmpeg_path.display()
            ))
        })?;

    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| AppError::Render("failed to open ffmpeg stdin pipe".into()))?;
    // Drain diagnostics while feeding raw frames. A full stderr pipe can
    // otherwise block FFmpeg and leave the entire radar queue waiting.
    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| AppError::Render("failed to open ffmpeg diagnostics".into()))?;
    let diagnostics = std::thread::Builder::new()
        .name("radar-ffmpeg".into())
        .spawn(move || {
            let mut tail = Vec::new();
            let mut chunk = [0u8; 8192];
            while let Ok(n) = stderr.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                tail.extend_from_slice(&chunk[..n]);
                if tail.len() > 32768 {
                    tail.drain(..tail.len() - 32768);
                }
            }
            tail
        });
    let diagnostics = match diagnostics {
        Ok(reader) => reader,
        Err(error) => {
            drop(stdin);
            let _ = child.wait();
            return Err(error.into());
        }
    };

    let mut frame_count = 0_u64;
    let mut write_err: Option<AppError> = None;

    for frame_result in frames {
        let frame = match frame_result {
            Ok(bytes) => bytes,
            Err(err) => {
                write_err = Some(err);
                break;
            }
        };
        let frame = frame.as_ref();
        if frame.len() != expected_bytes {
            write_err = Some(AppError::Invalid(format!(
                "RGBA frame {frame_count} has {} bytes, expected {expected_bytes}",
                frame.len()
            )));
            break;
        }
        if let Err(err) = stdin.write_all(frame) {
            write_err = Some(AppError::Render(format!(
                "failed piping frame {frame_count} to ffmpeg: {err}"
            )));
            break;
        }
        frame_count += 1;
    }

    // Close stdin so ffmpeg flushes and exits.
    drop(stdin);

    let status = child.wait()?;
    let stderr_buf = diagnostics
        .join()
        .map_err(|_| AppError::Render("ffmpeg diagnostics reader stopped".into()))?;

    if let Some(err) = write_err {
        return Err(err);
    }
    if !status.success() {
        let stderr_text = String::from_utf8_lossy(&stderr_buf);
        let tail = stderr_text
            .lines()
            .rev()
            .take(5)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join(" | ");
        return Err(AppError::Render(format!(
            "ffmpeg exited with {status} while encoding {}: {tail}",
            output_path.display()
        )));
    }
    if frame_count == 0 {
        return Err(AppError::Invalid(
            "cannot encode radar_pip.mp4 with zero frames".into(),
        ));
    }

    Ok(frame_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffmpeg_args_contain_exact_adr3_bt709_filter_and_codec_flags() {
        let args: Vec<String> = build_ffmpeg_args(512, 512, 60, Path::new("radar_pip.mp4"))
            .into_iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();

        let expected_pairs = [
            ("-f", "rawvideo"),
            ("-pixel_format", "rgba"),
            ("-video_size", "512x512"),
            ("-framerate", "60"),
            ("-i", "pipe:0"),
            ("-vf", BT709_VIDEO_FILTER),
            ("-c:v", "libx264"),
            ("-pix_fmt", "yuv420p"),
            ("-preset", "veryfast"),
            ("-crf", "16"),
            ("-g", "30"),
            ("-bf", "0"),
        ];
        for (flag, value) in expected_pairs {
            let idx = args
                .iter()
                .position(|a| a == flag)
                .unwrap_or_else(|| panic!("missing flag {flag}"));
            assert_eq!(args.get(idx + 1).map(String::as_str), Some(value));
        }
        assert_eq!(args.last().map(String::as_str), Some("radar_pip.mp4"));
    }
}
