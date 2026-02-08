use noise;
use qoi;

fn main() {
    const TW: usize = 128;
    const TH: usize = 128;
    const NW: usize = 1;
    const NH: usize = 1;

    let mut pix = [0; TW * NW * TH * NH * 3];
    
    let noise = noise::white(TW, TH);
    for i in 0..noise.len() {
        let out = (noise[i] * 255 / noise.len()) as u8;
        pix[i * 3 + 0] = out;
        pix[i * 3 + 1] = out;
        pix[i * 3 + 2] = out;
    }
    qoi::save("noise_white.qoi", (TW * NW) as u32, (TH * NH) as u32, 3, 1, &pix).unwrap();
   
    let noise = noise::blue(TW, TH);
    for i in 0..noise.len() {
        let out = (noise[i] * 255 / noise.len()) as u8;
        pix[i * 3 + 0] = out;
        pix[i * 3 + 1] = out;
        pix[i * 3 + 2] = out;
    }
    qoi::save("noise_blue.qoi", (TW * NW) as u32, (TH * NH) as u32, 3, 1, &pix).unwrap();
}
