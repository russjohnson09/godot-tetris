# Speech synthesis methods of the 1990s — and the “Tom’s Diner” puzzle

Research note only — this document describes how 1990s speech synthesis
worked, how much data each approach actually had to store, and how to
tell the candidates apart if you hear something like an a cappella
“Tom’s Diner” produced by one of them. Web sources are linked inline
(per `AGENTS.MD`) and collected under [References](#references).

## TL;DR

- In the 1990s there were really two ways to make a waveform that
  sounded like speech: **concatenate pieces of recorded speech**, or
  **generate the waveform from a model** (formant / Klatt-style
  synthesis). “The two primary technologies generating synthetic speech
  waveforms are concatenative synthesis and formant synthesis”
  ([Speech synthesis](https://en.wikipedia.org/wiki/Speech_synthesis)).
- A third family sits between them and is the one that explains
  “remarkably close, for how little data was stored”: **LPC and its
  descendants (CELP, RPE-LTP, CS-ACELP)**. These are speech *coders* —
  analysis-by-synthesis systems that store only a slowly-changing
  spectral-envelope model plus a pitch/excitation description, frame
  by frame, and re-synthesize the voice from that. At 2.4 kbit/s a
  whole song is tens of kilobytes (see
  [Data-size arithmetic](#data-size-arithmetic)).
- A singing demo is the perfect torture test for all of these: one
  voice, no accompaniment, a clear musical pitch line, and words the
  listener already knows. “Tom’s Diner” is a cappella, and it is also
  famously the track Karlheinz Brandenburg used while fine-tuning the
  MP3 codec because he thought a warm a cappella voice would be
  “nearly impossible to compress”
  ([Tom’s Diner](https://en.wikipedia.org/wiki/Tom's_Diner)).
- **Honest caveat on the specific demo:** during this research no
  authoritative, indexed source was found that names one particular
  “Tom’s Diner” speech-synthesis performance (searched web and video
  indexes under DECtalk, Klatt, SAM, Speak & Spell / TI LPC, PSOLA/
  MBROLA, LPC and “text-to-speech singing” phrasings). So this note
  does **not** invent a citation for it. Instead,
  [Identifying the Tom’s Diner demo](#identifying-the-toms-diner-demo)
  gives the decision tree: four candidate methods, and which audible
  clues distinguish them. If a link/title for the original demo turns
  up, it can be pinned down in minutes with that tree.

## The model everything shared: source + filter

Almost every method below is a variation on the source–filter model
of speech production, and that is why singing works at all:

- **Source (excitation):** the glottis buzzes for voiced sounds
  (characterised by pitch/F0 and loudness) and turbulence adds hiss/
  pops for voiceless sounds; occasional bursts for plosives.
- **Filter (vocal tract):** the throat/mouth/tongue shape resonances,
  heard as **formants** (broad spectral peaks, F1, F2, F3…). F1/F2
  largely determine which vowel you hear. LPC “starts with the
  assumption that a speech signal is produced by a buzzer at the end
  of a tube … with occasional added hissing and popping sounds”, then
  estimates the formants, removes them by inverse filtering, and
  stores the buzz parameters plus the residue; synthesis reverses the
  process “on short chunks … called frames”
  ([Linear predictive coding](https://en.wikipedia.org/wiki/Linear_predictive_coding)).

Singing is just source–filter synthesis with the F0 track replaced by
a melody and the durations replaced by note values. Every method that
exposes pitch and duration as parameters can therefore be made to
sing; every method that re-synthesises a *recording* can be made to
re-sing a recorded singer, badly or well depending on bit rate.

Vocabulary used below: a **phone** is a single speech sound; a
**diphone** is a recorded transition between two adjacent phones;
**prosody** is the pitch/duration/stress pattern laid over the
segments.

## The methods, as they stood in the 1990s

| # | Method | What is stored | What is generated at run time | Typical 1990s examples | Singing? | Data footprint |
|---|---|---|---|---|---|---|
| 1 | Formant (Klatt) / rules-based parametric | No audio. Rules + a phoneme sequence with pitch, duration, amplitude per segment | Buzz/noise source through time-varying formant filters | DECtalk, SAM → MacInTalk, Amiga “narrator”, Votrax chips, Microsoft Sam/Mike/Mary (SAPI 4/5 era) | Yes — override pitch/duration per phoneme | Smallest: the *script* is the data |
| 2 | LPC vocoder chips (pitch-excited LPC) | Per frame (~10–25 ms): LPC/reflection coefficients, pitch period, gain, voiced/unvoiced flag; a fixed excitation pulse/noise generator in hardware | Lattice/all-pole filter driven by the excitation | TI TMS5100/TMS5220 family: Speak & Spell, TI-99/4A speech module, arcade boards, IBM PS/2 Speech Adapter | Yes, as resynthesis of a recording | ~2.4 kbit/s class audio |
| 3 | LPC-family speech coders (CELP etc.) | Per 10–20 ms frame: line-spectral-pair envelope, pitch lag, codebook indices — chosen by analysis-by-synthesis (“try it, listen to the error, keep the best”) | Adaptive + fixed codebook excitation through the LPC filter, perceptually weighted | FS-1015 LPC-10 (2.4 kbit/s), FS-1016 CELP (4.8 kbit/s), GSM-FR RPE-LTP (13 kbit/s), G.728, G.729 CS-ACELP (8 kbit/s, 1996) | Yes, as resynthesis; music/singing is a known stress case | 0.8–16 kbit/s |
| 4 | Diphone concatenative + PSOLA/MBROLA | One recorded example of (almost) every diphone in the language, plus pitch marks | Diphone units with pitch/duration imposed by overlap-add (PSOLA/MBROLA) | MBROLA (project started 1995, first release 1996), Festival diphone voices | Yes — shift pitch to the melody; joins glitch | Minutes of audio for the voice database; the *song* is again just phonemes + notes |
| 5 | Unit-selection concatenative | Many hours of recorded speech, segmented and indexed by pitch, context, position… | Best chain of recorded units chosen by weighted search; minimal DSP | Late-1990s research systems becoming products (large-database voices; Festival/Festvox tooling) | Awkward — pitch is mostly whatever the recordings were | Largest: can reach gigabytes |
| 6 | Domain-specific (whole words/phrases) | Pre-recorded words/phrases for a fixed vocabulary | Concatenation of whole stored utterances | Talking clocks/calendars, announcements, telephone systems | Only if the phrases were sung | Small per domain, zero generality |
| 7 | Articulatory / physical modelling | A computational model of vocal folds + vocal-tract waveguides; muscle commands drive it | Wave propagation through the modelled tract | Haskins ASY (lab), gnuspeech/Trillium (first marketed 1994) | In principle (continuous F0), rarely in practice | No audio database, but a large, fragile model |
| 8 | Sinewave synthesis | Tracks of formant frequencies + amplitude over time (from analysis) | Pure-tone “whistles” at the formant frequencies | Haskins Laboratories research (Rubin’s SWS, 1970s; perceptual studies through the 1990s) | Yes — whistled formants follow a melody eerily well | Tiny tracks; a perception-research tool, not a product |

### 1. Formant synthesis — DECtalk and the Klatt tradition

Formant synthesis “does not use human speech samples at runtime.
Instead, the synthesized speech output is created using additive
synthesis and an acoustic model … Parameters such as fundamental
frequency, voicing, and noise levels are varied over time”. Its
advertised trade-offs, still accurate for the 1990s, are: reliably
intelligible even at very high speeds and free of concatenative
glitches, but robotic; and “usually smaller programs than
concatenative systems because they do not have a database of speech
samples”, so they fit embedded systems with limited memory
([Speech synthesis](https://en.wikipedia.org/wiki/Speech_synthesis)).

The dominant 1990s embodiment was **DECtalk** (Digital Equipment
Corporation, 1983, “based largely on the work of Dennis Klatt at MIT,
whose source-filter algorithm was variously known as KlattTalk or
MITalk”). It shipped as serial-attached hardware, then PC ISA cards,
then software (Access32, Digital Unix / Windows NT). Nine named
voices — Perfect Paul (default), Beautiful Betty, Huge Harry, Frail
Frank, Kit the Kid, Rough Rita, Uppity Ursula, Doctor Dennis,
Whispering Wendy — were all the same synthesizer with different
parameter sets (throat size, crossover frequencies…). Crucially for
singing: “DECtalk understood phonetic spellings of words … These
phonetic spellings could also include a pitch and duration notation
which DECtalk would use when enunciating the phonetic components.
**This allowed DECtalk to sing**”
([DECtalk](https://en.wikipedia.org/wiki/DECtalk)). DECtalk was still
being installed in anger in the late 1990s — the US National Weather
Service’s first Console Replacement System for NOAA Weather Radio
used it in the late 1990s, and Stephen Hawking used a DECtalk
(CallText 5010, built 1988) for decades
([DECtalk](https://en.wikipedia.org/wiki/DECtalk)).

The same formant lineage, in software, ran everywhere in the
1990s: SAM (Software Automatic Mouth, 1982, “the first commercial
all-software voice synthesis program”) became the basis of Apple’s
MacInTalk, and Commodore licensed the SoftVoice system for the
Amiga (1985), split into a “translator” library (text → phonetic
codes) and a “narrator” device implementing a formant model, with
male/female voices and stress markers
([Speech synthesis](https://en.wikipedia.org/wiki/Speech_synthesis)).
Microsoft’s SAPI 4 voices for Windows 95/98 and the SAPI 5 voices
(Microsoft Sam, Mike, Mary, plus licensed Lernout & Hauspie
Michael/Michelle) carried the same basic architecture into the
Windows 2000/XP era
([Microsoft text-to-speech voices](https://en.wikipedia.org/wiki/Microsoft_text-to-speech_voices),
[Speech synthesis](https://en.wikipedia.org/wiki/Speech_synthesis)).

*Singing verdict:* trivially yes, and this is the “little data”
extreme — a sung performance is a text file of phonemes where every
phoneme carries a pitch and a duration. Nobody’s voice is stored at
all, so it can never sound “close” to Suzanne Vega herself; it sounds
close to *the lyrics, in tune, in Perfect Paul’s voice*.

### 2. LPC vocoder chips — the Speak & Spell approach

Before CELP there was plain LPC, and Texas Instruments turned it
into silicon: “Speech data is stored through pitch-excited linear
predictive coding (PE-LPC), where words are created by a lattice
filter, selectably fed by either an excitation ROM (containing a
glottal pulse waveform) or an LFSR noise generator” and “Linear
predictive coding achieves a vast reduction in data volume needed to
recreate intelligible speech data”
([Texas Instruments LPC Speech Chips](https://en.wikipedia.org/wiki/Texas_Instruments_LPC_Speech_Chips)).
The TMS5100 (1978) was the first self-contained LPC speech chip,
designed for the project that became Speak & Spell; the family
(TMS5110, TMS5200, TMS5220/5220C, later TSP50Cxx) ran in Speak &
Math/Read, the TI-99/4A speech module, Apple II Echo II cards,
Bally/Midway and many Atari arcade games, the BBC Micro’s speech
hardware and IBM’s PS/2 Speech Adapter — and the TMS5220C was
“manufactured into the early 1990s”
([Texas Instruments LPC Speech Chips](https://en.wikipedia.org/wiki/Texas_Instruments_LPC_Speech_Chips)).

Unlike formant TTS, PE-LPC is *analysis* of a real recording: someone
(vocal-tract coefficients, pitch, gain) is measured every ~10 ms and
those numbers are what sits on the ROM. Replaying them through the
chip reconstructs that specific voice, muffled and buzzy but
recognisable. That is exactly the shape of “remarkably close for
how little data was stored”. LPC vocoders were also used musically
in the era — “LPC synthesis can be used to construct vocoders where
musical instruments are used as an excitation signal to the
time-varying filter estimated from a singer’s speech”, and Paul
Lansky’s well-known computer-music piece *notjustmoreidlechatter*
used LPC
([Linear predictive coding](https://en.wikipedia.org/wiki/Linear_predictive_coding)).

### 3. LPC-family speech coders — CELP, GSM-FR, G.729

Speech coding is “speech-specific parameter estimation … to model
the speech signal, combined with generic data compression algorithms
to represent the resulting modeled parameters in a compact
bitstream” ([Speech coding](https://en.wikipedia.org/wiki/Speech_coding)).
The 1990s progression, all LPC-based:

- **FS-1015 / LPC-10, 2.4 kbit/s** — the US DoD standard finished
  1984 (FIPS 137), 22.5 ms frames; an improved version in 1998 dropped
  to 800 bit/s ([FS-1015](https://en.wikipedia.org/wiki/FS-1015)).
  The 2.4 kbit/s real-time LPC was already implemented in 1973, and
  real-time two-way LPC ran over the ARPANET at 3.5 kbit/s in 1974
  ([Linear predictive coding](https://en.wikipedia.org/wiki/Linear_predictive_coding)).
- **FS-1016 CELP, 4.8 kbit/s** — code-excited linear prediction
  (Schroeder & Atal, 1985) “provided significantly better quality
  than existing low bit-rate algorithms, such as … LPC vocoders
  (e.g., FS-1015)”. The encoder is analysis-by-synthesis: search
  adaptive (pitch) and fixed (innovation) codebooks to minimise the
  *perceptually weighted* error of the decoded signal
  ([Code-excited linear prediction](https://en.wikipedia.org/wiki/Code-excited_linear_prediction)).
- **GSM Full Rate, 13 kbit/s** — “the first digital speech coding
  standard used in the GSM digital mobile phone system”, RPE-LTP,
  20 ms frames of 160 samples, order-8 LPC; “at the time of
  development (early 1990s) it was a good compromise between
  computational complexity and quality”
  ([Full Rate](https://en.wikipedia.org/wiki/Full_Rate)).
- **G.729 CS-ACELP, 8 kbit/s (introduced 1996)** — “Coding of speech
  at 8 kbit/s using code-excited linear prediction”, 6.3 ms frames,
  with 6.4 and 11.8 kbit/s extensions
  ([G.729](https://en.wikipedia.org/wiki/G.729)).

For a demo maker these codecs are a gift: feed an a cappella vocal
through the encoder, keep the bitstream (tens of KB — see below),
decode it with the standard decoder, and you have “the song, played
back by a speech synthesizer”. One melodic voice is close to what
the model assumes, while accompaniment (drums, chords, reverb) is
exactly what speech coders mangle — which is why a cappella material
makes the demo impressive instead of embarrassing.

### 4. Diphone synthesis + PSOLA / MBROLA

Diphone synthesis stores “a minimal speech database containing all
the diphones … occurring in a language” — one example each; Spanish
needs about 800, German about 2,500 — and at run time superimposes
the target prosody “by means of digital signal processing techniques
such as linear predictive coding, PSOLA or MBROLA”
([Speech synthesis](https://en.wikipedia.org/wiki/Speech_synthesis),
[Diphone](https://en.wikipedia.org/wiki/Diphone)). **PSOLA** (Pitch
Synchronous Overlap and Add, invented around 1986) cuts the waveform
into pitch-synchronous overlapping segments, spaces them closer/
farther apart to change pitch and repeats/drops them to change
duration, then overlap-adds
([PSOLA](https://en.wikipedia.org/wiki/PSOLA)). **MBROLA** (Multi-Band
Resynthesis OverLap Add) is a PSOLA-like diphone system whose project
“started in 1995 at the TCTS Lab … in Belgium”, first released 1996,
supplying diphone databases for many languages from a shared
phoneme/prosody input format
([MBROLA](https://en.wikipedia.org/wiki/MBROLA)). The University of
Edinburgh’s **Festival** system (with CMU’s Festvox voice-building
tools and the derived Flite runtime) made diphone voices — and later
unit-selection voices — buildable by anyone in the late 1990s
([Festival Speech Synthesis System](https://en.wikipedia.org/wiki/Festival_Speech_Synthesis_System)).

*Singing verdict:* yes, deliberately — set every phoneme’s pitch to
the melody. The voice is a real recorded human (not the original
singer), the joins usually betray it, and the stored *song* data is
again tiny (phonemes + note pitches/durations); the expensive part
is the one-off voice database.

### 5. Unit selection — the natural-sounding late-1990s turn

Unit selection keeps large databases of recorded speech segmented
into phones, diphones, syllables, words, phrases… indexed by pitch,
duration and context, then picks the best-sounding *chain* of units
for the target utterance at run time. Because almost no DSP is
applied, “the output from the best unit-selection systems is often
indistinguishable from real human voices” — but “maximum naturalness
typically require[s] unit-selection speech databases to be very
large, in some systems ranging into the gigabytes of recorded data,
representing dozens of hours of speech”
([Speech synthesis](https://en.wikipedia.org/wiki/Speech_synthesis)).

This is the anti-“little data” method, and it is why it can be ruled
out for the demo in question: a unit-selection “Tom’s Diner” would
essentially be re-assembled recordings, and pitch-shifting units to
a melody fights the whole approach. Its 1990s importance is as the
bridge to modern corpus-based TTS, not as a tiny-data trick.

### 6. Domain-specific synthesis

Store whole words/phrases for one narrow domain (transit
announcements, weather, talking clocks) and concatenate them. Very
high quality within the domain, zero generality, and a sung
“Tom’s Diner” would have to be stored as the song itself — which
defeats the point of the demo
([Speech synthesis](https://en.wikipedia.org/wiki/Speech_synthesis)).

### 7. Articulatory synthesis

Model the vocal folds and tract physically and drive the model with
articulatory commands. The Haskins ASY (mid-1970s) was the lab
standard; the one commercial exception of the era, Trillium/gnuspeech
(first marketed 1994), used a transmission-line tract model under
Carré’s “distinctive region model” — and still never reached
commercial TTS products
([Speech synthesis](https://en.wikipedia.org/wiki/Speech_synthesis)).
Stores no audio, but in the 1990s it was a research system, not
something you heard singing pop songs.

### 8. Sinewave synthesis

Replace the formants with pure whistling tones that track them.
Rubin’s sinewave synthesis program at Haskins (1970s) showed
listeners perceive continuous speech from these whistles alone,
without pitch/stress cues in the usual sense; the technique stayed
a perception-research instrument through the 1990s
([Sinewave synthesis](https://en.wikipedia.org/wiki/Sinewave_synthesis),
[Speech synthesis](https://en.wikipedia.org/wiki/Speech_synthesis)).
Data: a couple of smoothly-varying frequency tracks — tiny, and
uncannily intelligible, but nobody shipped a sinewave-speech
product that sang Tom’s Diner.

### Also-rans worth knowing about

- **HMM-based (statistical parametric) synthesis** — spectrum, pitch
  and duration modelled jointly by hidden Markov models, waveforms
  generated by maximum-likelihood criteria. A late-1990s research
  direction that mostly shipped in the 2000s; the stored model can
  be very compact, but the voices were buzzy and it was not a
  consumer 1990s sound
  ([Speech synthesis](https://en.wikipedia.org/wiki/Speech_synthesis)).
- **Channel vocoders** (1930s, Dudley’s vocoder/Voder) — the ancestor
  of LPC coding; by the 1990s they survived mainly as musical
  effects and as the conceptual parent of everything in row 3.
- **“Singing synthesis” is an application, not a method.** Any
  parametric row above (1, 4, 7, 8) sings by feeding it a score
  instead of a sentence; rows 2–3 “sing” by resynthesizing a
  recording. That distinction is the key to the next section.

A period flavour note: in 1990 Ann Syrdal at AT&T Bell Laboratories
created a female synthesized voice — “synthesized voices typically
sounded male until 1990”
([Speech synthesis](https://en.wikipedia.org/wiki/Speech_synthesis)) —
which is why an a cappella female-voiced demo from the decade reads
as a deliberate choice, especially for a song sung by a woman.

## Data-size arithmetic

Size of encoded audio = bit rate × duration ÷ 8. Per minute of
audio (decimal KB):

| Representation | Bit rate | Per minute | ~130 s a cappella song |
|---|---|---|---|
| FS-1015 LPC-10 | 2.4 kbit/s | 18 KB | ≈ 39 KB |
| FS-1016 CELP | 4.8 kbit/s | 36 KB | ≈ 78 KB |
| G.729 CS-ACELP | 8 kbit/s | 60 KB | ≈ 130 KB |
| GSM-FR (RPE-LTP) | 13 kbit/s | ≈ 98 KB | ≈ 211 KB |
| MP3 (for contrast) | 128 kbit/s | 960 KB | ≈ 2.1 MB |
| CD audio, mono 44.1 kHz/16-bit | 705.6 kbit/s | ≈ 5.3 MB | ≈ 11.5 MB |
| CD audio, stereo | 1411 kbit/s | ≈ 10.6 MB | ≈ 23 MB |

Formant/diphone *singing from a score* is smaller still: the song
data is lyrics-as-phonemes plus a pitch/duration code per phoneme —
a plain-text-sized file, with no waveform stored at any point
(DECtalk;
[DECtalk](https://en.wikipedia.org/wiki/DECtalk)). The catch is that
what you get back is a *new* voice singing the words, not Suzanne
Vega. LPC/CELP rows store 30–90× less than CD stereo and give back
Vega herself, recognisably — that ratio is the “how close, for how
little data” feeling.

## Identifying the Tom’s Diner demo

“Tom’s Diner” (written 1981/82, first released 1984, a cappella on
*Solitude Standing*, 1987) is unaccompanied from the start
([Tom’s Diner](https://en.wikipedia.org/wiki/Tom's_Diner)), and the
Library of Congress’s National Recording Registry interview with
Vega covers both the song and its MP3-test-track fame, quoting
Brandenburg: “I knew it would be nearly impossible to compress this
warm a cappella voice”
([LOC interview (PDF)](https://www.loc.gov/static/programs/national-recording-preservation-plan/tools-and-resources/documents/Interview_Susan-Vega.pdf),
[Tom’s Diner](https://en.wikipedia.org/wiki/Tom's_Diner)). So there
are *two* famous “tiny data, still sounds like her” stories attached
to this one song, and they are easy to conflate. Which one was the
demo you saw?

| What you heard | Likely method | Why |
|---|---|---|
| A robotic new voice (Perfect Paul-like), perfectly in tune, every word clear | **DECtalk/Klatt formant singing** (row 1) | Only a parametric TTS can be *told* the melody; DECtalk explicitly accepted pitch+duration phonetic codes “which allowed DECtalk to sing” ([DECtalk](https://en.wikipedia.org/wiki/DECtalk)). Data stored: the script. |
| Vega’s own voice/timbre, muffled, buzzy, warbling on the vowels, but unmistakably her phrasing | **LPC / CELP resynthesis** (rows 2–3) | The recording was analysed into LPC frames/codebook indices and re-synthesized; ~2.4–13 kbit/s survives intelligibly because one melodic voice matches the model ([Linear predictive coding](https://en.wikipedia.org/wiki/Linear_predictive_coding), [FS-1015](https://en.wikipedia.org/wiki/FS-1015), [Full Rate](https://en.wikipedia.org/wiki/Full_Rate)). |
| A natural human voice that is *not* Vega, in tune, with audible joins/glitches between sounds | **Diphone + PSOLA/MBROLA** (row 4) | One recorded diphone set, pitch imposed by overlap-add ([MBROLA](https://en.wikipedia.org/wiki/MBROLA), [PSOLA](https://en.wikipedia.org/wiki/PSOLA)). |
| Almost indistinguishable from the original, in a small file | **MP3, not speech synthesis** | Perceptual audio coding (psychoacoustic masking; the LPC page notes Atal & Schroeder’s 1978 adaptive predictive coding “later became the basis for the perceptual coding technique used by the MP3 audio compression format, introduced in 1993” ([Linear predictive coding](https://en.wikipedia.org/wiki/Linear_predictive_coding))). Brandenburg used this exact song as the MP3 test track ([Tom’s Diner](https://en.wikipedia.org/wiki/Tom's_Diner)). |

Given the phrasing “remarkable how close it was for how little data
was actually being stored”, the strongest candidates are rows 2–3
(LPC-family resynthesis of Vega’s recording: close to *her*, at
tens-of-KB scale) and the MP3 story (closest of all, but a general
audio codec, not a speech synthesizer). A DECtalk-style performance
fits “little data” even better but would not be “close” to Vega —
it would be close to the *song*. The audible tells in the table
(whose voice? how muffled? any edit-join glitches?) settle it
immediately once the demo is in hand; the specific clip was not
identifiable from indexed sources during this research, so no
single attribution is asserted here.

Modern “Tom’s Diner” covers by sample/neural singing voices
(VOCALOID/SynthV-style) also exist on video platforms, but those are
2000s-and-later technologies with large voice databases — the
opposite of the 1990s tiny-data trick, and not what this note is
about.

## Why an a cappella song is the ideal demo (for every row)

1. **One source.** Speech coders and vocoders assume a single
   buzzer-plus-noise source through one slowly-varying filter.
   A lone singer is that assumption, note for note; a band is not.
2. **The pitch line is the music.** For parametric singing the
   melody *is* the F0 track the synthesizer already wants; for
   resynthesis the pitch track is measured and stored cheaply
   (FS-1015 does it in a 22.5 ms frame budget at 2.4 kbit/s
   ([FS-1015](https://en.wikipedia.org/wiki/FS-1015))).
3. **Vowels are steady-state.** Sustained sung vowels sit still in
   formant space, which is precisely what LPC/formant models
   represent well and cheaply.
4. **The listener knows the words.** Intelligibility — the metric
   formant systems optimised for — is judged against a lyric the
   audience can hum along with.

## Suggested follow-ups

- [ ] If the original demo link/title can be recovered, identify it
  with the table above and pin the citation into this file.
- [ ] Reproduce the LPC/CELP leg locally: encode a short a cappella
  clip with a 2.4 kbit/s LPC-10 or 8 kbit/s CELP reference decoder
  and compare file size/quality against the table (both reference
  implementations are linked from the
  [CELP](https://en.wikipedia.org/wiki/Code-excited_linear_prediction)
  and [FS-1015](https://en.wikipedia.org/wiki/FS-1015) pages).
- [ ] Reproduce the DECtalk leg: drive a Klatt-family synthesizer
  (e.g. a DECtalk emulator or eSpeak’s formant voice) with phonemes
  carrying explicit pitch/duration and sing a chorus from the same
  score.
- [ ] Consider a companion `docs/` note on the psychoacoustic
  lineage (Atal & Schroeder 1978 → MP3) if the “Mother of the MP3”
  angle turns out to be the demo’s.

## References

- [Speech synthesis](https://en.wikipedia.org/wiki/Speech_synthesis)
  — taxonomy, concatenative vs formant, diphone/unit-selection
  details, SAM/MacInTalk/Amiga/Windows history, articulatory and
  sinewave synthesis, Ann Syrdal 1990.
- [DECtalk](https://en.wikipedia.org/wiki/DECtalk) — KlattTalk
  lineage, voices, phonetic pitch/duration singing notation,
  late-1990s NOAA use, Hawking.
- [Linear predictive coding](https://en.wikipedia.org/wiki/Linear_predictive_coding)
  — source–filter model, frame-based storage, Atal/Schroeder
  history, 1978 adaptive predictive coding → MP3 basis, musical LPC
  uses.
- [FS-1015](https://en.wikipedia.org/wiki/FS-1015) (FIPS 137 /
  LPC-10) — 2.4 kbit/s, 22.5 ms frames, 1998 800 bit/s improvement.
- [Code-excited linear prediction](https://en.wikipedia.org/wiki/Code-excited_linear_prediction)
  — CELP (1985), analysis-by-synthesis, adaptive + fixed codebooks.
- [Texas Instruments LPC Speech Chips](https://en.wikipedia.org/wiki/Texas_Instruments_LPC_Speech_Chips)
  — PE-LPC chips TMS5100→TMS5220C, Speak & Spell and arcade/IBM
  uses into the early 1990s.
- [Full Rate](https://en.wikipedia.org/wiki/Full_Rate) (GSM-FR) —
  13 kbit/s RPE-LTP, early-1990s compromise.
- [G.729](https://en.wikipedia.org/wiki/G.729) — CS-ACELP at
  8 kbit/s, introduced 1996.
- [Speech coding](https://en.wikipedia.org/wiki/Speech_coding) —
  vocoder vs waveform coder classes, narrowband parameter model.
- [PSOLA](https://en.wikipedia.org/wiki/PSOLA) — pitch-synchronous
  overlap-add pitch/duration modification.
- [MBROLA](https://en.wikipedia.org/wiki/MBROLA) — diphone project
  started 1995, first release 1996, PSOLA-like resynthesis.
- [Diphone](https://en.wikipedia.org/wiki/Diphone) — diphone counts
  per language, coarticulation rationale.
- [Festival Speech Synthesis System](https://en.wikipedia.org/wiki/Festival_Speech_Synthesis_System)
  — Edinburgh/CMU general TTS system, Festvox voice building, Flite.
- [Microsoft text-to-speech voices](https://en.wikipedia.org/wiki/Microsoft_text-to-speech_voices)
  — Sam/Mike/Mary, SAPI 4/5 voices, Lernout & Hauspie voices.
- [Sinewave synthesis](https://en.wikipedia.org/wiki/Sinewave_synthesis)
  — Rubin/Haskins sinewave speech research.
- [Tom’s Diner](https://en.wikipedia.org/wiki/Tom's_Diner) —
  a cappella origin, Brandenburg/MP3 test-track story and quotes.
- [Library of Congress, “Tom’s Diner” and the Birth of the MP3 —
  Suzanne Vega interview (PDF)](https://www.loc.gov/static/programs/national-recording-preservation-plan/tools-and-resources/documents/Interview_Susan-Vega.pdf)




https://github.com/going-digital/talkie
https://github.com/going-digital/talkie#introduction