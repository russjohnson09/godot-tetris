// Build scripts are allowed to panic on failure - if asset generation
// fails, the build should fail loudly rather than silently continue.
// This is a documented exception per docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD.
#![allow(clippy::unwrap_used)]

fn generate_wav(freqs: &[f32], note_duration: f32) -> Vec<u8> {
    let sample_rate = 44100;
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut cursor = std::io::Cursor::new(Vec::new());
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec).unwrap();
        let num_samples_per_note = (sample_rate as f32 * note_duration) as usize;
        for &frequency in freqs {
            for i in 0..num_samples_per_note {
                let t = i as f32 / sample_rate as f32;
                let envelope = 1.0 - (i as f32 / num_samples_per_note as f32);
                let sine = (t * frequency * std::f32::consts::TAU).sin();
                let value = (sine * (i16::MAX as f32 / 4.0) * envelope) as i16;
                writer.write_sample(value).unwrap();
            }
        }
        writer.finalize().unwrap();
    }
    cursor.into_inner()
}

fn main() {
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let current_dir = std::path::PathBuf::from(".");

    let sound_1 = generate_wav(&[523.25, 659.25], 0.08);
    let sound_2 = generate_wav(&[523.25, 659.25, 783.99], 0.08);
    let sound_3 = generate_wav(&[523.25, 659.25, 783.99, 1046.50], 0.08);
    let sound_4 = generate_wav(&[523.25, 659.25, 783.99, 1046.50, 1318.51], 0.1);
    let game_over = generate_wav(&[220.0, 196.0, 164.81, 130.81], 0.35);
    let anticipatory = generate_wav(&[440.0, 554.37, 659.25, 880.0], 0.1);

    for dir in &[out_dir, current_dir] {
        std::fs::write(dir.join("sound_1.wav"), &sound_1).unwrap();
        std::fs::write(dir.join("sound_2.wav"), &sound_2).unwrap();
        std::fs::write(dir.join("sound_3.wav"), &sound_3).unwrap();
        std::fs::write(dir.join("sound_4.wav"), &sound_4).unwrap();
        std::fs::write(dir.join("game_over.wav"), &game_over).unwrap();
        std::fs::write(dir.join("anticipatory.wav"), &anticipatory).unwrap();
    }

    println!("cargo:rerun-if-changed=build.rs");
}
