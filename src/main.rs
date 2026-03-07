mod field_model;
use eframe::egui;
use field_model::*;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "Flower Sweeper",
        native_options,
        Box::new(|_|
            Box::new(FlowerFieldApp::default())))
}

impl eframe::App for FlowerFieldApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.state {
                GameState::Playing => ui.heading("Flower Sweeper"),
                GameState::Won => ui.heading(egui::RichText::new("✨ YOU WON! ✨").color(egui::Color32::GREEN)),
                GameState::Lost => ui.heading(egui::RichText::new("💥 GAME OVER 💥").color(egui::Color32::RED)),
            };
            ui.add_space(10.0);
            self.render_grid(ui);
            ui.add_space(20.0);
            self.render_controls(ui);
        });
    }
}

impl FlowerFieldApp {
    fn render_grid(&mut self, ui: &mut egui::Ui) {
        egui::Grid::new("neighbor_grid")
            .spacing([5.0, 5.0])
            .show(ui, |ui| {
                for r in 0..self.height {
                    for c in 0..self.width {
                        self.render_cell(ui, r, c);
                    }
                    ui.end_row();
                }
            });
    }

    fn render_cell(&mut self, ui: &mut egui::Ui, r: usize, c: usize) {
        let idx = self.get_idx(r, c);
        let label = self.get_cell_label(idx);
        let btn_color = self.get_cell_color(idx);
        let text = egui::RichText::new(label)
            .color(egui::Color32::BLACK)
            .strong();

        let btn = egui::Button::new(text).min_size([40.0, 40.0].into()).fill(btn_color);

        let response = ui.add(btn);

        if response.clicked() {
            self.handle_click(r, c, Some(ClickKind::Reveal));
        } else if response.secondary_clicked() {
            self.handle_click(r, c, Some(ClickKind::Mark))
        }
    }
    fn render_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Reset Field").clicked() {
                *self = Self::default();
            }
            if ui.button("Reveal All").clicked() {
                self.show_field.fill(true);
            }
            let flower_count = self.flower_presence.iter().filter(|&&is_flower| is_flower).count();
            let marked_count = self.marked.iter().filter(|&&is_marked| is_marked).count();
            ui.label(
                egui::RichText::new(format!("🌸 Total Flowers: {}", flower_count)).strong()
            );
            ui.label(
                egui::RichText::new(format!("🌸 Marked flowers: {}", marked_count)).strong()
            )

        });
    }
}
