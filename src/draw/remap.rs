//! Repainting a picture the generator has no dedicated drawing for (the
//! long tail of toolbar icons and small glyphs in a local layout): every
//! pixel keeps its place and its alpha and takes a NIRUX colour by what it
//! is, a background grey, a text grey, an accent or a warning red. Small
//! icons are snapped to a coarser pixel grid for the retro look.
use crate::palette::Pal;
use niruaudio::gui::theme::Rgb;
use tiny_skia::{ColorU8, Pixmap};

fn hsv(c: (u8, u8, u8)) -> (f32, f32, f32) {
    let (r, g, b) = (c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0);
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let d = mx - mn;
    let h = if d < 1e-6 {
        0.0
    } else if mx == r {
        60.0 * (((g - b) / d) % 6.0)
    } else if mx == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let h = if h < 0.0 { h + 360.0 } else { h };
    let s = if mx <= 0.0 { 0.0 } else { d / mx };
    (h, s, mx)
}

/// The NIRUX colour for one source colour.
pub fn color(p: &Pal, c: (u8, u8, u8)) -> Rgb {
    let k = &p.k;
    let (h, s, v) = hsv(c);
    let l = Rgb(c.0, c.1, c.2).luma();
    if s > 0.35 && v > 0.25 {
        // Reds stay red (record, clip); every other hue becomes the accent,
        // as bright as the source was.
        let base = if !(20.0..=335.0).contains(&h) {
            p.rec
        } else {
            k.accent
        };
        let t = ((v - 0.55) / 0.45).clamp(-1.0, 1.0);
        if t >= 0.0 {
            base.mix(Rgb::WHITE, t * 0.25)
        } else {
            base.mix(Rgb::BLACK, -t * 0.55)
        }
    } else if l < 0.42 {
        // Backgrounds: the darkest source grey is the inset, the lighter
        // ones climb to the raised chassis.
        let t = (l / 0.42).clamp(0.0, 1.0);
        if t < 0.5 {
            k.inset.mix(p.tcp, t * 2.0)
        } else {
            p.tcp.mix(k.chassis_hi.mix(k.label, 0.25), (t - 0.5) * 2.0)
        }
    } else {
        // Text and glyphs.
        let t = ((l - 0.42) / 0.58).clamp(0.0, 1.0);
        k.label.mix(k.text, t)
    }
}

/// Repaint `src` (same size as the result). `pixelate` snaps the picture
/// to blocks of that many pixels.
pub fn repaint(p: &Pal, src: &Pixmap, pixelate: u32) -> Pixmap {
    let (w, h) = (src.width(), src.height());
    let mut out = Pixmap::new(w, h).expect("size");
    let sp = src.pixels();
    let block = pixelate.max(1);
    for y in 0..h {
        for x in 0..w {
            let (bx, by) = (x / block * block, y / block * block);
            let c = if block > 1 {
                average(sp, w, h, bx, by, block)
            } else {
                sp[(y * w + x) as usize].demultiply()
            };
            if c.alpha() == 0 {
                continue;
            }
            let rgb = color(p, (c.red(), c.green(), c.blue()));
            let a = if block > 1 {
                // Hard edges for the pixel look.
                if c.alpha() > 96 {
                    255
                } else {
                    0
                }
            } else {
                c.alpha()
            };
            if a == 0 {
                continue;
            }
            let px = ColorU8::from_rgba(rgb.0, rgb.1, rgb.2, a).premultiply();
            out.pixels_mut()[(y * w + x) as usize] = px;
        }
    }
    out
}

fn average(
    sp: &[tiny_skia::PremultipliedColorU8],
    w: u32,
    h: u32,
    bx: u32,
    by: u32,
    block: u32,
) -> ColorU8 {
    let (mut r, mut g, mut b, mut a, mut n) = (0u32, 0u32, 0u32, 0u32, 0u32);
    for y in by..(by + block).min(h) {
        for x in bx..(bx + block).min(w) {
            let c = sp[(y * w + x) as usize].demultiply();
            let ca = c.alpha() as u32;
            r += c.red() as u32 * ca;
            g += c.green() as u32 * ca;
            b += c.blue() as u32 * ca;
            a += ca;
            n += 1;
        }
    }
    if a == 0 {
        return ColorU8::from_rgba(0, 0, 0, 0);
    }
    ColorU8::from_rgba(
        (r / a) as u8,
        (g / a) as u8,
        (b / a) as u8,
        (a / n.max(1)) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{Choice, Pal};

    #[test]
    fn hues_map_to_roles() {
        let p = Pal::resolve(&Choice::Named("niru-noir".into()));
        let blue = color(&p, (70, 185, 254));
        assert!(blue.0 > blue.2, "blue becomes the amber accent");
        let red = color(&p, (250, 40, 40));
        assert!(red.0 > 180 && red.1 < 120);
        let text = color(&p, (220, 220, 220));
        assert!(text.luma() > 0.6);
        let bg = color(&p, (40, 40, 40));
        assert!(bg.luma() < 0.2);
    }
}
