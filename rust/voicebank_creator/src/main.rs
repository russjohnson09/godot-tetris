//! Voicebank Creator Library & GUI
//! Allows selecting a microphone, displaying a VCCV / Arpasing recitation list,
//! recording samples to individual WAV files, and exporting an oto.ini file.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use eframe::egui;
use std::fs::{create_dir_all, File};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Standard Arpasing / VCCV English Phonetic Recitation List (subset for demo/practical use)
pub const RECITATION_LIST: &[&str] = &[
    "a", "e", "i", "o", "u", "b a", "b e", "b i", "b o", "b u", "d a", "d e", "d i", "d o", "d u",
    "f a", "f e", "f i", "f o", "f u", "g a", "g e", "g i", "g o", "g u", "h a", "h e", "h i",
    "h o", "h u", "j a", "j e", "j i", "j o", "j u", "k a", "k e", "k i", "k o", "k u", "l a",
    "l e", "l i", "l o", "l u", "m a", "m e", "m i", "m o", "m u", "n a", "n e", "n i", "n o",
    "n u", "p a", "p e", "p i", "p o", "p u", "r a", "r e", "r i", "r o", "r u", "s a", "s e",
    "s i", "s o", "s u", "t a", "t e", "t i", "t o", "t u", "v a", "v e", "v i", "v o", "v u",
    "w a", "w e", "w i", "w o", "w u", "y a", "y e", "y i", "y o", "y u", "z a", "z e", "z i",
    "z o", "z u",
];

/// Recorded sample data container
pub struct RecordedSample {
    pub lyric: String,
    pub filename: String,
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

pub struct VoicebankProject {
    pub output_dir: PathBuf,
    pub output_dir_str: String,
    pub recitations: Vec<String>,
    pub current_index: usize,
    pub recorded: Vec<RecordedSample>,
    pub is_recording: bool,
    pub audio_buffer: Arc<Mutex<Vec<f32>>>,
    pub active_stream: Option<cpal::Stream>,
    pub status: String,
}

impl Default for VoicebankProject {
    fn default() -> Self {
        Self::new()
    }
}

impl VoicebankProject {
    pub fn new() -> Self {
        let dir = std::env::temp_dir().join("my_custom_voicebank");
        let dir_str = dir.to_string_lossy().to_string();
        Self {
            output_dir: dir,
            output_dir_str: dir_str,
            recitations: RECITATION_LIST.iter().map(|s| s.to_string()).collect(),
            current_index: 0,
            recorded: Vec::new(),
            is_recording: false,
            audio_buffer: Arc::new(Mutex::new(Vec::new())),
            active_stream: None,
            status: "Ready to record custom voicebank.".to_string(),
        }
    }

    /// Trim silence from left and right of samples based on a threshold
    pub fn trim_silence(&mut self, threshold: f32) {
        for rec in &mut self.recorded {
            let mut start = 0;
            while start < rec.samples.len() && rec.samples[start].abs() < threshold {
                start += 1;
            }
            let mut end = rec.samples.len();
            while end > start && rec.samples[end - 1].abs() < threshold {
                end -= 1;
            }
            if start < end {
                rec.samples = rec.samples[start..end].to_vec();
            } else {
                rec.samples.clear();
            }
        }
        self.status = "Trimmed silence from all recorded samples.".to_string();
    }

    /// Playback current recitation or recorded sample
    pub fn play_current(&self) {
        let lyric = &self.recitations[self.current_index];
        if let Some(rec) = self.recorded.iter().find(|r| r.lyric == *lyric) {
            let samples = rec.samples.clone();
            let sample_rate = rec.sample_rate;
            std::thread::spawn(move || {
                if let Ok(device_sink) = rodio::DeviceSinkBuilder::open_default_sink() {
                    let player = rodio::Player::connect_new(device_sink.mixer());
                    let source = rodio::buffer::SamplesBuffer::new(
                        rodio::ChannelCount::MIN,
                        rodio::SampleRate::new(sample_rate).unwrap_or(rodio::SampleRate::MIN),
                        samples,
                    );
                    player.append(source);
                    player.sleep_until_end();
                }
            });
        }
    }

    /// Save the voicebank and generate oto.ini
    pub fn save_bank(&mut self) -> Result<(), String> {
        self.output_dir = PathBuf::from(&self.output_dir_str);
        create_dir_all(&self.output_dir).map_err(|e| e.to_string())?;

        let oto_path = self.output_dir.join("oto.ini");
        let mut oto_file = BufWriter::new(File::create(&oto_path).map_err(|e| e.to_string())?);

        for rec in &self.recorded {
            let wav_path = self.output_dir.join(&rec.filename);

            let spec = hound::WavSpec {
                channels: 1,
                sample_rate: rec.sample_rate,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            };

            let mut writer =
                hound::WavWriter::create(&wav_path, spec).map_err(|e| e.to_string())?;
            for &sample in &rec.samples {
                let scaled = (sample * 32767.0).clamp(-32768.0, 32767.0) as i16;
                writer.write_sample(scaled).map_err(|e| e.to_string())?;
            }
            writer.finalize().map_err(|e| e.to_string())?;

            writeln!(
                oto_file,
                "{}={},0.0,50.0,-50.0,25.0,10.0",
                rec.filename, rec.lyric
            )
            .map_err(|e| e.to_string())?;
        }

        oto_file.flush().map_err(|e| e.to_string())?;
        self.status = format!("Successfully exported voicebank to {:?}", self.output_dir);
        Ok(())
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("Custom Voicebank Creator"),
        ..Default::default()
    };
    eframe::run_native(
        "Custom Voicebank Creator",
        options,
        Box::new(|_cc| Ok(Box::new(VoicebankCreatorApp::new()))),
    )
}

struct VoicebankCreatorApp {
    project: VoicebankProject,
    devices: Vec<String>,
    selected_device_idx: usize,
    host: cpal::Host,
}

impl VoicebankCreatorApp {
    fn new() -> Self {
        let host = cpal::default_host();
        let devices = match host.input_devices() {
            Ok(iter) => iter
                .map(|d| {
                    d.description()
                        .map(|desc| desc.name().to_string())
                        .unwrap_or_else(|_| "Unknown Device".to_string())
                })
                .collect(),
            Err(_) => vec!["Default Microphone".to_string()],
        };

        Self {
            project: VoicebankProject::new(),
            devices,
            selected_device_idx: 0,
            host,
        }
    }

    fn start_recording(&mut self) {
        let devices = match self.host.input_devices() {
            Ok(d) => d.collect::<Vec<_>>(),
            Err(e) => {
                self.project.status = format!("Error listing input devices: {e}");
                return;
            }
        };

        if devices.is_empty() {
            self.project.status = "Error: No microphone input devices found.".to_string();
            return;
        }

        let device = match devices.get(self.selected_device_idx) {
            Some(d) => d,
            None => &devices[0],
        };

        let config = match device.default_input_config() {
            Ok(c) => c,
            Err(e) => {
                self.project.status = format!("Error getting default input config: {e}");
                return;
            }
        };

        let channels = config.channels() as usize;
        let stream_config = config.config();

        let buffer = self.project.audio_buffer.clone();
        buffer.lock().unwrap().clear();

        let err_fn = move |err| {
            eprintln!("An error occurred on stream: {err}");
        };

        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_input_stream(
                stream_config,
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    let mut buf = buffer.lock().unwrap();
                    for frame in data.chunks(channels) {
                        buf.push(frame[0]);
                    }
                },
                err_fn,
                None,
            ),
            cpal::SampleFormat::I16 => device.build_input_stream(
                stream_config,
                move |data: &[i16], _: &cpal::InputCallbackInfo| {
                    let mut buf = buffer.lock().unwrap();
                    for frame in data.chunks(channels) {
                        buf.push(frame[0] as f32 / 32768.0);
                    }
                },
                err_fn,
                None,
            ),
            cpal::SampleFormat::U16 => device.build_input_stream(
                stream_config,
                move |data: &[u16], _: &cpal::InputCallbackInfo| {
                    let mut buf = buffer.lock().unwrap();
                    for frame in data.chunks(channels) {
                        buf.push((frame[0] as f32 - 32768.0) / 32768.0);
                    }
                },
                err_fn,
                None,
            ),
            _ => {
                self.project.status = "Unsupported sample format".to_string();
                return;
            }
        };

        match stream {
            Ok(s) => {
                if let Err(e) = s.play() {
                    self.project.status = format!("Error starting stream: {e}");
                    return;
                }
                self.project.active_stream = Some(s);
                self.project.is_recording = true;
                self.project.status = format!(
                    "Recording recitation: {:?}",
                    self.project.recitations[self.project.current_index]
                );
            }
            Err(e) => {
                self.project.status = format!("Error building input stream: {e}");
            }
        }
    }

    fn stop_recording(&mut self) {
        if !self.project.is_recording {
            return;
        }

        self.project.active_stream = None;
        self.project.is_recording = false;

        let samples = {
            let buf = self.project.audio_buffer.lock().unwrap();
            buf.clone()
        };

        let lyric = self.project.recitations[self.project.current_index].clone();
        let filename = format!("{}.wav", lyric.replace(' ', "_"));

        self.project.recorded.retain(|r| r.lyric != lyric);
        self.project.recorded.push(RecordedSample {
            lyric: lyric.clone(),
            filename,
            samples,
            sample_rate: 44100,
        });

        self.project.status = format!("Recorded sample for {:?} successfully!", lyric);
    }
}

impl eframe::App for VoicebankCreatorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Custom Voicebank Creator (VCCV / Arpasing)");
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Microphone Device:");
                let current_name = self
                    .devices
                    .get(self.selected_device_idx)
                    .cloned()
                    .unwrap_or_else(|| "Default".to_string());
                egui::ComboBox::from_label("")
                    .selected_text(current_name)
                    .show_ui(ui, |ui| {
                        for (i, device) in self.devices.iter().enumerate() {
                            ui.selectable_value(&mut self.selected_device_idx, i, device);
                        }
                    });
            });

            ui.horizontal(|ui| {
                ui.label("Output Directory:");
                ui.text_edit_singleline(&mut self.project.output_dir_str);
                if ui.button("Browse...").clicked() {
                    if let Some(path) = rfd::FileDialog::new().pick_folder() {
                        self.project.output_dir = path.clone();
                        self.project.output_dir_str = path.to_string_lossy().to_string();
                    }
                }
            });

            ui.add_space(10.0);
            ui.heading("Recitation List (VCCV / Arpasing)");

            if !self.project.recitations.is_empty() {
                let current_lyric = &self.project.recitations[self.project.current_index];
                ui.group(|ui| {
                    ui.label(format!(
                        "Item {} of {}:",
                        self.project.current_index + 1,
                        self.project.recitations.len()
                    ));
                    ui.colored_label(
                        egui::Color32::LIGHT_BLUE,
                        egui::RichText::new(current_lyric).size(32.0),
                    );
                });

                ui.horizontal(|ui| {
                    if ui.button("Previous Recitation").clicked() && self.project.current_index > 0
                    {
                        self.project.current_index -= 1;
                    }
                    if ui.button("Next Recitation").clicked()
                        && self.project.current_index < self.project.recitations.len() - 1
                    {
                        self.project.current_index += 1;
                    }
                });

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if !self.project.is_recording {
                        if ui.button("Start Recording").clicked() {
                            self.start_recording();
                        }
                    } else {
                        if ui.button("Stop Recording").clicked() {
                            self.stop_recording();
                        }
                    }
                    if ui.button("Play Recorded").clicked() {
                        self.project.play_current();
                    }
                    if ui.button("Trim Silence (Threshold 0.02)").clicked() {
                        self.project.trim_silence(0.02);
                    }
                });

                // Draw simple amplitude wave
                ui.add_space(5.0);
                ui.label("Live/Recorded Amplitude Wave:");
                let (response, painter) = ui.allocate_painter(
                    egui::Vec2::new(ui.available_width(), 100.0),
                    egui::Sense::hover(),
                );
                let rect = response.rect;
                painter.rect_filled(rect, 0.0, egui::Color32::from_gray(30));

                let samples = if self.project.is_recording {
                    self.project.audio_buffer.lock().unwrap().clone()
                } else {
                    let lyric = &self.project.recitations[self.project.current_index];
                    self.project
                        .recorded
                        .iter()
                        .find(|r| r.lyric == *lyric)
                        .map(|r| r.samples.clone())
                        .unwrap_or_default()
                };

                if !samples.is_empty() {
                    let len = samples.len();
                    let width = rect.width();
                    let mid_y = rect.center().y;
                    let step = (len as f32 / width).ceil() as usize;
                    let step = if step == 0 { 1 } else { step };

                    let mut points = Vec::new();
                    for (i, chunk) in samples.chunks(step).enumerate() {
                        if i as f32 >= width {
                            break;
                        }
                        let max_val = chunk.iter().fold(0.0f32, |a, &b| a.max(b.abs()));
                        let x = rect.min.x + i as f32;
                        let y_offset = max_val * (rect.height() * 0.45);
                        points.push(egui::pos2(x, mid_y - y_offset));
                    }
                    for (i, chunk) in samples.chunks(step).enumerate().rev() {
                        if i as f32 >= width {
                            continue;
                        }
                        let max_val = chunk.iter().fold(0.0f32, |a, &b| a.max(b.abs()));
                        let x = rect.min.x + i as f32;
                        let y_offset = max_val * (rect.height() * 0.45);
                        points.push(egui::pos2(x, mid_y + y_offset));
                    }

                    if !points.is_empty() {
                        painter.add(egui::Shape::convex_polygon(
                            points,
                            egui::Color32::LIGHT_GREEN,
                            egui::Stroke::new(1.0_f32, egui::Color32::GREEN),
                        ));
                    }
                }
            }

            ui.add_space(15.0);
            ui.separator();
            ui.heading("Export Voicebank & oto.ini Generator");
            if ui.button("Export WAVs & oto.ini").clicked() {
                if let Err(e) = self.project.save_bank() {
                    self.project.status = format!("Export failed: {e}");
                }
            }

            ui.add_space(10.0);
            ui.label(format!("Status: {}", self.project.status));
            ui.label(format!(
                "Total Recorded Samples: {}",
                self.project.recorded.len()
            ));
        });
    }
}
