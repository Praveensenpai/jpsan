use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Deserialize, Clone)]
pub struct ProbeOutput {
    pub streams: Vec<StreamInfo>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct StreamInfo {
    pub index: usize,
    pub codec_type: Option<String>,
    pub codec_name: Option<String>,
    #[serde(default)]
    pub tags: Option<HashMap<String, String>>,
    #[serde(default)]
    pub disposition: Option<HashMap<String, i32>>,
}

#[derive(Debug, Clone)]
pub struct AnalysisResult {
    pub video_stream: Option<StreamInfo>,
    pub jp_audio_streams: Vec<StreamInfo>,
    pub foreign_audio_streams: Vec<StreamInfo>,
    pub jp_subtitle_streams: Vec<StreamInfo>,
    pub foreign_subtitle_streams: Vec<StreamInfo>,
    pub attachment_streams: Vec<StreamInfo>,
    pub original_file_size: u64,
}

impl StreamInfo {
    pub fn get_language(&self) -> Option<String> {
        self.tags
            .as_ref()?
            .get("language")
            .map(|l| l.to_lowercase())
    }

    pub fn get_title(&self) -> Option<String> {
        self.tags.as_ref()?.get("title").map(|t| t.to_string())
    }

    pub fn is_japanese(&self) -> bool {
        if let Some(lang) = self.get_language() {
            let l = lang.trim();
            if l == "jpn" || l == "ja" || l == "jp" || l == "japanese" {
                return true;
            }
        }
        if let Some(title) = self.get_title() {
            let t = title.to_lowercase();
            if t.contains("japanese") || t.contains("jpn") || t.contains("nihongo") {
                return true;
            }
        }
        false
    }

    pub fn is_english_or_foreign(&self) -> bool {
        if let Some(lang) = self.get_language() {
            let l = lang.trim();
            if l != "jpn"
                && l != "ja"
                && l != "jp"
                && l != "japanese"
                && l != "und"
                && !l.is_empty()
            {
                return true;
            }
        }
        if let Some(title) = self.get_title() {
            let t = title.to_lowercase();
            if t.contains("english")
                || t.contains("eng")
                || t.contains("dub")
                || t.contains("signs")
            {
                return true;
            }
        }
        false
    }
}

fn classify_audio(all_audio: Vec<StreamInfo>) -> (Vec<StreamInfo>, Vec<StreamInfo>) {
    if all_audio.len() == 1 {
        return (all_audio, Vec::new());
    }
    let mut jp = Vec::new();
    let mut foreign = Vec::new();
    for audio in all_audio {
        if audio.is_japanese() || (!audio.is_english_or_foreign() && jp.is_empty()) {
            jp.push(audio);
        } else {
            foreign.push(audio);
        }
    }
    (jp, foreign)
}

fn is_attached_pic(stream: &StreamInfo) -> bool {
    stream
        .disposition
        .as_ref()
        .and_then(|d| d.get("attached_pic"))
        .copied()
        .unwrap_or(0)
        == 1
}

pub fn probe_file(path: &Path) -> Result<AnalysisResult> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_streams",
            "-show_chapters",
        ])
        .arg(path)
        .output()
        .with_context(|| format!("Failed to execute ffprobe on {}", path.display()))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("ffprobe failed on {}: {err}", path.display());
    }
    let probe: ProbeOutput = serde_json::from_slice(&output.stdout)
        .with_context(|| format!("Failed to parse ffprobe JSON output for {}", path.display()))?;
    let original_file_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let mut video_stream = None;
    let mut all_audio = Vec::new();
    let mut all_subtitles = Vec::new();
    let mut attachment_streams = Vec::new();
    for stream in probe.streams {
        match stream.codec_type.as_deref().unwrap_or("") {
            "video" if is_attached_pic(&stream) => attachment_streams.push(stream),
            "video" if video_stream.is_none() => video_stream = Some(stream),
            "audio" => all_audio.push(stream),
            "subtitle" => all_subtitles.push(stream),
            "attachment" => attachment_streams.push(stream),
            _ => {}
        }
    }
    let (jp_audio_streams, foreign_audio_streams) = classify_audio(all_audio);
    let (jp_subtitle_streams, foreign_subtitle_streams) =
        all_subtitles.into_iter().partition(StreamInfo::is_japanese);
    Ok(AnalysisResult {
        video_stream,
        jp_audio_streams,
        foreign_audio_streams,
        jp_subtitle_streams,
        foreign_subtitle_streams,
        attachment_streams,
        original_file_size,
    })
}
