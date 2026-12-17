use image::{imageops::FilterType, GenericImageView};

const RAMP_DENSE_FIRST: &[u8] =
    br#"$@B%8&WM#*oahkbdpqwmZO0QLCJUYXzcvunxrjft/\|()1{}[]?-_+~<>i!lI;:,"^`'. "#;

fn main() -> Result<(), Box<dyn std::error::Error>>
{
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("usage: -- <file_path> [width] [gamma] [--invert] [--color]");
    let width = args.get(2).and_then(|w| w.parse().ok()).unwrap_or(80);
    let gamma = args.get(3).and_then(|g| g.parse().ok()).unwrap_or(0.8);
    let invert = args.iter().any(|a| a == "--invert");
    let color = args.iter().any(|a| a == "--color");

    let img = image::open(path)?;
    let (w,h) = img.dimensions();

    let height = ((h as f32 / w as f32) * width as f32 * 0.5).round().max(1.0) as u32;

    let small = img.resize_exact(width, height, FilterType::Triangle).to_rgba8();

    let lumus: Vec<f32> = small.pixels().map(|p| {
            let [r, g, b, a] = p.0;
            let lum = 0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32;
            (lum / 255.0) * (a as f32 / 255.0)
        }).collect();

    let (min, max) = lumus.iter().fold((1.0f32, 0.0f32), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    let range = (max - min).max(1e-6);

    let ramp: Vec<u8> = RAMP_DENSE_FIRST.iter().rev().copied().collect();

    for (y, row) in lumus.chunks(width as usize).enumerate() {
        let mut line = String::new();
        let mut last: Option<(u8, u8, u8)> = None;

        for (x, &v) in row.iter().enumerate() {
            let mut t = (v - min) / range;
            t = t.powf(gamma);
            if invert { t = 1.0 - t; }
            let ch = ramp[(t * (ramp.len() - 1) as f32).round() as usize] as char;

            if color {
                let [r, g, b, _] = small.get_pixel(x as u32, y as u32).0;
                if last != Some((r, g, b)) {
                    line.push_str(&format!("\x1b[38;2;{r};{g};{b}m"));
                    last = Some((r, g, b));
                }
            }
            line.push(ch);
        }

        if color { line.push_str("\x1b[0m"); }
        println!("{line}");
    }
    Ok(())
} 