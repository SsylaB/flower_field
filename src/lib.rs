use rand::Rng;
const PERCENT_FLOWER : f64 = 0.2;

pub fn get_neighbors(r: usize, c: usize, width: usize, height: usize) -> impl Iterator<Item = (usize, usize)> {
    let r = r as isize;
    let c = c as isize;
    let w = width as isize;
    let h = height as isize;

    (-1..=1).flat_map(move |dr| {
        (-1..=1).flat_map(move |dc| {
            if dr == 0 && dc == 0 { return None; }

            let nr = r + dr;
            let nc = c + dc;

            if nr >= 0 && nr < h && nc >= 0 && nc < w {
                Some((nr as usize, nc as usize))
            } else {
                None
            }
        })
    })
}

fn count_neighbors(flower_presence: &[bool], r: usize, c: usize, width: usize, height: usize) -> i16 {
    get_neighbors(r, c, width, height)
        .filter(|&(nr,nc)| flower_presence[nr * width + nc])
        .count() as i16
    }

pub fn annotate(flower_presence: &[bool], width: usize, height: usize) -> Vec<i16> {
    (0..height).flat_map(|r| {
        (0..width).map(move |c| {
            let idx = r * width + c;
            if flower_presence[idx] {
                -1
            } else {
                count_neighbors(flower_presence, r, c, width, height)
            }
        })
    }).collect()
}

pub fn create_garden(width: usize, height: usize, safe_idx: usize) -> Vec<bool> {
    let mut rng = rand::thread_rng();
    let size = width * height;

    let mut garden : Vec<bool> = (0..size)
        .map(|_| rng.gen_bool(PERCENT_FLOWER))
        .collect();

    // 1D to 2D coord
    let r = safe_idx / width;
    let c = safe_idx % width;

    // clear the clicked spot
    garden[safe_idx] = false;

    for (nr, nc) in get_neighbors(r, c, width, height) {
        let idx = nr * width + nc;
        garden[idx] = false;

        // Create irregularity so that the player has more than 8 edges to start
        if rng.gen_bool(0.125) {
            if nr + 1 < height {
                garden[(nr +1)*width + nc ] = false
            }
        }
    }
    garden
}
