# UTAU/Vocaloid-like singing synthesis in Rust

Status: **research only** — no new Rust project is created by this
document. It interprets "utau loid" as UTAU/Vocaloid-style singing
voice synthesis and surveys what already exists in Rust, following
the same questions used for the TTS research in the first
`BOT_TASKS.MD` items: ease of use, few OS-specific dependencies, and
size. Repository metadata and READMEs were fetched on 2026-12-13
and are linked inline, per `../AGENTS.MD`.

## Short answer

- **Rust already has working UTAU *resamplers*** — the component
  that pitch-shifts recorded voicebank samples to a requested note.
  The most mature is
  [straycat-rs](https://github.com/UtaUtaUtau/straycat-rs), a Rust
  port/improvement of the WORLD-based straycat resampler, MIT
  licensed, usable directly from OpenUtau.
- **Rust does not obviously have a complete UTAU editor** (the
  piano-roll front end). The established editor,
  [OpenUtau](https://github.com/stakira/OpenUtau), is C#. That split
  is actually convenient: write audio logic in Rust, treat the
  editor as an external `.ustx` producer.
- **Recommended first project shape:** the same pattern as
  `../rust/tts_wrapper/` — a small Rust wrapper/library around an
  existing engine, not a from-scratch editor. Concretely: render a
  note list (+ a voicebank's `oto.ini`) through straycat-rs (first
  as an external executable, later as a linked/reused MIT codebase
  if embedding is needed) and output a WAV. That fits alongside
  the existing `../rust/speech_synthesis/`,
  `../rust/tts_wrapper/`, and `../rust/stylophone/` projects.

## How UTAU-style synthesis works

UTAU is not one model; it is a small ecosystem of file formats:

1. **Voicebank** — a folder of short recorded samples (one per
   syllable/phoneme, e.g. CV, VCV, CVVC record sets) plus an
   `oto.ini` file defining, per sample, the timing regions
   (consonant stretch, preutterance, overlap, offset/cutoff) that
   make samples join smoothly.
2. **Score** — notes with lyrics/phonemes, pitch, and timing,
   stored as `.ust` (legacy UTAU) or `.ustx` (OpenUtau).
3. **Resampler (wavtool)** — for each note, takes the matching
   sample, pitch-shifts it to the note's pitch, applies any
   flags (vibrato, breathiness, brightness, gender factor…), and
   stitches notes into the rendered vocal. WORLD-vocoder-based
   resamplers analyse pitch/spectral envelope; TD-PSOLA resamplers
   manipulate pitch periods in the time domain.

This is sample-based concatenation, not a trained neural model:
no model weights to ship, and quality depends mostly on the
voicebank recordings and `oto.ini` tuning.

## Rust projects found

| Project | What it is | Licence / state (GitHub API, fetched 2026-12-13) |
| --- | --- | --- |
| [straycat-rs](https://github.com/UtaUtaUtau/straycat-rs) | Rust port of straycat, a WORLD-based UTAU resampler; aims to match/surpass the Python original rather than copy it exactly | MIT; active (pushed 2025-07); Windows build is the primary target, other platforms build for OpenUtau use |
| [straycrab](https://github.com/layetri/straycrab) | Earlier Rust UTAU resampler inspired by straycat | MIT; small/older (2024) |
| [axis](https://github.com/cyntheria/axis) | Rust UTAU/OpenUtau resampler powered by WORLD, "blazingly fast, high-fidelity" | LGPL-3.0; **archived** — read for ideas, risky to depend on |
| [hifisampler-rs](https://github.com/Slidingwall/hifisampler-rs) | Rust alternative backend for the hifisampler resampler | MIT; explicitly WIP |
| [ChopSampler](https://github.com/MLo7Ghinsan/ChopSampler) | UTAU/OpenUtau resampler using a custom TD-PSOLA implementation | MIT; small/new |
| [utaulib](https://github.com/skueee/utaulib) | "A library to render UTAU outside of OpenUtau/UTAU" (repository description) | Worth evaluating if embedding (rather than an executable resampler) is required |
| [Cantari](https://github.com/sevenc-nanashi/Cantari) | Rust engine that makes a UTAU voice *speak* via VOICEVOX | MIT; niche, not a singing resampler |

Sources: straycat-rs README (usage, Windows-first build notes,
OpenUtau manifest, example voicebanks) —
<https://raw.githubusercontent.com/UtaUtaUtau/straycat-rs/master/README.md>;
repository descriptions/licences from the GitHub API search for
`utau language:Rust` (27 repositories), fetched 2026-12-13.

Not Rust, for reference:

- **[OpenUtau](https://github.com/stakira/OpenUtau)** (C#) — the
  cross-platform editor that straycat-rs and the other resamplers
  plug into. It consumes resamplers as external executables and
  renders `.ustx` scores, which is exactly the boundary a Rust
  project can reuse.
- **[Sinsy-NG](https://github.com/GloomyGrave/Sinsy-NG)** (C/C++) —
  HMM/formant-based singing synthesis (the classic non-sample
  approach). The repo is marked discontinued/archived; do not base
  a new Rust project on it without a fresh feasibility study.

## Assessment against this repo's priorities

- **Ease of use:** straycat-rs is a drop-in resampler executable
  with an OpenUtau manifest; no Rust API to learn. For embedding,
  utaulib's stated goal is precisely "render UTAU outside
  OpenUtau", but it needs a hands-on evaluation before trusting it.
- **OS-specific dependencies:** resamplers are traditionally
  Windows-shaped (see straycat-rs's build notes: the optional
  `.exe` icon needs the Windows SDK/`rc.exe`). A Rust *library*
  build avoids that. Core DSP (WORLD analysis/synthesis or
  TD-PSOLA) is portable C/Rust-style math with no OS services.
- **Size:** the engine is small; the **voicebanks are the bulk**
  (tens to hundreds of MB per bank) and are also the licensing
  minefield — most UTAU voicebanks forbid redistribution or
  commercial use even when the samples are free to download. Ship
  no third-party voicebank by default; use a self-recorded or
  explicitly permissive test bank, or none.
- **Fit with existing projects:** `../rust/speech_synthesis/` and
  `../rust/tts_wrapper/` already wrap external TTS engines; a
  singing wrapper is the same shape with a pitch track as input.
  `../rust/stylophone/` shows the repo's interest in small,
  self-contained musical DSP.

## Suggested shape of a future Rust project (not started here)

1. **Wrapper first:** a `utau_wrapper` crate that takes a score
   (list of note pitch/duration/lyric), a voicebank path, and an
   output WAV path; parses `oto.ini`; and renders each note by
   invoking straycat-rs (or, after evaluation, utaulib). No editor
   UI — the GUI, if any, follows the `tts_wrapper` GUI precedent
   (voice/pitch/text-in, play-out).
2. **No bundled voicebank.** Accept a user-supplied bank path;
   include at most a tiny self-made test bank with clear rights.
3. **Embedding decision later:** if process-spawning per note is
   too slow or fragile, evaluate linking the MIT straycat-rs code
   (or utaulib) directly; avoid the archived LGPL axis.
4. **Godot reuse:** the same wrapper shape as the other Rust
   projects here could later expose "sing this melody with this
   voice" to the Godot projects, reusing the existing extension
   pattern — but that is a follow-up task, not part of this
   research.

## Sources

- [straycat-rs](https://github.com/UtaUtaUtau/straycat-rs) and its
  README — Rust WORLD-based UTAU resampler, build/usage notes.
- [straycrab](https://github.com/layetri/straycrab),
  [axis](https://github.com/cyntheria/axis) (archived, LGPL-3.0),
  [hifisampler-rs](https://github.com/Slidingwall/hifisampler-rs),
  [ChopSampler](https://github.com/MLo7Ghinsan/ChopSampler),
  [utaulib](https://github.com/skueee/utaulib),
  [Cantari](https://github.com/sevenc-nanashi/Cantari) — GitHub
  repository metadata fetched 2026-12-13.
- [OpenUtau](https://github.com/stakira/OpenUtau) — reference
  editor that consumes these resamplers.
- [Sinsy-NG](https://github.com/GloomyGrave/Sinsy-NG) — discontinued
  C/C++ singing-synthesis reference point.
