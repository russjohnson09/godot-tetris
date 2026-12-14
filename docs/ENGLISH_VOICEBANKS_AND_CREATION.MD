# English UTAU Voicebanks and Commercial Licensing / Creation

## Overview
UTAU is a freeware singing synthesizer application created by Ameya/Ayame. While thousands of voicebanks exist for Japanese, English UTAU voicebanks have historically been created by the community using various sampling methods (CV, VCV, VCCV, Arpasing). 

Finding popular English voicebanks with open, commercially permissive licenses requires carefully checking individual readmes/Terms of Use (TOU) provided by voicebank creators, as UTAU voicebanks do not adhere to a single standardized open-source license.

## Popular English UTAU Voicebanks & Licensing Status

1. **Defoko (Uta Utane)**
   * **Type**: Default/Base UTAU (Japanese primarily, but can sing English phonetically or via resamplers/USTs).
   * **License**: Public Domain / Freeware by Ameya/Ayame. Can generally be used commercially with very few restrictions, though built-in default voicebanks have limitations in quality for modern commercial standards.

2. **Teto Kasane (UTAU voicebank)**
   * **Type**: VCV / CVVC (Japanese, but has English extensions/resets).
   * **License**: Though extremely popular and allowed for commercial use under specific guidelines set by Twin Drill (the copyright holder), Teto requires strict adherence to their guidelines (non-profit vs. commercial registration/approval). Not fully "open-source / CC0", but permissible under Tsugumi Oyamada / Twin Drill TOU.

3. **English-specific Community Voicebanks (e.g., Arpasing / VCCV banks)**
   * Many English voicebanks are distributed on the UTAU Wiki / Miraheze repository or SoundCloud/Bowlroll.
   * **Common License Restrictions**: Most creators allow non-commercial, cover-song use, but prohibit commercial use, redistribution of modified voice data, or use in adult/NSFW content without explicit permission.
   * **Commercial-Friendly Alternatives**: Some creators explicitly state CC-BY or allow commercial use if credited. However, finding a popular English voicebank with a fully open-source commercial license is rare because human voice recordings are personal intellectual property.

## How to Create Your Own Voicebank for Commercial Use

If you want a 100% commercially safe UTAU or custom singing synthesizer voicebank, creating your own is the most reliable path.

### Steps to Create a Custom Voicebank:
1. **Recording Setup**:
   * Use a clean condenser microphone in an acoustically treated (or quiet, carpeted) room.
   * Record in mono, 44.1kHz or 48kHz, 24-bit WAV.
2. **Phonetic Recording Lists (Recitation Lists)**:
   * **CV (Consonant-Vowel)**: Easiest to record, lower quality in transitions.
   * **VCV (Vowel-Consonant-Vowel)**: High quality Japanese, harder for English.
   * **VCCV / Arpasing**: Specifically designed for English. Arpasing uses phonetic combinations tailored to English consonant clusters and transitions.
3. **WAV Slicing and Renaming**:
   * Segment each recorded sample into individual phonemes or transition files.
   * Name them precisely according to the chosen oto scheme (e.g., `a.wav`, `k a.wav`, etc.).
4. **Creating the `oto.ini` File**:
   * Define the offset, consonant, cutoff, pre-utterance, and overlap for each sample so the synthesizer knows how to align them to MIDI/notes.
5. **Licensing**:
   * Since you recorded the samples yourself (or hired a voice actor under a Work-For-Hire / clear release contract), you hold full commercial rights. You can release it under CC0, MIT, or a custom commercial license.
