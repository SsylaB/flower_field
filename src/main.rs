use eframe::egui;
use flower_field::{create_garden, annotate};

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "Flower Field Game",
        native_options,
        Box::new(|_|
            Box::new(FlowerFieldApp::default())))
}

struct FlowerFieldApp {
    // Use Vec object instead of fixed-size array 
    width: usize,
    height: usize,
    show_field: Vec<bool>,
    flower_presence : Vec<bool>,
    neighbors: Vec<i16>,
    first_click:bool, //track initial explosion
}

impl FlowerFieldApp {
    pub fn new(width : usize, height: usize) -> Self {
        let size = width * height;
        Self {
            width, 
            height,
            show_field:vec![false; size],
            flower_presence: vec![false; size],
            neighbors: vec![0; size],
            first_click : true,
        }
    }
    fn handle_click(&mut self, r : usize, c : usize) {
        let idx = r * self.width + c;

        if self.first_click {
            self.flower_presence = create_garden(self.width, self.height, idx);
            self.neighbors = annotate(&self.flower_presence, self.width, self.height);
            self.first_click = false;
        }
        self.reveal_cell(r,c);
    }
    fn reveal_cell(&mut self, r : usize, c : usize) {
        let idx = r * self.width + c;
        if self.show_field[idx] { return; }
        
        self.show_field[idx] = true;
        if self.neighbors[idx] == 0 && !self.flower_presence[idx] && !self.first_click {
            for dr in -1..=1 {
                for dc in -1..=1 {
                    let nr= r as isize + dr;
                    let nc= c as isize + dc;
                    if nr >= 0 && nr < self.height as isize &&
                            nc >= 0 && nc < self.width as isize {
                            self.reveal_cell(nr as usize, nc as usize);
                }
            }
        }
    }
}
}

impl Default for FlowerFieldApp {
    fn default() -> Self {
        Self::new(10,10)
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
                        .spacing([5.0, 5.0])
                        .show(ui, |ui| {
                            for r in 0..self.height {
                                for c in 0..self.width {
                                    let idx = r * self.width + c;
                                    // Determine label based on state
                                    let flower_present = self.flower_presence[idx];
                                    let is_revealed = self.show_field[idx];

                                    let label = if is_revealed { 
                                        if flower_present { "🌸".to_string() } else { "X".to_string() }
                                    } else { 
                                        " ".to_string()
                                    };

                                    // If button is clicked, toggle the flower
                                    if ui.add(egui::Button::new(label).min_size([40.0, 40.0].into())).clicked() {
                                        self.handle_click(r,c);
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
                        .spacing([5.0, 5.0])
                        .show(ui, |ui| {
                            // TODO : summarize showing info into one function
                            for r in 0..self.height {
                                for c in 0..self.width {
                                    let idx = r * self.width + c;
                                    let neighbor = self.neighbors[idx];
                                    let label = if self.show_field[idx] {
                                        neighbor.to_string()
                                    } else {
                                        " ".to_string()
                                    };

                                    if ui.add(egui::Button::new(label).min_size([40.0, 40.0].into())).clicked() {
                                        self.handle_click(r,c);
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
                if ui.button("Reveal All").clicked() {
                    self.show_field = vec![true; self.width * self.height];
            }});
        });
    }
}

