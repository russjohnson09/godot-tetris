//! OGG Vorbis → WAV conversion for the `ogg-to-wav` subcommand.
//!
//! Godot does not decode Vorbis when a stream is `preload()`ed — the
//! decode happens on the mixer thread while the sound plays — so the
//! repo commits short sound effects as 16-bit PCM WAV instead (see
//! `docs/technical/GODOT_AUDIO_OGG_VS_WAV.MD`). This module is the
//! portable replacement for `ffmpeg -i in.ogg -acodec pcm_s16le
//! out.wav`: `lewton` decodes the Vorbis stream and `hound` writes the
//! WAV, so the conversion runs anywhere cargo does.

use std::io::Cursor;
use std::path::{Path, PathBuf};

use lewton::inside_ogg::OggStreamReader;

/// First four bytes of every Ogg page; also serves as the container's
/// file signature.
const OGG_MAGIC: &[u8; 4] = b"OggS";

/// WAV path derived from an input path: same stem and directory, with
/// a `.wav` extension (`sfx/click.ogg` → `sfx/click.wav`).
pub fn wav_path_for(input: &Path) -> PathBuf {
    input.with_extension("wav")
}

/// Granule position of the last fully-parsed Ogg page: the number of
/// audio frames the stream is meant to produce. `lewton` only trims
/// the final packet to this position when an earlier audio page
/// already supplied a granule position, so a stream that fits in one
/// audio page decodes with a partial-block tail; callers should cap
/// output at this count to match the spec (and libsndfile) length.
fn last_page_granule_position(data: &[u8]) -> Option<u64> {
    let mut granule_position = None;
    let mut pos = 0;
    while pos + 27 <= data.len() && data[pos..pos + 4] == *OGG_MAGIC {
        let granule = i64::from_le_bytes(data[pos + 6..pos + 14].try_into().ok()?);
        let segments_end = pos + 27 + usize::from(data[pos + 26]);
        if segments_end > data.len() {
            break;
        }
        let body_len: usize = data[pos + 27..segments_end]
            .iter()
            .map(|&b| usize::from(b))
            .sum();
        if segments_end + body_len > data.len() {
            break;
        }
        granule_position = Some(granule);
        pos = segments_end + body_len;
    }
    u64::try_from(granule_position?).ok()
}

/// Silence-trimming settings for [`convert_ogg_to_wav_trimmed`].
#[derive(Clone, Copy, Debug)]
pub struct TrimConfig {
    /// Level below which a frame counts as silence, in dBFS
    /// (e.g. -35.0). Should sit above the source's noise floor.
    pub threshold_db: f64,
    /// Silence kept before the first frame above the threshold,
    /// so the transient's attack is not clipped.
    pub preroll_ms: u64,
    /// Silence kept after the last frame above the threshold, so
    /// the decay tail rings out naturally.
    pub tail_ms: u64,
}

impl Default for TrimConfig {
    fn default() -> Self {
        TrimConfig {
            threshold_db: -35.0,
            preroll_ms: 20,
            tail_ms: 100,
        }
    }
}

/// Decode the Ogg Vorbis stream at `input` into interleaved i16
/// samples plus the WAV spec they were decoded at.
fn decode_ogg_to_samples(input: &Path) -> Result<(hound::WavSpec, Vec<i16>), String> {
    let data =
        std::fs::read(input).map_err(|e| format!("could not read {}: {}", input.display(), e))?;
    if !data.starts_with(OGG_MAGIC) {
        return Err(format!(
            "not an Ogg file (missing OggS header): {}",
            input.display()
        ));
    }
    let frame_limit = last_page_granule_position(&data);

    let mut reader = OggStreamReader::new(Cursor::new(data)).map_err(|e| {
        format!(
            "could not read Ogg Vorbis headers in {}: {}",
            input.display(),
            e
        )
    })?;

    let spec = hound::WavSpec {
        channels: u16::from(reader.ident_hdr.audio_channels),
        sample_rate: reader.ident_hdr.audio_sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let channel_count = usize::from(spec.channels.max(1));
    let mut samples = Vec::new();
    let mut frames_written = 0u64;
    while let Some(mut packet) = reader
        .read_dec_packet_itl()
        .map_err(|e| format!("could not decode {}: {}", input.display(), e))?
    {
        if let Some(limit) = frame_limit {
            let frames_left = limit.saturating_sub(frames_written);
            if frames_left == 0 {
                break;
            }
            packet.truncate(frames_left as usize * channel_count);
        }
        frames_written += (packet.len() / channel_count) as u64;
        samples.extend(packet);
    }
    Ok((spec, samples))
}

fn write_wav(spec: hound::WavSpec, samples: &[i16], output: &Path) -> Result<(), String> {
    let mut writer = hound::WavWriter::create(output, spec)
        .map_err(|e| format!("could not create {}: {}", output.display(), e))?;
    for &sample in samples {
        writer
            .write_sample(sample)
            .map_err(|e| format!("could not write {}: {}", output.display(), e))?;
    }
    writer
        .finalize()
        .map_err(|e| format!("could not finalize {}: {}", output.display(), e))?;
    Ok(())
}

/// Peak absolute amplitude of one interleaved frame (all channels).
fn frame_peak(frame: &[i16]) -> i32 {
    frame.iter().map(|&s| i32::from(s).abs()).max().unwrap_or(0)
}

/// Drop leading and trailing silence from interleaved i16 samples,
/// keeping `preroll_ms`/`tail_ms` of quiet around the first/last
/// frame whose peak exceeds the threshold. Returns the sample
/// slice bounds to keep, or an error if nothing crosses the
/// threshold (fully silent input).
fn silence_trim_bounds(
    samples: &[i16],
    channels: usize,
    sample_rate: u32,
    config: &TrimConfig,
) -> Result<(usize, usize), String> {
    let threshold = (i32::from(i16::MAX) as f64 * 10f64.powf(config.threshold_db / 20.0)) as i32;
    let frame_len = channels.max(1);
    let frame_count = samples.len() / frame_len;

    let mut first_above = None;
    let mut last_above = None;
    for frame_idx in 0..frame_count {
        let peak = frame_peak(&samples[frame_idx * frame_len..(frame_idx + 1) * frame_len]);
        if peak > threshold {
            if first_above.is_none() {
                first_above = Some(frame_idx);
            }
            last_above = Some(frame_idx);
        }
    }
    let (Some(first), Some(last)) = (first_above, last_above) else {
        return Err(format!(
            "entire file is below the {:.1} dB silence threshold",
            config.threshold_db
        ));
    };

    let preroll_frames = (u64::from(sample_rate) * config.preroll_ms / 1000) as usize;
    let tail_frames = (u64::from(sample_rate) * config.tail_ms / 1000) as usize;
    let start_frame = first.saturating_sub(preroll_frames);
    let end_frame = (last + 1 + tail_frames).min(frame_count);
    Ok((start_frame * frame_len, end_frame * frame_len))
}

/// Decode the Ogg Vorbis stream at `input` and write it to `output`
/// as a 16-bit PCM WAV, keeping the stream's channel count and
/// sample rate.
pub fn convert_ogg_to_wav(input: &Path, output: &Path) -> Result<(), String> {
    let (spec, samples) = decode_ogg_to_samples(input)?;
    write_wav(spec, &samples, output)
}

/// Like [`convert_ogg_to_wav`], but trims leading and trailing
/// silence first — for one-shot sound effects whose OGG sources
/// carry hundreds of ms of dead air that would delay the audible
/// transient when played on a game event.
pub fn convert_ogg_to_wav_trimmed(
    input: &Path,
    output: &Path,
    config: &TrimConfig,
) -> Result<(), String> {
    let (spec, samples) = decode_ogg_to_samples(input)?;
    let channels = usize::from(spec.channels.max(1));
    let (start, end) =
        silence_trim_bounds(&samples, channels, spec.sample_rate, config)
            .map_err(|e| format!("{}: {}", input.display(), e))?;
    write_wav(spec, &samples[start..end], output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;

    fn fixture_path(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name)
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("script-tools-audio-{}", name));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn wav_path_replaces_extension() {
        assert_eq!(
            wav_path_for(Path::new("sfx/click.ogg")),
            PathBuf::from("sfx/click.wav")
        );
        assert_eq!(
            wav_path_for(Path::new("no_extension")),
            PathBuf::from("no_extension.wav")
        );
    }

    #[test]
    fn rejects_non_ogg_input() {
        let dir = temp_dir("reject");
        let input = dir.join("not-audio.txt");
        File::create(&input)
            .unwrap()
            .write_all(b"just some text")
            .unwrap();
        let err = convert_ogg_to_wav(&input, &dir.join("out.wav")).unwrap_err();
        assert!(err.contains("not an Ogg file"), "unexpected error: {}", err);
    }

    #[test]
    fn rejects_truncated_ogg() {
        let dir = temp_dir("truncated");
        let input = dir.join("truncated.ogg");
        File::create(&input).unwrap().write_all(OGG_MAGIC).unwrap();
        let err = convert_ogg_to_wav(&input, &dir.join("out.wav")).unwrap_err();
        assert!(
            err.contains("could not read Ogg Vorbis headers"),
            "unexpected error: {}",
            err
        );
    }

    #[test]
    fn decodes_vorbis_fixture_to_pcm_wav() {
        // tests/fixtures/tone.ogg: 0.1 s 440 Hz sine, mono, 8 kHz,
        // encoded with `ffmpeg -c:a libvorbis` (generated fixture).
        // Its last page carries granule position 800, so the WAV must
        // hold exactly 800 frames — not the 1024 the final packet
        // decodes to.
        let dir = temp_dir("decode");
        let output = dir.join("tone.wav");
        convert_ogg_to_wav(&fixture_path("tone.ogg"), &output).unwrap();

        let mut reader = hound::WavReader::open(&output).unwrap();
        let spec = reader.spec();
        assert_eq!(spec.channels, 1);
        assert_eq!(spec.sample_rate, 8000);
        assert_eq!(spec.bits_per_sample, 16);
        assert_eq!(spec.sample_format, hound::SampleFormat::Int);
        let samples: Vec<i16> = reader.samples::<i16>().map(|s| s.unwrap()).collect();
        assert_eq!(samples.len(), 800);
        assert!(samples.iter().any(|&s| s != 0), "decoded silence");
    }

    #[test]
    fn trim_bounds_keep_preroll_and_tail() {
        // 10 ms of silence, a 5 ms loud burst, 10 ms of silence at
        // 8 kHz mono: 80 + 40 + 80 frames.
        let mut samples = vec![0i16; 200];
        samples[80..120].fill(10_000);
        let (start, end) = silence_trim_bounds(
            &samples,
            1,
            8000,
            &TrimConfig {
                threshold_db: -35.0,
                preroll_ms: 2,
                tail_ms: 3,
            },
        )
        .unwrap();
        // first above = frame 80, preroll 16 frames -> 64;
        // last above = frame 119, +1 +24 tail -> 144.
        assert_eq!((start, end), (64, 144));
    }

    #[test]
    fn trim_bounds_clamp_to_file_edges() {
        // Loud from the very first frame: no leading cut possible.
        let samples = vec![10_000i16; 100];
        let (start, end) = silence_trim_bounds(
            &samples,
            1,
            8000,
            &TrimConfig {
                threshold_db: -35.0,
                preroll_ms: 20,
                tail_ms: 100,
            },
        )
        .unwrap();
        assert_eq!((start, end), (0, 100));
    }

    #[test]
    fn trim_bounds_reject_fully_silent() {
        let samples = vec![100i16; 400]; // ~-50 dBFS, below -35 dB
        let err = silence_trim_bounds(
            &samples,
            1,
            8000,
            &TrimConfig {
                threshold_db: -35.0,
                preroll_ms: 20,
                tail_ms: 100,
            },
        )
        .unwrap_err();
        assert!(err.contains("below the"), "unexpected error: {}", err);
    }

    #[test]
    fn trim_uses_peak_across_channels() {
        // Stereo: only the right channel crosses the threshold.
        let mut samples = vec![0i16; 80]; // 40 silent stereo frames
        samples[40..44].copy_from_slice(&[0, 10_000, 0, 0]); // frame 20 right ch
        let (start, end) = silence_trim_bounds(
            &samples,
            2,
            8000,
            &TrimConfig {
                threshold_db: -35.0,
                preroll_ms: 1, // 8 frames
                tail_ms: 1,
            },
        )
        .unwrap();
        // first above frame 20 -> start frame 12 -> sample 24;
        // last above frame 20 -> end frame 21+8=29 -> sample 58.
        assert_eq!((start, end), (24, 58));
    }
}
