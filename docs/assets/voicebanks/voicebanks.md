# UTAU Voice Banks (Free / Open Source)

A curated list of **free-to-use UTAU voice banks**. All entries below are either openly released or explicitly marked as free for commercial use. Links point to the official download page or the raw archive.

---

## Quick reference

| # | Name | Engine / Format | Languages (main) | License / Commercial use | Download |
|---|------|----------------|------------------|--------------------------|----------|
| 1 | **Kasane Teto (重音テト)** | UTAU native library | Japanese, English, plus many others (see full list) | **Free for non-commercial / personal use.** Commercial use requires a separate written permission from Crypton Future Media Inc. (contact via [piapro.jp/license_inquiry](https://piapro.jp/license_inquiry/)). See *音源利用規約* for rules. | • Standard: `TETO-tandoku-100619.zip`, `TETO-tougou-110401.zip`<br>• Whisper: `TETO-sasayakitan-100925.zip`, `TETO-sasayakitougou-110917.zip`<br>• Rikimi: `TETO-rikimitan-120930.zip`<br>• Sakebi: `TETO-sakebi-120930.zip`<br>• Weak: `TETO-jakuongen210725.zip`<br>• Edge: `TETO-edgeongen211010.zip`<br>• Smooth: `TETO-namerakaongen211125.zip`<br>• English: `TETO-English-150401.zip`<br>• Past continuous: `TETO-renzokubeta-091020.zip`<br>• New Lite: `TETOLite081222.zip`<br>• tetovoice 2R6: `tetovoice-2R6.zip`<br>• ameyama (飴屋調整版): `TETO-ameya-20080731.zip`<br>• Extra (巻き舌): `TETO-extra-100619.zip` | Official guidelines: <https://kasaneteto.jp/guideline/voice.html> |
| 2 | **CHiAKi / OpenUtau-chiaki** | DiffSinger → UTAU (bundled) | Japanese, English, Chinese, Korean, French, Spanish, Italian, Portuguese, German, Russian, Polish, Ukrainian, Thai (+ Finnish/Latin phonemizers) | **Free for commercial use** ("works made with it may be used and sold commercially"). Voicebank itself may not be redistributed alone; models trained on its output limited to research/non-commercial. Vocoder (chiaki_vocoder 2026.12.2) Apache 2.0. | Hugging Face: <https://huggingface.co/chiakic/chiaki-diffsinger/resolve/main/Chiaki.zip> (zip named `Chiaki.zip`) |
| 3 | **Chiaki UTAU** (Japanese CV + VCV) | UTAU native library | Japanese (CV), Japanese (VCV) | **Free for commercial use** with credit ("Vocal: Chiaki"). | • Single-sound CV: `Chiaki_UTAU_CV_tandoku_v1.2.zip` (15 MB) <br>• VCV continuous: `Chiaki_UTAU_VCV_renzoku_v1.2.zip` (77 MB) | https://huggingface.co/chiakic/chiaki-utau/resolve/main/Chiaki_UTAU_CV_tandoku_v1.2.zip <br> https://huggingface.co/chiakic/chiaki-utau/resolve/main/Chiaki_UTAU_VCV_renzoku_v1.2.zip |
| 4 | **Defoko** (デフォ子) | UTAU native library (default) | Japanese | Free (comes bundled with UTAU software) | Bundled with UTAU download from utau.jp |
| 5 | **Joule-EN-CVVC-beta** | UTAU CVVC | English | **Free for commercial use** (CC0-1.0 public domain) | https://github.com/CoolJoule/Joule-EN-CVVC-beta/releases/download/2026.12.17/Joule-EN-CVVC-beta.zip |
| 6 | **LIEE-ENGLISH-ARPASING** | ARPASING | English | Free download (check [Terms of Use](https://github.com/julieraptor/LIEE-ENGLISH-ARPASING) for commercial use) | https://github.com/julieraptor/LIEE-ENGLISH-ARPASING/releases/download/v1.0/LIEE.English.li-e.zip |
| 7 | **GeminiChan** | UTAU VCV | Japanese (Gemini style) | Free (no restrictions noted) | `GeminiChan.zip` raw: <https://github.com/kittohittodayo/GeminiChan/blob/main/GeminiChan.zip> |
| 8 | **Heigao-Clank / kuro-voicebank** | UTAU | Japanese (Kuro) | Free | <https://github.com/Heigao-Clank/kuro-voicebank> |
| 9 | **YKoF-CALm / fnf-genshin-utau-voicebanks** | UTAU (Genshin Crossover modpack) | Japanese, English, etc. (Genshin) | Free for modpack/crossover use | <https://github.com/YKoF-CALm/fnf-genshin-utau-voicebanks> |
| 10 | **Atouu Recorder app voicebank** (`rekuta`) | Android recorder app | Japanese | Free (app-only) | <https://github.com/atouu/rekuta> |

---

## Detailed entries

### 1. Kasane Teto (重音テト) — Official UTAU voicebank
- **Character**: 小山乃舞世 (Twindrill / ツインドリル) — "Strength Tetra"
- **Source**: Recorded from the character's own voice; processed into UTAU libraries.
- **Languages**: Japanese (primary); English, plus many others (see full list).
- **License / commercial use**:
  - ✅ Non-commercial / personal use: **free**.
  - ❌ Commercial use: **requires separate written permission** from Crypton Future Media (contact: [ピアプロ内 キャラクターの利用に関するお問い合わせ窓口](https://piapro.jp/license_inquiry/)).
  - Prohibited: distributing the original creator's identity without credit, modifying without consent, selling parts, posting videos with ads, etc.
- **Download links** (from <https://kasaneteto.jp/guideline/voice.html>):
  - Standard voice (single tone): `TETO-tandoku-100619.zip`
  - Standard voice (continuous): `TETO-tougou-110401.zip`
  - Whisper (ささやき) single: `TETO-sasayakitan-100925.zip`
  - Whisper continuous: `TETO-sasayakitougou-110917.zip`
  - Rikimi (力み) single: `TETO-rikimitan-120930.zip`
  - Sakebi (叫び) continuous: `TETO-sakebi-120930.zip`
  - Weak (弱音) continuous: `TETO-jakuongen210725.zip`
  - Edge (エッジ) single+vowel: `TETO-edgeongen211010.zip`
  - Smooth (滑らか) continuous: `TETO-namerakaongen211125.zip`
  - English voice: `TETO-English-150401.zip`
  - Past continuous experiment: `TETO-renzokubeta-091020.zip`
  - New Lite: `TETOLite081222.zip`
  - tetovoice 2R6: `tetovoice-2R6.zip`
  - ameyama (飴屋調整版): `TETO-ameya-20080731.zip`
  - Extra (巻き舌): `TETO-extra-100619.zip`
- **Terms of use**: See the UTAU "音源利用規約" (Usage Terms) at <https://kasaneteto.jp/guideline/voice.html>.

### 2. CHiAKi (OpenUtau-chiaki) — Free multilingual DiffSinger voicebank
- **Character**: CHiAKi (千亞紀), singer Suzukaze Chiaki.
- **Source**: Built from the voice of Suzukaze Chiaki; includes phonemizers for 28 languages.
- **Languages**: Japanese, English, Chinese, Korean, French, Spanish, Italian, Portuguese, German, Russian, Polish, Ukrainian, Thai, Finnish, Latin (Ecclesiastical).
- **Commercial use**: **Yes** — "Songs you make with her can be used commercially."
- **Download**: `Chiaki.zip` on Hugging Face: <https://huggingface.co/chiakic/chiaki-diffsinger/resolve/main/Chiaki.zip>

### 3. Chiaki UTAU (Japanese CV + VCV)
- **Engine**: UTAU native library.
- **Languages**: Japanese (CV), Japanese (VCV).
- **Commercial use**: **Yes** — "Works made with it may be used and sold commercially" with credit ("Vocal: Chiaki").
- **Download**: 
  - Single-sound CV: `Chiaki_UTAU_CV_tandoku_v1.2.zip` (15 MB): https://huggingface.co/chiakic/chiaki-utau/resolve/main/Chiaki_UTAU_CV_tandoku_v1.2.zip
  - VCV continuous: `Chiaki_UTAU_VCV_renzoku_v1.2.zip` (77 MB): https://huggingface.co/chiakic/chiaki-utau/resolve/main/Chiaki_UTAU_VCV_renzoku_v1.2.zip

### 4. Defoko (デフォ子) — Default UTAU voicebank
- **Source**: Comes bundled with the official UTAU software download.
- **Languages**: Japanese (default).
- **License**: Free (included with UTAU).
- **Download**: Bundled with UTAU from <https://utau.jp> (official site).

### 5. Joule-EN-CVVC-beta (CoolJoule) — English CVVC UTAU voicebank
- **License**: CC0-1.0 (public domain) — free for commercial use.
- **Description**: English X-SAMPA CVVC voicebank for UTAU.
- **Download**: https://github.com/CoolJoule/Joule-EN-CVVC-beta/releases/download/2026.12.17/Joule-EN-CVVC-beta.zip

### 6. LIEE-ENGLISH-ARPASING (julieraptor) — English ARPASING UTAU voicebank
- **Description**: English ARPASING UTAU voicebank with various pitches and expressions.
- **Download**: https://github.com/julieraptor/LIEE-ENGLISH-ARPASING/releases/download/v1.0/LIEE.English.li-e.zip
- **Terms**: Check [LIEE Terms of Use](https://github.com/julieraptor/LIEE-ENGLISH-ARPASING) for commercial use details (currently indicates permission required for commercial use).

### 7. GeminiChan — UTAU VCV voicebank
- **Engine**: Gemini UTAU VCV.
- **Language**: Japanese (Gemini style).
- **Commercial use**: Free (no stated restriction).
- **Download**: `GeminiChan.zip` raw: <https://github.com/kittohittodayo/GeminiChan/blob/main/GeminiChan.zip>

### 8. Heigao-Clank / kuro-voicebank
- **Name**: kuro-voicebank (黒声源).
- **Language**: Japanese.
- **Commercial use**: Free.
- **Download**: <https://github.com/Heigao-Clank/kuro-voicebank>

### 9. YKoF-CALm / fnf-genshin-utau-voicebanks
- **Name**: Genshin Crossover modpack voicebanks.
- **Language**: Japanese, English, etc. (Genshin Impact).
- **Commercial use**: Free for modpack/crossover use.
- **Download**: <https://github.com/YKoF-CALm/fnf-genshin-utau-voicebanks>

### 10. Atouu Recorder app voicebank (`rekuta`)
- **App**: atouu/rekuta (ATOUU recorder app).
- **Language**: Japanese.
- **Commercial use**: Free (app-only).
- **Download**: <https://github.com/atouu/rekuta>

---

## Notes on licensing
- **Kasane Teto**: Not under strict CC; commercial use needs separate license from Crypton Future Media.
- **CHiAKi**: Free commercial with attribution.
- **Chiaki UTAU**: Free commercial with credit ("Vocal: Chiaki").
- **Joule-EN-CVVC-beta**: CC0-1.0 — completely free for commercial use.
- **LIEE-ENGLISH-ARPASING**: Free download, check terms for commercial use.
- **Defoko**: Comes with UTAU — free but verify licensing on utau.jp.
- **Always check**: Each repository's LICENSE.txt and download page for the latest terms.

*Generated for godot-tetris docs/assets/voicebanks. Check each repository's LICENSE.txt and the linked guideline pages for the latest terms.*