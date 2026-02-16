use flower_field::{annotate, create_garden, get_neighbors};

const WIDTH : usize = 15;
const HEIGHT: usize = 10;

const COLOR_MARKED: egui::Color32 = egui::Color32::from_rgb(150, 99, 166);   // #9663a6
const COLOR_FLOWER: egui::Color32 = egui::Color32::from_rgb(202, 166, 179);   // #caa6b3
const COLOR_ZERO: egui::Color32   = egui::Color32::from_rgb(133, 133, 133);   // #858585
const COLOR_ONE: egui::Color32    = egui::Color32::from_rgb(176, 216, 168);   // #b0d8a8
const COLOR_TWO: egui::Color32    = egui::Color32::from_rgb(145, 175, 121);   // #91af79
const COLOR_THREE: egui::Color32  = egui::Color32::from_rgb(204, 170, 101);   // #ccaa65
const COLOR_FOUR: egui::Color32   = egui::Color32::from_rgb(168, 78, 49);     // #a84e31
const COLOR_FIVE: egui::Color32   = egui::Color32::from_rgb(176, 63, 59);     // #b03f3b
const COLOR_DEFAULT: egui::Color32 = egui::Color32::from_rgb(180, 70, 109);   // #b4466d

pub struct FlowerFieldApp {
    // Use Vec object instead of fixed-size array
    pub width: usize,
    pub height: usize,
    pub show_field: Vec<bool>,
    pub flower_presence : Vec<bool>,
    pub neighbors: Vec<i16>,
    pub marked: Vec<bool>,
    pub first_click:bool, //track initial explosion
    pub state:GameState,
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
            state : GameState::Playing,
        }
    }
    pub fn get_idx(&self, r: usize, c: usize) -> usize {
        r * self.width + c
    }
    pub fn handle_click(&mut self, r : usize, c : usize, kind : Option<ClickKind>) {
        // ignore all moves if game is over
        if !matches!(self.state, GameState::Playing) {
            return;
        }

        let idx = self.get_idx(r, c);

        if self.first_click {
            self.flower_presence = create_garden(self.width, self.height, idx);
            self.neighbors = annotate(&self.flower_presence, self.width, self.height);
            self.first_click = false;
        }

        match kind.unwrap_or(ClickKind::Reveal) {
            ClickKind::Reveal => {
                if !self.marked[idx] && !self.show_field[idx] {
                    if self.flower_presence[idx] {
                        self.state = GameState::Lost;
                        self.marked.fill(false);
                        self.show_field.fill(true);
                    } else {
                        self.reveal_cell(r, c);
                        self.check_victory();
                    }
                }
            }
            ClickKind::Mark => {
                if !self.show_field[idx] {
                    self.marked[idx] = !self.marked[idx]
                }
            }
        }
    }
    fn reveal_cell(&mut self, r : usize, c : usize) {
        let idx = self.get_idx(r, c);
        if self.show_field[idx] { return; }

        self.show_field[idx] = true;
        if self.neighbors[idx] == 0 && !self.flower_presence[idx] {
            for (nr,nc) in get_neighbors(r, c, self.width, self.height) {
                // Reveal all neighbors because no flower around
                self.reveal_cell(nr, nc);
            }
        }
    }
    fn check_victory(&mut self) {
        // A win happens when every cell that IS NOT a flower IS revealed.
        let won = self.flower_presence.iter().enumerate().all(|(i, &is_flower)| {
            is_flower || self.show_field[i]
        });

        if won {
            self.state = GameState::Won;
        }
    }
    pub fn get_cell_color(&self, idx : usize) -> egui::Color32 {
        if self.marked[idx] {
            return COLOR_MARKED;
        }
        if !self.show_field[idx] {
            return egui::Color32::from_gray(60);// Dark gray for hidden cells
        }
        match self.neighbors[idx] {
            -1 => COLOR_FLOWER,
            0  => COLOR_ZERO,
            1  => COLOR_ONE,
            2  => COLOR_TWO,
            3  => COLOR_THREE,
            4  => COLOR_FOUR,
            5  => COLOR_FIVE,
            _  => COLOR_DEFAULT,
        }
    }
    pub fn get_cell_label(&self, idx : usize) -> String {
        if self.marked[idx] {
            return "🌸".to_string()
        }
        if !self.show_field[idx] {
            return "".to_string()
        }
        if self.flower_presence[idx] {
            "🌸".to_string()
        } else {
            self.neighbors[idx].to_string()
        }
    }
}


impl Default for FlowerFieldApp {
    fn default() -> Self {
        Self::new(WIDTH,HEIGHT)
    }
}

pub enum ClickKind {
    Reveal,
    Mark,
}

pub enum GameState {
    Playing,
    Won,
    Lost,
}
