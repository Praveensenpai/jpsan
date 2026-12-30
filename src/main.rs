mod cleaner;
mod cli;
mod namer;
mod probe;

use anyhow::Result;
use clap::Parser;
use cleaner::{clean_video, CleanOptions, CleanReport};
use cli::Cli;
use console::{style, Emoji};
use namer::get_output_path;
use probe::probe_file;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;
use walkdir::WalkDir;

static CHERRY_BLOSSOM: Emoji<'_, '_> = Emoji("🌸 ", "");
static CLEAN_ICON: Emoji<'_, '_> = Emoji("✨ ", "");
static SPARKLE: Emoji<'_, '_> = Emoji("⛩️  ", "");

fn check_dependencies() -> Result<()> {
    if Command::new("ffprobe").arg("-version").output().is_err() {
        anyhow::bail!("'ffprobe' was not found in PATH. Please install ffmpeg.");
    }
    if Command::new("ffmpeg").arg("-version").output().is_err() {
        anyhow::bail!("'ffmpeg' was not found in PATH. Please install ffmpeg.");
    }
    Ok(())
}

fn is_video_file(path: &Path) -> bool {
    // Ignore hidden files and temporary files
    if let Some(file_name) = path.file_name() {
        let name = file_name.to_string_lossy();
        if name.starts_with('.') {
            return false;
        }
    }

    if let Some(ext) = path.extension() {
        let e = ext.to_string_lossy().to_lowercase();
        matches!(e.as_str(), "mkv" | "mp4" | "webm" | "avi" | "m4v" | "mov")
    } else {
        false
    }
}

fn collect_video_files(input_path: &Path) -> Vec<PathBuf> {
    if input_path.is_file() {
        if is_video_file(input_path) {
            vec![input_path.to_path_buf()]
        } else {
            vec![]
        }
    } else if input_path.is_dir() {
        let mut files: Vec<PathBuf> = WalkDir::new(input_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file() && is_video_file(e.path()))
            .map(|e| e.into_path())
            .collect();
        files.sort();
        files
    } else {
        vec![]
    }
}

fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.2} KB", b / KB)
    } else {
        format!("{} B", bytes)
    }
}

fn print_report_actions(report: &CleanReport) {
    let mut actions = Vec::new();
    if report.foreign_audio_dropped > 0 {
        actions.push(format!(
            "Dropped {} foreign audio dub(s)",
            report.foreign_audio_dropped
        ));
    }
    if report.foreign_subs_dropped > 0 {
        actions.push(format!(
            "Stripped {} foreign subtitle(s)",
            report.foreign_subs_dropped
        ));
    }
    if report.jp_subs_kept > 0 {
        actions.push(format!("Preserved {} Japanese sub(s)", report.jp_subs_kept));
    } else {
        actions.push("0 sub tracks (Raw video)".to_string());
    }
    if report.attachments_dropped > 0 {
        actions.push(format!(
            "Purged {} font attachment(s)",
            report.attachments_dropped
        ));
    }
    for action in actions {
        println!("       {} {}", style("✔").green(), style(action).dim());
    }
}

fn print_size_line(report: &CleanReport) {
    if report.dry_run {
        return;
    }
    let size_diff = if report.original_size > report.new_size {
        format!(
            " (Saved {})",
            style(format_bytes(report.original_size - report.new_size))
                .green()
                .bold()
        )
    } else {
        String::new()
    };
    println!(
        "       {} Size: {} ➔ {}{} | Elapsed: {:.2}s",
        style("•").magenta(),
        format_bytes(report.original_size),
        style(format_bytes(report.new_size)).bold(),
        size_diff,
        report.duration_secs
    );
}

fn print_report(idx: usize, total: usize, report: &CleanReport, quiet: bool) {
    if quiet {
        return;
    }
    let orig = report
        .input_path
        .file_name()
        .map(|n| n.to_string_lossy())
        .unwrap_or_default();
    let target = report
        .output_path
        .file_name()
        .map(|n| n.to_string_lossy())
        .unwrap_or_default();
    println!(
        "\n{} {}",
        style(format!("[{idx}/{total}]")).magenta().bold(),
        style(format!("▶ {orig}")).bold().cyan()
    );
    if report.skipped {
        println!(
            "       {} Already clean & immersion-ready (Skipped)",
            style("✔").green().bold()
        );
        return;
    }
    if orig != target {
        println!(
            "       {} {}",
            style("↳ Clean name:").dim(),
            style(&target).green().bold()
        );
    }
    if report.renamed_only {
        println!(
            "       {} Streams already clean — renamed to clean filename",
            style("✔").green()
        );
        return;
    }
    println!(
        "       {} Video: [{}] | Audio: [JP {}]",
        style("•").magenta(),
        style(&report.video_codec).yellow(),
        style(&report.audio_codec).yellow()
    );
    print_report_actions(report);
    print_size_line(report);
}

#[derive(Default)]
struct RunSummary {
    orig_bytes: u64,
    new_bytes: u64,
    cleaned: usize,
    skipped: usize,
    failed: usize,
}

fn process_file(
    idx: usize,
    total: usize,
    file: &std::path::Path,
    cli: &Cli,
    opts: &CleanOptions,
    summary: &mut RunSummary,
) {
    let analysis = match probe_file(file) {
        Ok(a) => a,
        Err(e) => {
            summary.failed += 1;
            eprintln!(
                "\n[{}/{total}] {} Failed to probe {}: {:#}",
                idx + 1,
                style("✖").red().bold(),
                file.display(),
                e
            );
            return;
        }
    };
    let target_out = get_output_path(file, cli.output.as_deref(), cli.in_place, !cli.no_sanitize);
    match clean_video(file, &target_out, &analysis, opts) {
        Ok(report) => {
            if report.skipped {
                summary.skipped += 1;
            } else {
                summary.orig_bytes += report.original_size;
                summary.new_bytes += report.new_size;
                summary.cleaned += 1;
            }
            print_report(idx + 1, total, &report, cli.quiet);
            let _ = std::io::stdout().flush();
        }
        Err(e) => {
            summary.failed += 1;
            eprintln!(
                "\n[{}/{total}] {} Failed to clean {}: {:#}",
                idx + 1,
                style("✖").red().bold(),
                file.display(),
                e
            );
            let _ = std::io::stderr().flush();
        }
    }
}

fn print_summary(summary: &RunSummary, dry_run: bool, elapsed: f64) {
    println!(
        "\n{}",
        style("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━").dim()
    );
    println!(
        "{} {}",
        CLEAN_ICON,
        style("Immersion Sanitization Complete!").bold().green()
    );
    let failed_styled = if summary.failed > 0 {
        style(summary.failed).red().bold()
    } else {
        style(summary.failed).dim()
    };
    println!(
        "  Cleaned/Renamed: {} | Skipped (Already clean): {} | Failed: {} | Time: {:.2}s",
        style(summary.cleaned).green().bold(),
        style(summary.skipped).cyan().bold(),
        failed_styled,
        elapsed
    );
    if !dry_run && summary.orig_bytes > summary.new_bytes {
        let saved = summary.orig_bytes - summary.new_bytes;
        println!(
            "  Total Space Saved: {} ({} ➔ {})",
            style(format_bytes(saved)).green().bold(),
            format_bytes(summary.orig_bytes),
            format_bytes(summary.new_bytes)
        );
    }
    println!(
        "{}",
        style("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━").dim()
    );
}

const UPDATE: koushin::UpdateConfig = koushin::UpdateConfig::new(
    "Praveensenpai/jpsan",
    "jpsan",
    env!("CARGO_PKG_VERSION"),
    "JPSAN_NO_UPDATE_CHECK",
)
.with_preferred_asset(koushin::PreferredAsset::linux_x86_64(
    "jpsan-linux-x86_64.tar.gz",
));

fn main() -> Result<()> {
    let raw_args: Vec<String> = std::env::args().collect();
    if raw_args.get(1).is_some_and(|a| a == "update") {
        let yes = raw_args.iter().skip(2).any(|a| a == "-y" || a == "--yes");
        koushin::run_update_cli(&UPDATE, yes).map_err(|e| anyhow::anyhow!(e))?;
        return Ok(());
    }
    let update_rx = koushin::spawn_background_check(&UPDATE);
    let cli = Cli::parse();
    check_dependencies()?;
    println!(
        "{}{}",
        SPARKLE,
        style("浄化 (jpsan) — Anime Immersion Sanitizer")
            .bold()
            .magenta()
    );
    if cli.dry_run {
        println!(
            "{}",
            style("⚠ Running in DRY-RUN mode. No files will be modified.")
                .yellow()
                .bold()
        );
    }
    let files = collect_video_files(&cli.path);
    if files.is_empty() {
        println!(
            "{} No video files found at {}",
            style("!").red().bold(),
            cli.path.display()
        );
        return Ok(());
    }
    println!(
        "{} Found {} video file(s) to process",
        CHERRY_BLOSSOM,
        style(files.len()).cyan().bold()
    );
    let opts = CleanOptions {
        keep_jp_subs: !cli.strip_all_subs,
        strip_all_subs: cli.strip_all_subs,
        keep_all_jp_audio: cli.keep_all_jp_audio,
        strip_chapters: cli.strip_chapters,
        in_place: cli.in_place,
        dry_run: cli.dry_run,
    };
    let start = Instant::now();
    let mut summary = RunSummary::default();
    for (idx, file) in files.iter().enumerate() {
        process_file(idx, files.len(), file, &cli, &opts, &mut summary);
    }
    print_summary(&summary, cli.dry_run, start.elapsed().as_secs_f64());
    koushin::report_if_ready(&UPDATE, update_rx);
    Ok(())
}
