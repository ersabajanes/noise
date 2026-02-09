use noise;
use qoi;

fn main() {
    const TW: usize = 64;
    const TH: usize = 64;
    const NW: usize = 8;
    const NH: usize = 8;

    let mut pix = [0; TW * NW * TH * NH * 3];

    let noise = noise::white(TW, TH);
    for i in 0..noise.len() {
        let out = (noise[i] * 255 / noise.len()) as u8;
        let x = i % TW;
        let y = i / TW;
        for j in 0..NW * NH {
            let p = j % NW;
            let q = j / NW;
            let p2 = p * TW + x;
            let q2 = q * TH + y;

            pix[(q2 * TW * NW + p2) * 3 + 0] = out;
            pix[(q2 * TW * NW + p2) * 3 + 1] = out;
            pix[(q2 * TW * NW + p2) * 3 + 2] = out;
        }
    }
    qoi::save("noise_white.qoi", (TW * NW) as u32, (TH * NH) as u32, 3, 1, &pix).unwrap();

    let noise = noise::blue(TW, TH);
    for i in 0..noise.len() {
        let out = (noise[i] * 255 / noise.len()) as u8;
        let x = i % TW;
        let y = i / TW;
        for j in 0..NW * NH {
            let p = j % NW;
            let q = j / NW;
            let p2 = p * TW + x;
            let q2 = q * TH + y;

            pix[(q2 * TW * NW + p2) * 3 + 0] = out;
            pix[(q2 * TW * NW + p2) * 3 + 1] = out;
            pix[(q2 * TW * NW + p2) * 3 + 2] = out;
        }
    }
    qoi::save("noise_blue.qoi", (TW * NW) as u32, (TH * NH) as u32, 3, 1, &pix).unwrap();
}
