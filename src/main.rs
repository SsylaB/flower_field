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
    marked: Vec<bool>,
    first_click:bool, //track initial explosion
}

enum ClickKind {
    Reveal,
    Mark,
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
            marked:vec![false; size],
            first_click : true,
        }
    }
    fn handle_click(&mut self, r : usize, c : usize, kind : Option<ClickKind>) {
        let idx = r * self.width + c;

        if self.first_click {
            self.flower_presence = create_garden(self.width, self.height, idx);
            self.neighbors = annotate(&self.flower_presence, self.width, self.height);
            self.first_click = false;
        }

        match kind.unwrap_or(ClickKind::Reveal) {
            ClickKind::Reveal => self.reveal_cell(r, c),
            ClickKind::Mark => self.marked[idx] = !self.marked[idx],
        }
    }
    fn reveal_cell(&mut self, r : usize, c : usize) {
        let idx = r * self.width + c;
        if self.show_field[idx] { return; }

        self.show_field[idx] = true;
        if self.neighbors[idx] == 0 && !self.flower_presence[idx] && !self.first_click {
            for dr in -1..=1 {
                for dc in -1..=1 {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;
                    if nr >= 0 && nr < self.height as isize &&
                        nc >= 0 && nc < self.width as isize {
                        self.reveal_cell(nr as usize, nc as usize);
                    }
                }
            }
        }
    }
    fn get_heatmap_color(&self, neighbors: i16) -> egui::Color32 {
        let hex = match neighbors {
            -2 => "#9663a6", // Marked
            -1 => "#caa6b3", // Flower
            0 => "#858585", //#644d4d
            1 => "#b0d8a8",
            2 => "#91af79",
            3 => "#ccaa65",
            4 => "#a84e31",
            5 => "#b03f3b",
            _ => "#b4466d",
        };

        // from_hex returns a Result, so we use unwrap_or to provide a fallback color
        egui::Color32::from_hex(hex).unwrap_or(egui::Color32::WHITE)
    }
}


impl Default for FlowerFieldApp {
    fn default() -> Self {
        Self::new(20,15)
    }
}

impl eframe::App for FlowerFieldApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Flower Field Game");
            ui.add_space(20.0);
            egui::Grid::new("neighbor_grid")
                .spacing([5.0, 5.0])
                .show(ui, |ui| {
                    // TODO : summarize showing info into one function
                    for r in 0..self.height {
                        for c in 0..self.width {
                            let idx = r * self.width + c;
                            let is_revealed = self.show_field[idx];
                            let is_marked = self.marked[idx];
                            let label = if is_revealed {
                                if self.flower_presence[idx] { "🌸".to_string() }
                                else { self.neighbors[idx].to_string() }
                            } else if is_marked {
                                "🌸".to_string()
                            } else {
                                " ".to_string()
                            };
                            let btn_color = if is_revealed {
                                self.get_heatmap_color(self.neighbors[idx])
                            } else if is_marked {
                                self.get_heatmap_color(-2)
                            } else {
                                egui::Color32::from_gray(60) // Dark gray for hidden cells
                            };

                            let text = egui::RichText::new(label)
                                .color(egui::Color32::BLACK)
                                .strong();

                            let btn = egui::Button::new(text).min_size([40.0, 40.0].into()).fill(btn_color);

                            let response = ui.add(btn);
                            if response.clicked() {
                                println!("Clicked!");
                                if !self.marked[idx] {
                                    self.handle_click(r, c, Some(ClickKind::Reveal));
                                }
                            } else if response.secondary_clicked() {
                                println!("Secondary Clicked!");
                                if !self.show_field[idx] {
                                    self.handle_click(r, c, Some(ClickKind::Mark))
                                }
                            }

                        }
                        ui.end_row();
                    }
                });

            // Controls at bottom
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                if ui.button("Reset Field").clicked() {
                    *self = Self::default();
                }
                if ui.button("Reveal All").clicked() {
                    self.show_field = vec![true; self.width * self.height];
                }
            });
        });
    }
}

