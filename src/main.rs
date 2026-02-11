use eframe::egui;
use flower_field::{create_garden, show_state, annotate};

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "Flower Field Game",
        native_options,
        Box::new(|_|
            Box::new(FlowerFieldApp::default())))
}

struct FlowerFieldApp {
    // A 5x5 grid representing flowers
    show_field: [[bool; 5]; 5],
    flower_presence : [[bool; 5]; 5],
    neighbors: [[i16; 5]; 5],
}

impl Default for FlowerFieldApp {
    fn default() -> Self {
        let flower_presence = create_garden();
        Self {
            show_field: [[false; 5]; 5],
            flower_presence,
            neighbors : annotate(flower_presence)
        }
    }
}

impl eframe::App for FlowerFieldApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Flower Field Game");
            ui.add_space(20.0);

            // Create a grid layout
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.heading("Flower Field");
                    ui.add_space(18.0);
                    egui::Grid::new("flower_grid")
                        .spacing([10.0, 10.0])
                        .show(ui, |ui| {
                            for r in 0..5 {
                                for c in 0..5 {
                                    // Determine label based on state
                                    let flower_present = self.flower_presence[r][c];
                                    let label = if self.show_field[r][c] { show_state(flower_present)} else { " " };

                                    // If button is clicked, toggle the flower
                                    if ui.add(egui::Button::new(label).min_size([40.0, 40.0].into())).clicked() {
                                        self.show_field[r][c] = !self.show_field[r][c];
                                    }
                                }
                                ui.end_row();
                            }
                        });
                });
                ui.add_space(30.0);
                ui.vertical(|ui| {
                    ui.heading("Neighbor Field");
                    ui.add_space(18.0);
                    egui::Grid::new("neighbor_grid")
                        .spacing([10.0, 10.0])
                        .show(ui, |ui| {
                            for r in 0..5 {
                                for c in 0..5 {
                                    let neighbor = self.neighbors[r][c];
                                    let label = if self.show_field[r][c] {
                                        neighbor.to_string()
                                    } else {
                                        " ".to_string()
                                    };

                                    if ui.add(egui::Button::new(label).min_size([40.0, 40.0].into())).clicked() {
                                        self.show_field[r][c] = !self.show_field[r][c];
                                    }
                                }
                                ui.end_row();
                            }
                        });
                });
            });

            // Controls at bottom
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                if ui.button("Reset Field").clicked() {
                    *self = Self::default();
                }
                if ui.button("Debug").clicked() {
                    self.show_field = [[true; 5]; 5];
                }
            });
        });
    }
}

