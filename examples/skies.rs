//! Recreate the original offline backgrounds in target/skies. No downloads.
use image::{codecs::jpeg::JpegEncoder, Rgb, RgbImage};
use std::{fs, io::BufWriter};

fn hash(x: i32, y: i32) -> f32 {
    let mut v = (x as u32).wrapping_mul(0x95da_eb11) ^ (y as u32).wrapping_mul(0xc2b2_ae35);
    v = (v ^ (v >> 16)).wrapping_mul(0x7feb_352d);
    v = (v ^ (v >> 15)).wrapping_mul(0x846c_a68b);
    (v ^ (v >> 16)) as f32 / u32::MAX as f32
}

fn noise(x: f32, y: f32) -> f32 {
    let t = |p: f32| { let z = p - p.floor(); z*z*(3.-2.*z) };
    let (a,b) = (t(x),t(y));
    let (u,v) = (x.floor() as i32, y.floor() as i32);
    let line = |i| hash(u,i)*(1.-a) + hash(u+1,i)*a;
    line(v)*(1.-b) + line(v+1)*b
}

fn cloud(mut x: f32, mut y: f32) -> f32 {
    let (mut sum, mut weight) = (0., 0.52);
    for _ in 0..9 {
        sum += weight * noise(x,y);
        (x,y) = (1.77*x-1.14*y+15., 1.14*x+1.77*y);
        weight *= 0.5;
    }
    sum
}

fn draw(blue: bool) -> RgbImage {
    let (hot, cold) = if blue { ([52.,217.,253.], [147.,64.,236.]) }
        else { ([255.,143.,64.], [53.,147.,226.]) };
    let glow = |r:f32| (-r.abs()).exp();
    RgbImage::from_fn(2560,1440, |i,j| {
        let (u,v) = (i as f32 / 1440., j as f32 / 1440.);
        let x = if blue { 16./9. - u } else { u };
        let y = v;
        let n = cloud(4.*x+3.,4.*y+7.);
        let dust = cloud(10.*x+n, 13.*y+n*2.);
        let band = y - 0.63 + 0.34*x + 0.32*(n-0.5) + 0.08*(dust-0.5);
        let mist = glow(band*5.5)*(n*0.6+dust).powf(2.7);
        let ribbon = glow(band*17.)*dust.powi(3);
        let d = ((x-1.85).powi(2)+(y-3.68).powi(2)).sqrt()-3.18;
        let sun = glow((x-1.41)*5.8);
        let mut stars = 0.0;
        for s in [8, 29, 122] {
            let (p,q) = (i as i32/s, j as i32/s);
            let seed = hash(p+11*s,q);
            if seed < 0.8 { continue; }
            let dx = (i as i32%s) as f32 - (0.2+0.6*hash(p+2*s,q))*s as f32;
            let dy = (j as i32%s) as f32 - (0.2+0.6*hash(p,q+7*s))*s as f32;
            let r2 = dx*dx + dy*dy;
            stars += (seed*seed).powi(4)*(-r2/(s as f32*0.045+0.3)).exp()*(if s==8 {0.43} else {1.65});
            if s==122 {
                stars += seed.powi(6)*(0.2*glow(r2/110.)+0.44*glow(dx*dy*0.9)*glow(r2/90.));
            }
        }
        let grain = (hash(i as i32,j as i32)-0.5)*4.;
        Rgb(std::array::from_fn(|k| {
            let sky = [4.,9.,24.][k] + cold[k]*mist*0.66 + hot[k]*ribbon*1.55 + stars*235.;
            let ocean = [3.,7.,15.][k] + cold[k]*(dust+0.1).powi(4)*glow(d*9.)*0.66;
            let rim = (cold[k]*(0.48+0.6*dust)+hot[k]*sun)*glow(d*96.) + 155.*glow(d*900.);
            let sunrise = hot[k]*sun*(1.5*glow(d*34.)+0.46*glow(d*6.))+215.*glow((x-1.41)*75.)*glow(d*45.);
            let value = (if d>0. { sky+0.21*cold[k]*glow(d*9.) } else { ocean }) + rim + sunrise;
            (value + grain).clamp(0.,255.) as u8
        }))
    })
}

fn main() -> image::ImageResult<()> {
    fs::create_dir_all("target/skies")?;
    for (name,blue) in [("Horizon",false),("Orbit",true)] {
        let f=fs::File::create(format!("target/skies/{name}.jpg"))?;
        JpegEncoder::new_with_quality(BufWriter::new(f),93).encode_image(&draw(blue))?;
    }
    Ok(())
}
