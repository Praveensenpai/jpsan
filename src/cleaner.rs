use crate::probe::AnalysisResult;
use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct CleanOptions {
    pub keep_jp_subs: bool,
    pub strip_all_subs: bool,
    pub keep_all_jp_audio: bool,
    pub strip_chapters: bool,
    pub in_place: bool,
    pub dry_run: bool,
}

#[derive(Debug, Clone)]
pub struct CleanReport {
    pub input_path: PathBuf,
    pub output_path: PathBuf,
    pub original_size: u64,
    pub new_size: u64,
    pub duration_secs: f64,
    pub video_codec: String,
    pub audio_codec: String,
    pub foreign_audio_dropped: usize,
    pub foreign_subs_dropped: usize,
    pub jp_subs_kept: usize,
    pub attachments_dropped: usize,
    pub dry_run: bool,
    pub skipped: bool,
    pub renamed_only: bool,
}

fn build_report(
    input: &Path,
    target_output: &Path,
    analysis: &AnalysisResult,
    video_codec: String,
    audio_codec: String,
    jp_subs_kept: usize,
    dry_run: bool,
) -> CleanReport {
    CleanReport {
        input_path: input.to_path_buf(),
        output_path: target_output.to_path_buf(),
        original_size: analysis.original_file_size,
        new_size: analysis.original_file_size,
        duration_secs: 0.0,
        video_codec,
        audio_codec,
        foreign_audio_dropped: 0,
        foreign_subs_dropped: 0,
        jp_subs_kept,
        attachments_dropped: 0,
        dry_run,
        skipped: false,
        renamed_only: false,
    }
}

fn rename_or_copy_file(input: &Path, target_output: &Path, in_place: bool) -> Result<()> {
    if let Some(parent) = target_output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if in_place {
        std::fs::rename(input, target_output)
            .or_else(|_| {
                std::fs::copy(input, target_output)?;
                std::fs::remove_file(input)
            })
            .with_context(|| {
                format!(
                    "Failed to rename {} to {}",
                    input.display(),
                    target_output.display()
                )
            })?;
    } else {
        std::fs::copy(input, target_output).with_context(|| {
            format!(
                "Failed to copy {} to {}",
                input.display(),
                target_output.display()
            )
        })?;
    }
    Ok(())
}

fn build_ffmpeg_cmd(
    input: &Path,
    analysis: &AnalysisResult,
    video_index: usize,
    jp_subs_to_keep: usize,
    options: &CleanOptions,
    tmp_output: &Path,
) -> Command {
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-y", "-v", "error", "-nostats", "-i"])
        .arg(input)
        .args(["-map", &format!("0:{video_index}")]);
    if options.keep_all_jp_audio {
        for audio in &analysis.jp_audio_streams {
            cmd.args(["-map", &format!("0:{}", audio.index)]);
        }
    } else {
        cmd.args(["-map", &format!("0:{}", analysis.jp_audio_streams[0].index)]);
    }
    cmd.args([
        "-metadata:s:a:0",
        "language=jpn",
        "-disposition:a:0",
        "default",
    ]);
    if jp_subs_to_keep > 0 {
        for sub in &analysis.jp_subtitle_streams {
            cmd.args(["-map", &format!("0:{}", sub.index)]);
        }
        cmd.args([
            "-metadata:s:s:0",
            "language=jpn",
            "-disposition:s:0",
            "default",
        ]);
    } else {
        cmd.arg("-sn");
    }
    let ch = if options.strip_chapters { "-1" } else { "0" };
    cmd.args([
        "-dn",
        "-map_metadata",
        "-1",
        "-map_chapters",
        ch,
        "-c",
        "copy",
    ])
    .arg(tmp_output);
    cmd
}

fn run_ffmpeg_remux(
    input: &Path,
    target_output: &Path,
    analysis: &AnalysisResult,
    video_index: usize,
    jp_subs_to_keep: usize,
    options: &CleanOptions,
) -> Result<(u64, f64)> {
    let start_time = Instant::now();
    if let Some(parent) = target_output.parent() {
        std::fs::create_dir_all(parent).with_context(|| {
            format!(
                "Failed to create destination directory {}",
                parent.display()
            )
        })?;
    }
    let tmp_name = target_output
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "out.mkv".to_string());
    let tmp_output = target_output.parent().map_or_else(
        || PathBuf::from(format!(".tmp_{}.mkv", std::process::id())),
        |p| p.join(format!(".tmp_{}_{tmp_name}", std::process::id())),
    );
    let output = build_ffmpeg_cmd(
        input,
        analysis,
        video_index,
        jp_subs_to_keep,
        options,
        &tmp_output,
    )
    .output()
    .with_context(|| format!("Failed to execute ffmpeg for {}", input.display()))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let _ = std::fs::remove_file(&tmp_output);
        anyhow::bail!("ffmpeg error while processing {}: {err}", input.display());
    }
    let new_size = std::fs::metadata(&tmp_output).map(|m| m.len()).unwrap_or(0);
    if new_size == 0 {
        let _ = std::fs::remove_file(&tmp_output);
        anyhow::bail!(
            "ffmpeg generated an empty output file for {}",
            input.display()
        );
    }
    rename_or_copy_file(&tmp_output, target_output, true)?;
    if options.in_place && input != target_output {
        let _ = std::fs::remove_file(input);
    }
    Ok((new_size, start_time.elapsed().as_secs_f64()))
}

fn needs_cleaning(analysis: &AnalysisResult, options: &CleanOptions) -> bool {
    !analysis.foreign_audio_streams.is_empty()
        || !analysis.foreign_subtitle_streams.is_empty()
        || !analysis.attachment_streams.is_empty()
        || (options.strip_all_subs && !analysis.jp_subtitle_streams.is_empty())
}

fn init_report(
    input: &Path,
    target_output: &Path,
    analysis: &AnalysisResult,
    video_codec: Option<&str>,
    jp_subs: usize,
    dry_run: bool,
) -> CleanReport {
    let vc = video_codec.unwrap_or("unknown").to_string();
    let ac = analysis.jp_audio_streams[0]
        .codec_name
        .clone()
        .unwrap_or_else(|| "unknown".into());
    build_report(input, target_output, analysis, vc, ac, jp_subs, dry_run)
}

pub fn clean_video(
    input: &Path,
    target_output: &Path,
    analysis: &AnalysisResult,
    options: &CleanOptions,
) -> Result<CleanReport> {
    let video_stream = analysis
        .video_stream
        .as_ref()
        .context("No video stream found in input file")?;
    if analysis.jp_audio_streams.is_empty() {
        anyhow::bail!(
            "No Japanese (or fallback) audio stream found in {}",
            input.display()
        );
    }
    let jp_subs = if options.strip_all_subs || !options.keep_jp_subs {
        0
    } else {
        analysis.jp_subtitle_streams.len()
    };
    let mut report = init_report(
        input,
        target_output,
        analysis,
        video_stream.codec_name.as_deref(),
        jp_subs,
        options.dry_run,
    );
    let dirty = needs_cleaning(analysis, options);
    if !dirty && input == target_output {
        report.skipped = true;
        return Ok(report);
    }
    if !dirty {
        let start = Instant::now();
        if !options.dry_run {
            rename_or_copy_file(input, target_output, options.in_place)?;
        }
        report.duration_secs = start.elapsed().as_secs_f64();
        report.renamed_only = true;
        return Ok(report);
    }
    report.foreign_audio_dropped = analysis.foreign_audio_streams.len();
    report.foreign_subs_dropped = analysis.foreign_subtitle_streams.len();
    report.attachments_dropped = analysis.attachment_streams.len();
    if !options.dry_run {
        let (sz, dur) = run_ffmpeg_remux(
            input,
            target_output,
            analysis,
            video_stream.index,
            jp_subs,
            options,
        )?;
        report.new_size = sz;
        report.duration_secs = dur;
    }
    Ok(report)
}
