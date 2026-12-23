//! GUI binary for `straycat_wrapper`.
//!
//! Provides a voicebank selection, a real-time note player with keyboard support,
//! and a lyric tester.

use eframe::egui;
use std::path::{Path, PathBuf};
use straycat_wrapper::{ResampleParams, Resampler, StraycatResampler, Voicebank};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([700.0, 500.0])
            .with_title("Straycat Wrapper GUI"),
        ..Default::default()
    };
    eframe::run_native(
        "Straycat Wrapper GUI",
        options,
        Box::new(|_cc| Ok(Box::new(StraycatGuiApp::new()))),
    )
}

struct StraycatGuiApp {
    voicebank_path: String,
    bank: Option<Voicebank>,
    bank_status: String,
    straycat_path: String,
    lyric: String,
    pitch_name: String,
    tempo: f64,
    status_message: String,
}

impl StraycatGuiApp {
    fn new() -> Self {
        let mut voicebank_path = String::new();
        let mut bank = None;
        let mut bank_status = "No voicebank loaded. Point to a folder with oto.ini.".to_string();

        // Default to built-in voicebank if present
        let default_vb = PathBuf::from("rust/straycat_wrapper/masato_genki_retake");
        if default_vb.is_dir() {
            voicebank_path = default_vb.to_string_lossy().to_string();
            match Voicebank::load(&default_vb) {
                Ok(b) => {
                    bank = Some(b);
                    bank_status =
                        "Loaded default voicebank (masato_genki_retake) successfully!".to_string();
                }
                Err(e) => {
                    bank_status = format!("Error loading default voicebank: {e}");
                }
            }
        }

        let mut straycat_path = String::new();
        let default_straycat = PathBuf::from("straycat-rs.exe");
        if default_straycat.is_file() {
            straycat_path = default_straycat.to_string_lossy().to_string();
        } else {
            let alt_straycat = PathBuf::from("rust/straycat_wrapper/straycat-rs.exe");
            if alt_straycat.is_file() {
                straycat_path = alt_straycat.to_string_lossy().to_string();
            }
        }

        Self {
            voicebank_path,
            bank,
            bank_status,
            straycat_path,
            lyric: "a".to_string(),
            pitch_name: "C4".to_string(),
            tempo: 120.0,
            status_message: "Ready.".to_string(),
        }
    }

    fn load_bank(&mut self) {
        let path = PathBuf::from(&self.voicebank_path);
        match Voicebank::load(&path) {
            Ok(b) => {
                self.bank_status = "Loaded voicebank successfully!".to_string();
                self.bank = Some(b);
            }
            Err(e) => {
                self.bank_status = format!("Error loading voicebank: {e}");
                self.bank = None;
            }
        }
    }

    fn play_current_note(&mut self) {
        let bank = match &self.bank {
            Some(b) => b,
            None => {
                self.status_message = "Error: Load a voicebank first.".to_string();
                return;
            }
        };

        let midi = match straycat_wrapper::note_name_to_midi(&self.pitch_name) {
            Ok(m) => m,
            Err(e) => {
                self.status_message = format!("Invalid pitch: {e}");
                return;
            }
        };

        let resampler = match self.straycat_path.is_empty() {
            true => match StraycatResampler::find() {
                Ok(r) => r,
                Err(e) => {
                    self.status_message = format!("Resampler error: {e}");
                    return;
                }
            },
            false => StraycatResampler::new(&self.straycat_path),
        };

        let entry = match bank.entry(&self.lyric) {
            Some(e) => e,
            None => {
                self.status_message = format!("Voicebank does not have lyric {:?}", self.lyric);
                return;
            }
        };

        let src = bank.dir().join(&entry.file);
        if !src.is_file() {
            self.status_message = format!("Sample file missing: {:?}", entry.file);
            return;
        }

        let tmp_dir = std::env::temp_dir();
        let input_wav = tmp_dir.join("straycat_gui_in.wav");
        let output_wav = tmp_dir.join("straycat_gui_out.wav");

        if let Err(e) = std::fs::copy(&src, &input_wav) {
            self.status_message = format!("I/O error copying sample: {e}");
            return;
        }

        let params = ResampleParams {
            pitch_midi: midi,
            velocity: 100.0,
            flags: String::new(),
            offset_ms: entry.offset_ms,
            length_ms: 500.0,
            consonant_ms: entry.consonant_ms,
            cutoff_ms: entry.cutoff_ms,
            volume: 100.0,
            modulation: 0.0,
            tempo_bpm: self.tempo,
            pitchbend: "AA".to_string(),
        };

        if let Err(e) = resampler.render(&input_wav, &output_wav, &params) {
            self.status_message = format!("Render failed: {e}");
            return;
        }

        if let Err(e) = play_wav_file(&output_wav) {
            self.status_message = format!("Playback error: {e}");
        } else {
            self.status_message = format!(
                "Played lyric {:?} at pitch {}!",
                self.lyric, self.pitch_name
            );
        }
    }

    fn show(&mut self, ui: &mut egui::Ui) {
        ui.heading("Straycat Wrapper GUI");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Voicebank Dir:");
            ui.text_edit_singleline(&mut self.voicebank_path);
            if ui.button("Browse...").clicked() {
                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                    self.voicebank_path = path.to_string_lossy().to_string();
                    self.load_bank();
                }
            }
            if ui.button("Load Bank").clicked() {
                self.load_bank();
            }
        });
        ui.label(&self.bank_status);

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label("Straycat Executable:");
            ui.text_edit_singleline(&mut self.straycat_path);
            if ui.button("Browse...").clicked() {
                if let Some(path) = rfd::FileDialog::new().pick_file() {
                    self.straycat_path = path.to_string_lossy().to_string();
                }
            }
        });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label("Lyric / Alias:");
            ui.text_edit_singleline(&mut self.lyric);
        });

        ui.horizontal(|ui| {
            ui.label("Pitch:");
            ui.text_edit_singleline(&mut self.pitch_name);
            ui.label("Tempo (BPM):");
            ui.add(egui::DragValue::new(&mut self.tempo).range(40.0..=240.0));
        });

        ui.add_space(15.0);
        if ui.button("Play Note Realtime").clicked() {
            self.play_current_note();
        }

        ui.add_space(20.0);
        ui.heading("Virtual Keyboard / Quick Notes");
        ui.horizontal(|ui| {
            for (name, pitch) in [
                ("C4", "C4"),
                ("D4", "D4"),
                ("E4", "E4"),
                ("F4", "F4"),
                ("G4", "G4"),
                ("A4", "A4"),
                ("B4", "B4"),
                ("C5", "C5"),
            ] {
                if ui.button(name).clicked() {
                    self.pitch_name = pitch.to_string();
                    self.play_current_note();
                }
            }
        });

        ui.add_space(20.0);
        ui.label(format!("Status: {}", self.status_message));
    }
}

fn play_wav_file(path: &Path) -> Result<(), String> {
    use rodio::{Decoder, DeviceSinkBuilder};
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let sink = DeviceSinkBuilder::open_default_sink().map_err(|e| e.to_string())?;
    let source = Decoder::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    sink.mixer().add(source);
    std::thread::sleep(std::time::Duration::from_millis(600));
    Ok(())
}

impl eframe::App for StraycatGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
