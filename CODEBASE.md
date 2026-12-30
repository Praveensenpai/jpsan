# CODEBASE.md: jpsan Semantic Digest

> **Notice**: AI-optimized semantic index. Do not write narrative prose. Keep token density high.

## 1. System Topology & Data Flow
```text
Entrypoint ──> CLI/Parser ──> Domain Logic ──> Infra/IO
```

## 2. Global Constraints & Architecture Patterns
- **Primary Language**: Rust 2021 edition
- **Architectural Paradigm**: Role-based (domain/, infra/, api/cli/, tui/)
- **Hard Constraints**: <400 lines/file, <60 lines/fn, zero production unwrap(), 0 warnings.
- **Target Distribution**: Linux x86_64 standalone binary

## 3. Module & Interface Skeleton

### `src/cleaner.rs` (Role: general, Lines: 280)
- **Responsibility**: Core general logic in src/cleaner.rs
- **Imports**: use crate :: probe :: AnalysisResult , use anyhow :: { Context , Result } , use std :: path :: { Path , PathBuf } , use std :: process :: Command , use std :: time :: Instant 
- **Types & Enums**:
  ```rust
  pub struct CleanOptions
  pub struct CleanReport
  ```
- **Public Functions & Signatures**:
  ```rust
  fn clean_video (input : & Path , target_output : & Path , analysis : & AnalysisResult , options : & CleanOptions ,) -> Result < CleanReport >
  ```

### `src/cli.rs` (Role: cli, Lines: 47)
- **Responsibility**: Core cli logic in src/cli.rs
- **Imports**: use clap :: Parser , use std :: path :: PathBuf 
- **Types & Enums**:
  ```rust
  pub struct Cli
  ```

### `src/main.rs` (Role: general, Lines: 352)
- **Responsibility**: Core general logic in src/main.rs
- **Imports**: use anyhow :: Result , use clap :: Parser , use cleaner :: { clean_video , CleanOptions , CleanReport } , use cli :: Cli , use console :: { style , Emoji } , use namer :: get_output_path , use probe :: probe_file , use std :: io :: Write , use std :: path :: { Path , PathBuf } , use std :: process :: Command , use std :: time :: Instant , use walkdir :: WalkDir 

### `src/namer.rs` (Role: general, Lines: 161)
- **Responsibility**: Core general logic in src/namer.rs
- **Imports**: use regex :: Regex , use std :: path :: { Path , PathBuf } , use std :: sync :: LazyLock 
- **Public Functions & Signatures**:
  ```rust
  fn sanitize_filename (filename : & str) -> String
  fn get_output_path (input : & Path , output_dir : Option < & Path > , in_place : bool , sanitize_name : bool ,) -> PathBuf
  ```

### `src/probe.rs` (Role: general, Lines: 161)
- **Responsibility**: Core general logic in src/probe.rs
- **Imports**: use anyhow :: { Context , Result } , use serde :: Deserialize , use std :: collections :: HashMap , use std :: path :: Path , use std :: process :: Command 
- **Types & Enums**:
  ```rust
  pub struct ProbeOutput
  pub struct StreamInfo
  pub struct AnalysisResult
  ```
- **Public Functions & Signatures**:
  ```rust
  fn get_language (& self) -> Option < String >
  fn get_title (& self) -> Option < String >
  fn is_japanese (& self) -> bool
  fn is_english_or_foreign (& self) -> bool
  fn probe_file (path : & Path) -> Result < AnalysisResult >
  ```

## 4. Execution Lifecycle Trace
1. **Startup**: Entrypoint parses CLI flags & dispatches command.
2. **Execution**: Core domain logic processes inputs and evaluates rules.
3. **Persistence / I/O**: Domain logic calls infra for disk/terminal I/O.
4. **Exit**: Graceful termination with standard exit codes.

## 5. Build, Test & Lint Gates (Not Runtime Verification)
```bash
cargo build --release --target x86_64-unknown-linux-gnu
cargo test --all-targets
cargo clippy --all-targets -- -D warnings && cargo fmt --check
# Gates only; verify changed behavior by running the app/binary/UI.
```
