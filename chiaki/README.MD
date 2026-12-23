# CHiAKi (千亞紀) — singing voicebank

[CHiAKi](https://chiaki.ch/en/character/chiaki) is a free, multilingual
DiffSinger voicebank for OpenUtau, built from the voice of Suzukaze Chiaki
(Chiaki.C). She sings in 28 languages; her **native** languages are Japanese,
English and Chinese. Songs made with her may be used commercially with no
sign-up — credit her as the singing voice, e.g. `Vocal: CHiAKi (DiffSinger)`.

Official page: <https://chiaki.ch/en/character/chiaki>
Voicebank repo: <https://github.com/chiakich/OpenUtau-chiaki>
AI-agent guide (llms.txt): <https://chiaki.ch/en/character/chiaki/llms.txt>

## How to use it

### Option A — OpenUtau-Chiaki (easiest, GUI)

1. Download [OpenUtau-Chiaki](https://github.com/chiakich/OpenUtau-chiaki/releases/latest)
   for your OS (macOS Apple Silicon, Windows, Linux) and open it.
   CHiAKi's voicebank and phonemizers are built in — nothing else to install.
2. Click **Select singer** on a track and choose **Chiaki**.
3. Pick the phonemizer matching your lyrics' language and start singing.
   Write lyrics in the language's normal spelling, one syllable per note.
   For Japanese keep small ゃゅょ with their kana; `ー` is not a note — give
   the next note the lyric `+` to hold the vowel.

### Option B — voicebank zip in official OpenUtau

1. Download `Chiaki.zip` (from the official page or
   [Hugging Face](https://huggingface.co/chiakic/chiaki-diffsinger)) and drag
   it into the OpenUtau window, or use **Tools → Install Singer**.
2. Choose Chiaki as the singer, then the DiffSinger phonemizer for your
   language (e.g. *DiffSinger Japanese Phonemizer*).
3. Finnish, Latin and the Experimental languages need the extra
   `ChiakiPhonemizers.zip` DLLs copied into OpenUtau's `Plugins` folder.

### Option C — command line (headless / CI)

`OpenUtau.Cli` ships inside OpenUtau-Chiaki and can run with no GUI, which is
what the GitHub workflow in this repo (`chiaki-render.yml`) uses.

```sh
# Linux x64 (CPU only is fine; ~544 MB download, includes the voicebank)
curl -fL -o openutau-chiaki.tar.gz \
  https://github.com/chiakich/OpenUtau-chiaki/releases/latest/download/OpenUtau-Chiaki-cli-linux-x64.tar.gz
mkdir -p ou && tar -xzf openutau-chiaki.tar.gz -C ou

# See which phonemizers the singer supports
ou/OpenUtau.Cli phonemizers --singer ou/Singers/Chiaki
```

Then, from a work directory where `Singers` points at the voicebank
(`ln -s "$PWD/ou/Singers" Singers`):

```sh
ou/OpenUtau.Cli ustx score.json --out song.ustx
ou/OpenUtau.Cli phonemize song.ustx --singer Singers/Chiaki
ou/OpenUtau.Cli render song.ustx --singer Singers/Chiaki \
  --load-pitch untuned --steps 20 --steps-variance 40 --steps-pitch 10 \
  --seed 1 --out song.wav
```

`score.en.json` in this folder is a working English example, and
`song.en.wav` is the dry vocal rendered from it (seed 1, ~24 s,
mono 44.1 kHz). The score
format is `{"bpm": N, "singer": "...", "phonemizer": "...", "notes":
[[lyric, tone, duration], ...], "curves": {...}}` — see
`OpenUtau.Cli/REFERENCE.md` in the release for every field.

#### Score writing tips (from the official llms.txt)

- Pick the phonemizer for the lyrics' language (`phonemizers` lists them);
  the singer's default is not always right. English uses
  `OpenUtau.Core.DiffSinger.DiffSingerEnglishPhonemizer`.
- Write lyrics in the language's own script — for English one word or
  syllable per note. Keep the melody within **C3–G5**.
- `--load-pitch untuned` gives each phrase her own pitch; without it every
  note is sung flat.
- Render the whole song at once — separate takes draw their own pitch and
  drift apart.
- Shape phrasing with curves: `tenc` (tension, −100…100; −40 is a tested
  start for warm songs), `dyn` (volume, tenths of dB), `brec` (breathiness,
  up to 40), `pexp` (pitch expression), `genc` (age: negative younger,
  positive boyish). Ticks count from project start; the first note after the
  lead-in bar is at tick 1920. Per-note `"vibrato"` (0.5–1.5) widens/narrows
  her natural vibrato on long notes.
- `ustx` adds one bar of lead-in; the render output reports `ms` times to
  line an instrumental up with.

#### Mixing over an instrumental

A dry render sounds muffled over a mastered instrumental. Use the tested
mixer (OpenUtau.Cli ≥ 1.3.2):

```sh
ou/OpenUtau.Cli render song.ustx --singer Singers/Chiaki --mixdown \
  --load-pitch untuned --steps 20 --steps-variance 40 --steps-pitch 10 \
  --seed 1 --out vocal.wav
ou/OpenUtau.Cli mix vocal.wav inst.wav --space room --out mix.wav   # hall if <100 BPM
```

An a cappella song just needs the `render` step. Always credit:
`Vocal: CHiAKi (DiffSinger)`.

## GitHub workflow

`.github/workflows/chiaki-render.yml` renders a committed score to a WAV on
demand (**Actions → chiaki-render → Run workflow**). It downloads the
command-line package (which contains the voicebank — nothing is committed to
this repo), runs `ustx`/`phonemize`/`render`, and uploads the WAV as a
workflow artifact.

## Terms (summary)

- Free for songs, speech and other works, **including commercial use**.
  No sign-up.
- Credit CHiAKi (千亞紀) as the singing voice, any wording, e.g.
  `Vocal: CHiAKi (DiffSinger)`.
- Do not redistribute the voicebank on its own — link to the download.
- Models trained on her audio are for research/non-commercial use.
- Full terms: <https://chiaki.ch/en/character/chiaki#chiaki-terms>
