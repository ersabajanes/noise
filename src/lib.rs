use rand::prelude::*;

pub fn white(w: usize, h: usize) -> Vec<usize> {
    let mut noise = vec![0; w * h];
    for i in 0..noise.len() {
        noise[i] = i;
    }

    let mut rng = rand::rng();
    for i in 0..noise.len() {
        let j = rng.random_range(i..noise.len());
        (noise[i], noise[j]) = (noise[j], noise[i]);
    }

    noise
}

// https://cv.ulichney.com/papers/1993-void-cluster.pdf

fn flip_binpat(
    kernel: &[f32],
    binpat: &mut [u8],
    filter: &mut [f32],
    w: usize,
    h: usize,
    idx: usize,
) {
    let ibp_a = binpat[idx] as f32;
    binpat[idx] = 1 - binpat[idx];
    let ibp_b = binpat[idx] as f32;

    let p2 = idx % w;
    let q2 = idx / w;
    for i in 0..binpat.len() {
        let x = i % w;
        let y = i / w;
        let p = (w + w / 2 + x - p2) % w;
        let q = (h + h / 2 + y - q2) % h;
        filter[i] += (ibp_b - ibp_a) * kernel[q * w + p];
    }
}

fn init_binpat(kernel: &[f32], binpat: &mut [u8], filter: &mut [f32], w: usize, h: usize) {
    // 1. Load IBP with input pattern (white noise)
    let mut rng = rand::rng();

    // Initial Binary Pattern
    let ones = w * h / 10;
    for _ in 0..ones {
        let mut i = rng.random_range(0..w * h);
        while binpat[i] == 1 {
            i = rng.random_range(0..w * h);
        }
        binpat[i] = 1;
    }

    // Void- and Cluster-Finding Filter
    for i in 0..binpat.len() {
        let x = i % w;
        let y = i / w;
        for j in 0..kernel.len() {
            let p = j % w;
            let q = j / w;
            let p2 = (w + w / 2 + x - p) % w;
            let q2 = (h + h / 2 + y - q) % h;
            filter[i] += binpat[q2 * w + p2] as f32 * kernel[j];
        }
    }

    loop {
        // 2. Find location of tightest cluster. (All 1's are candidates)
        let mut cval = f32::NEG_INFINITY;
        let mut cind = 0;
        let mut vval = f32::INFINITY;
        let mut vind = 0;
        for i in 1..binpat.len() {
            if binpat[i] == 1 && filter[i] > cval {
                (cval, cind) = (filter[i], i);
            } else if binpat[i] == 0 && filter[i] < vval {
                (vval, vind) = (filter[i], i);
            }
        }

        // 3. Remove the '1' with the tightest cluster.
        flip_binpat(kernel, binpat, filter, w, h, cind);

        // 4. Find location of largest void. (All 0's are candidates)
        let mut vval2 = f32::INFINITY;
        let mut vind2 = 0;
        for i in 1..binpat.len() {
            if binpat[i] == 0 && filter[i] < vval2 {
                (vval2, vind2) = (filter[i], i);
            }
        }

        // 5. Did removing the '1' create the largest void?
        if vind != vind2 {
            // 5.1. Restore the '1' that was just removed
            flip_binpat(kernel, binpat, filter, w, h, cind);
            break;
        }

        // 5.2. Insert a 1 in the largest void
        flip_binpat(kernel, binpat, filter, w, h, vind);
    }
}

fn init_dither(
    kernel: &[f32],
    binpat0: &[u8],
    filter0: &[f32],
    dither: &mut [usize],
    w: usize,
    h: usize,
) {
    // 1.1. Load Binary Pattern with Initial Binary Pattern.
    let mut binpat = binpat0.to_vec();
    let mut filter = filter0.to_vec();

    // 1.2. Ones = Number of 1's in binary pattern
    let ones = w * h / 10;

    // 1.3. Rank = Ones
    let mut rank = ones;

    // 1.4. Is Rank > 0 ?
    while rank > 0 {
        // 1.5. Find location of tightest cluster in Binary Pattern.
        let mut val = f32::NEG_INFINITY;
        let mut ind = 0;
        for i in 1..binpat.len() {
            if binpat[i] == 1 && filter[i] > val {
                (val, ind) = (filter[i], i);
            }
        }

        // 1.6. Remove '1' from tightest cluster in Binary Pattern.
        flip_binpat(&kernel, &mut binpat, &mut filter, w, h, ind);

        // 1.7. Substract 1 from rank
        rank -= 1;

        // 1.8. Enter rank in corresponding location in Dither Array
        dither[ind] = rank;
    }

    // 2.1. Load Binary Pattern with Initial Binary Pattern.
    let mut binpat = binpat0.to_vec();
    let mut filter = filter0.to_vec();

    // 2.2. Rank = Ones
    let mut rank = ones;

    // 2.3. Is Rank < W * H / 2 ?
    while rank < w * h {
        // 2.4 Find location of largest void in Binary Pattern.
        let mut val = f32::INFINITY;
        let mut ind = 0;
        for i in 1..binpat.len() {
            if binpat[i] == 0 && filter[i] < val {
                (val, ind) = (filter[i], i);
            }
        }

        // 2.5. Insert '1' in largest void in Binary Pattern.
        flip_binpat(&kernel, &mut binpat, &mut filter, w, h, ind);

        // 2.6. Enter rank in corresponding location in Dither Array
        dither[ind] = rank;

        // 2.7. Add 1 to rank
        rank += 1;
    }
}

pub fn blue(w: usize, h: usize) -> Vec<usize> {
    const SIGMA: f32 = 1.5;
    let mut kernel = vec![0.0; w * h];
    for i in 0..kernel.len() {
        let p = ((i % w) as isize - (w / 2) as isize) as f32;
        let q = ((i / w) as isize - (h / 2) as isize) as f32;
        kernel[i] = f32::exp(-(p * p + q * q) / (2.0 * SIGMA * SIGMA));
    }

    let mut binpat0 = vec![0u8; w * h];
    let mut filter0 = vec![0.0; w * h];
    init_binpat(&kernel, &mut binpat0, &mut filter0, w, h);

    let mut dither = vec![0usize; w * h];
    init_dither(&kernel, &binpat0, &filter0, &mut dither, w, h);

    dither
}
