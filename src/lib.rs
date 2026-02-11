use rand::Rng;

pub fn annotate(garden: [[bool; 5]; 5]) -> [[i16; 5]; 5]{
    //todo!("\nAnnotate each square of the given garden with the number of flowers that surround said square (blank if there are no surrounding flowers):\n{garden:#?}\n");
    let rows = garden.len();
    let cols = garden[0].len();
    let mut annotated = [[-1; 5]; 5];

    for r in 0..rows {
        for c in 0..cols {
            if garden[r][c]{
                annotated[r][c] = -1;
            } else {
                let mut count = 0;

                for dr in -1..=1 {
                    for dc in -1..=1 {
                        // skip self
                        if dr == 0 && dc == 0{
                            continue;
                        }
                        let nr= r as isize + dr;
                        let nc= c as isize + dc;

                        //bounds check
                        if nr >= 0 && nr < rows as isize &&
                            nc >= 0 && nc < cols as isize {
                            if garden[nr as usize][nc as usize] {count += 1};
                        }
                    }
                }
                annotated[r][c] = count;
            }
        }
    }
    annotated
}

pub fn create_garden() -> [[bool; 5]; 5] {
    let mut rng = rand::thread_rng();
    let mut flower_field = [[false; 5]; 5];

    for r in 0..flower_field.len() {
        for c in 0..flower_field[r].len() {
            flower_field[r][c] = rng.gen_bool(0.2);
        }
    }

    flower_field
}

pub fn show_state(cell : bool) -> &'static str {
    if cell {
        "🌸" // There is a flower in there
    } else {
        "X"
    }
}
