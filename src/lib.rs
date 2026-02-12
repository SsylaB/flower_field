use rand::Rng;

pub fn annotate(garden: &[bool], width: usize, height: usize) -> Vec<i16>{
    let mut annotated = vec![0; width * height];
    for r in 0..height {
        for c in 0..width {
            let idx = r * width + c;
            if garden[idx] {
                annotated[idx] = -1; // Mark flower presence
            } else {
                let mut count = 0;
                for dr in -1..=1 {
                    for dc in -1..=1 {
                        if dr == 0 && dc == 0 { continue; }
                        let nr = r as isize + dr;
                        let nc = c as isize + dc;
                        if nr >= 0 && nr < height as isize &&
                                nc >= 0 && nc < width as isize {
                                let nidx = (nr as usize) * width + (nc as usize);
                                if garden[nidx] { count += 1; }
                        }
                    }
                }
                annotated[idx] = count;
            }            
        }
    }
    annotated
}

pub fn create_garden(width: usize, height: usize, safe_idx: usize) -> Vec<bool> {
    let mut rng = rand::thread_rng();
    let size = width * height;
    let mut garden = vec![false; size];

    // 1D to 2D coord
    let safe_r = (safe_idx / width) as isize;
    let safe_c = (safe_idx % width) as isize;

    for i in 0..size {
        garden[i] = rng.gen_bool(0.2);
    }

    for dr in -1..=1 {
        for dc in -1..=1 {
            let nr = safe_r + dr;
            let nc = safe_c + dc;

            // Bounds check: ensure the neighbor is actually inside the grid
            if nr >= 0 && nr < height as isize && nc >= 0 && nc < width as isize {
                let clear_idx = (nr as usize * width) + nc as usize;
                garden[clear_idx] = false;
            }
        }
    }
    garden
}
