# Implementation Summary: CHiAKi voicebank docs + render workflow

Added documentation and CI tooling for the
[CHiAKi](https://chiaki.ch/en/character/chiaki) DiffSinger voicebank
(千亞紀), a free multilingual singing voice for OpenUtau.

## Changes Made:

1. **`chiaki/README.MD`** — usage documentation covering all three ways to
   sing with CHiAKi: the OpenUtau-Chiaki GUI app (voicebank built in), the
   `Chiaki.zip` voicebank in official OpenUtau (plus the extra phonemizer
   DLLs for Finnish/Latin/Experimental languages), and the headless
   `OpenUtau.Cli` command line. Includes score-format notes, lyrics rules
   (one syllable per note, C3–G5 range, `+` for held vowels), render flags
   (`--load-pitch untuned`, diffusion steps, seed), expression curves
   (`tenc`/`dyn`/`brec`/`pexp`/`genc`), the tested `mix` command for
   instrumentals, and a summary of the terms of use (commercial use OK,
   credit `Vocal: CHiAKi (DiffSinger)`).

2. **`chiaki/score.en.json`** — a working English score (~24 s at 90 BPM,
   22 notes, `tenc`/`dyn` curves) using
   `OpenUtau.Core.DiffSinger.DiffSingerEnglishPhonemizer`.

3. **`chiaki/song.en.wav`** — sample dry vocal rendered locally from the
   score with the real `OpenUtau.Cli` (v1.8.2 voicebank, CPU, seed 1,
   44.1 kHz mono 16-bit, ~24 s). Verified playable PCM WAV.

4. **`.github/workflows/chiaki-render.yml`** — `workflow_dispatch` workflow
   that downloads the ~544 MB `OpenUtau-Chiaki-cli-linux-x64.tar.gz`
   release (which contains the voicebank, so no sound banks are committed),
   builds a `.ustx` project from a chosen score JSON, phonemizes it, renders
   the vocal WAV on CPU, and uploads it as a workflow artifact. Inputs:
   score path (default `chiaki/score.en.json`), optional release tag pin,
   and render seed.

5. **`.gitignore`** — added `!chiaki/*.wav` exception so the small sample
   render can be committed while `*.wav` stays ignored elsewhere. No
   voicebank/sound-bank files were added to the repo.

## Verification:

- Downloaded the CLI package, listed phonemizers (confirmed the English
  phonemizer id), ran `ustx` + `phonemize` (zero phoneme errors) + `render`
  locally end-to-end; output `song.wav` inspected with `file` (valid PCM
  WAV, 44.1 kHz mono).
