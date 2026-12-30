<div align="center">

# jpsan

**Clean up anime episodes for Japanese immersion by keeping native audio and Japanese subtitles while removing clutter.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/jpsan/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=linux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/jpsan/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/jpsan?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/monitor.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/showcase.png" alt="jpsan showcase" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/zap.svg?color=%23f9e2af" width="16" height="16" /> | **Instant & Lossless** | Copies video and Japanese audio in under 2 seconds with zero quality loss. |
| <img src="https://api.iconify.design/lucide/subtitles.svg?color=%2389b4fa" width="16" height="16" /> | **Immersion Friendly** | Removes foreign dubs and subtitles while keeping Japanese subs and chapters. |
| <img src="https://api.iconify.design/lucide/hard-drive.svg?color=%23a6e3a1" width="16" height="16" /> | **Drops Unused Fonts** | Strips bulky embedded fonts to shrink files and speed up `mpv` startup. |
| <img src="https://api.iconify.design/lucide/type.svg?color=%23cba6f7" width="16" height="16" /> | **Clean Filenames** | Tidies noisy release tags into simple names like `Title - 01.mkv`. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

Requires `ffmpeg` and `ffprobe`.

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/jpsan/main/install.sh | bash
```

Update anytime:

```bash
jpsan update
```

<details>
<summary>Build from source</summary>

```bash
git clone https://github.com/Praveensenpai/jpsan.git
cd jpsan && cargo install --path .
```

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
jpsan episode.mkv                   # Save cleaned copy to cleaned/
jpsan ~/Anime --dry-run             # Preview changes first
jpsan ~/Anime --in-place            # Replace originals after checks
jpsan ~/Anime --strip-all-subs      # Pure listening (no subtitles)
```

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
