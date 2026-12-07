use std::fs;
use std::io::Write;

fn main() {
    fs::create_dir_all("assets").unwrap();

    // Generate a simple valid WAV file (silent or simple tone/noise) as place.wav and flip.wav
    // A WAV file header + minimal PCM data
    let sample_rate: u32 = 22050;
    let duration_secs = 0.1;
    let num_samples = (sample_rate as f32 * duration_secs) as usize;
    let data_size = (num_samples * 2) as u32; // 16-bit mono
    let file_size = 36 + data_size;

    let mut buffer = Vec::new();
    // RIFF header
    buffer.extend_from_slice(b"RIFF");
    buffer.extend_from_slice(&file_size.to_le_bytes());
    buffer.extend_from_slice(b"WAVE");

    // fmt subchunk
    buffer.extend_from_slice(b"fmt ");
    buffer.extend_from_slice(&16u32.to_le_bytes()); // Subchunk1Size (16 for PCM)
    buffer.extend_from_slice(&1u16.to_le_bytes());  // AudioFormat (1 for PCM)
    buffer.extend_from_slice(&1u16.to_le_bytes());  // NumChannels (1 for Mono)
    buffer.extend_from_slice(&sample_rate.to_le_bytes());
    let byte_rate = sample_rate * 2;
    buffer.extend_from_slice(&byte_rate.to_le_bytes());
    buffer.extend_from_slice(&2u16.to_le_bytes());  // BlockAlign
    buffer.extend_from_slice(&16u16.to_le_bytes()); // BitsPerSample

    // data subchunk
    buffer.extend_from_slice(b"data");
    buffer.extend_from_slice(&data_size.to_le_bytes());

    for i in 0..num_samples {
        let t = i as f32 / sample_rate as f32;
        // Simple click/thud decay
        let sample = (32767.0 * (t * 400.0 * std::f32::consts::PI).sin() * (1.0 - t / duration_secs)) as i16;
        buffer.extend_from_slice(&sample.to_le_bytes());
    }

    fs::write("assets/place.wav", &buffer).unwrap();
    fs::write("assets/flip.wav", &buffer).unwrap();

    println!("Sound assets generated successfully!");
}
