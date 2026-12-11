//! `loss_gui` — an egui GUI for Loss with window title "Loss".

use eframe::egui;

struct LossApp;

impl eframe::App for LossApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.vertical_centered(|ui| {
            ui.add_space(20.0);
            ui.heading("Loss");
            ui.add_space(20.0);

            ui.group(|ui| {
                ui.add_space(10.0);
                let art = loss::loss_ascii();
                ui.label(
                    egui::RichText::new(art)
                        .family(egui::FontFamily::Monospace)
                        .size(24.0),
                );
                ui.add_space(10.0);
            });

            ui.add_space(20.0);
            ui.label("A minimalist interpretation of Tim Buckley's magnum opus.");
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 450.0])
            .with_title("Loss"),
        ..Default::default()
    };
    eframe::run_native(
        "Loss",
        options,
        Box::new(|_cc| Ok(Box::new(LossApp))),
    )
}
