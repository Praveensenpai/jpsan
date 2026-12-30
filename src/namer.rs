use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static RE_GROUP: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^\[[^\]]+\]\s*").ok());
static RE_META_BRACKET: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)\s*[\(\[]\s*[^)\]]*(?:",
        r"1080p|720p|480p|2160p|4k|",
        r"hevc|x264|x265|h264|h265|avc|av1|hi10p|10bit|8bit|",
        r"dual-audio|dual audio|multi-sub|multiple subtitle|",
        r"softsub|hardsub|",
        r"japanese|english|jpn|jap\b|eng\b|raw\b|raws\b|",
        r"dub\b|dubbed|sub\b|subs\b|subbed|",
        r"web-dl|webrip|bdrip|bluray|remux|dvdrip|",
        r"aac|flac|opus|ac3|dts|",
        r"crc|[0-9a-f]{8}",
        r")[^)\]]*[\)\]]",
    ))
    .ok()
});
static RE_HASH: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r"\s*\[[0-9A-Fa-f]{6,8}\]\s*$").ok());
static RE_EMPTY: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"[\(\[]\s*[\)\]]").ok());
static RE_SPACES: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"\s{2,}").ok());

fn strip_match(re: &LazyLock<Option<Regex>>, text: &str, replacement: &str, all: bool) -> String {
    let Some(compiled) = re.as_ref() else {
        return text.to_string();
    };
    if all {
        compiled.replace_all(text, replacement).into_owned()
    } else {
        compiled.replace(text, replacement).into_owned()
    }
}

/// Sanitizes typical anime release filenames.
/// Example: `[SubsPlease] Saijo no Osewa - 01 (1080p) [79559860].mkv` -> `Saijo no Osewa - 01.mkv`
pub fn sanitize_filename(filename: &str) -> String {
    let path = Path::new(filename);
    let stem = match path.file_stem() {
        Some(s) => s.to_string_lossy().to_string(),
        None => return filename.to_string(),
    };
    let extension = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();

    let mut cleaned = strip_match(&RE_GROUP, &stem, "", false);
    cleaned = strip_match(&RE_META_BRACKET, &cleaned, "", true);
    cleaned = strip_match(&RE_HASH, &cleaned, "", false);
    cleaned = strip_match(&RE_EMPTY, &cleaned, "", true);
    cleaned = strip_match(&RE_SPACES, &cleaned, " ", true);

    let final_stem = cleaned.trim().trim_matches('-').trim();

    if final_stem.is_empty() {
        filename.to_string()
    } else {
        format!("{final_stem}{extension}")
    }
}

/// Generates the target output path for a cleaned file.
pub fn get_output_path(
    input: &Path,
    output_dir: Option<&Path>,
    in_place: bool,
    sanitize_name: bool,
) -> PathBuf {
    let original_name = input
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "output.mkv".to_string());

    let target_name = if sanitize_name {
        sanitize_filename(&original_name)
    } else {
        original_name
    };

    if in_place {
        let parent = input.parent().unwrap_or_else(|| Path::new("."));
        parent.join(target_name)
    } else if let Some(out_dir) = output_dir {
        out_dir.join(target_name)
    } else {
        let parent = input.parent().unwrap_or_else(|| Path::new("."));
        parent.join("cleaned").join(target_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_subsplease() {
        let input = "[SubsPlease] Saijo no Osewa - 01 (1080p) [79559860].mkv";
        assert_eq!(sanitize_filename(input), "Saijo no Osewa - 01.mkv");
    }

    #[test]
    fn test_sanitize_erai() {
        let input = "[Erai-raws] Jujutsu Kaisen - 05 [1080p][Multiple Subtitle].mkv";
        assert_eq!(sanitize_filename(input), "Jujutsu Kaisen - 05.mkv");
    }

    #[test]
    fn test_sanitize_already_clean() {
        let input = "Ore wo Suki nano wa Omae dake ka yo - 01.mkv";
        assert_eq!(
            sanitize_filename(input),
            "Ore wo Suki nano wa Omae dake ka yo - 01.mkv"
        );
    }

    #[test]
    fn test_sanitize_judas_hevc() {
        let input = "[Judas] Kimetsu no Yaiba - S02E01 (1080p HEVC x265 10bit AAC) [A1B2C3D4].mkv";
        assert_eq!(sanitize_filename(input), "Kimetsu no Yaiba - S02E01.mkv");
    }

    #[test]
    fn test_sanitize_asw() {
        let input = "[ASW] Oshi no Ko - 01 [1080p HEVC AAC] [12345678].mkv";
        assert_eq!(sanitize_filename(input), "Oshi no Ko - 01.mkv");
    }

    #[test]
    fn test_sanitize_japanese_tag() {
        let input = "Yuru Camp - S02E01 [Japanese] [1080p].mkv";
        assert_eq!(sanitize_filename(input), "Yuru Camp - S02E01.mkv");
    }

    #[test]
    fn test_sanitize_english_tag() {
        let input = "Mushishi - 01 [English] [720p].mkv";
        assert_eq!(sanitize_filename(input), "Mushishi - 01.mkv");
    }

    #[test]
    fn test_sanitize_eng_sub_tag() {
        let input = "Bocchi the Rock - 05 [1080p][Eng Sub].mkv";
        assert_eq!(sanitize_filename(input), "Bocchi the Rock - 05.mkv");
    }

    #[test]
    fn test_sanitize_dual_audio_raw_tags() {
        let input = "Violet Evergarden - 01 [Dual Audio][RAW][1080p].mkv";
        assert_eq!(sanitize_filename(input), "Violet Evergarden - 01.mkv");
    }

    #[test]
    fn test_sanitize_yuru_camp_s02() {
        let input = "Yuru Camp - S02E04 [Japanese] [1080p].mkv";
        assert_eq!(sanitize_filename(input), "Yuru Camp - S02E04.mkv");
    }
}
