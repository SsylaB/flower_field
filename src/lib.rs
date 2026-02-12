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
    let mut garden = vec![false; width * height];
    let safe_zone = [safe_idx, safe_idx + 1, safe_idx -1,
        safe_idx + width, safe_idx + width -1, safe_idx + width + 1,
        safe_idx - width, safe_idx - width -1, safe_idx - width + 1,];
    for i in 0..garden.len() {
        garden[i]=rng.gen_bool(0.2);
    }
    for i in safe_zone.iter() {
        garden[*i] = false;
    }
    garden
}
