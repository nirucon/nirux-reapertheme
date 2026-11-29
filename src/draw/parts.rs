//! Drawing parts in the style of the NIRUX AUDIO plugins: the same
//! buttons, lamps, knobs, LCD glass and panels as the kit's editor, on the
//! kit's canvas. Coordinates are device pixels; `s` is the image scale
//! (1, 1.5 or 2) for line widths and the size of the retro font.
use crate::palette::Pal;
use niruaudio::gui::canvas::{Align, Canvas, Face, R};
use niruaudio::gui::theme::Rgb;

/// The three states of a sliced button image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Normal,
    Hover,
    Pressed,
}

impl State {
    pub const ALL: [State; 3] = [State::Normal, State::Hover, State::Pressed];
}

/// How a button is lit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lit {
    Off,
    /// The theme accent (FX on, solo, a mode that is on).
    On,
    /// Record red.
    Rec,
    /// Mute red.
    Mute,
    /// Bypassed or disabled: dimmed with a red hint.
    Warn,
    /// Nothing there (an empty FX chain): dimmer than off.
    Empty,
}

impl Lit {
    pub fn color(self, p: &Pal) -> Rgb {
        match self {
            Lit::Off | Lit::Empty => p.k.label,
            Lit::On => p.solo,
            Lit::Rec => p.rec,
            Lit::Mute => p.mute,
            Lit::Warn => p.k.warn.mix(p.k.label, 0.35),
        }
    }

    pub fn is_on(self) -> bool {
        matches!(self, Lit::On | Lit::Rec | Lit::Mute)
    }
}

/// The plugins' button: a dark drop edge, a vertical gradient, a fine top
/// highlight; lit buttons take a little of the accent.
pub fn button(c: &mut Canvas, r: R, p: &Pal, st: State, lit: Lit, s: f32) {
    let k = &p.k;
    let rad = (3.0 * s).min(r.h * 0.3);
    let r = if st == State::Pressed {
        R::new(r.x, r.y + 0.5 * s, r.w, r.h - 0.5 * s)
    } else {
        r
    };
    c.rrect(r, rad + 0.5, Rgb::BLACK, if p.light { 0.30 } else { 0.62 });
    let body = r.shrink(0.75 * s.clamp(1.0, 1.5));
    let tint = match lit {
        Lit::On => k.accent,
        Lit::Rec => p.rec,
        Lit::Mute => p.mute,
        _ => k.chassis,
    };
    let (mut top, mut bottom) = (k.chassis_hi, k.chassis_lo);
    if lit.is_on() {
        top = top.mix(tint, if p.light { 0.30 } else { 0.22 });
        bottom = bottom.mix(tint, if p.light { 0.22 } else { 0.16 });
    }
    if lit == Lit::Empty {
        top = top.mix(k.chassis_lo, 0.5);
    }
    match st {
        State::Hover => {
            top = top.mix(Rgb::WHITE, 0.08);
            bottom = bottom.mix(Rgb::WHITE, 0.05);
        }
        State::Pressed => {
            std::mem::swap(&mut top, &mut bottom);
            top = top.mix(Rgb::BLACK, 0.1);
        }
        State::Normal => {}
    }
    c.gradient(body, rad, top, bottom);
    if st != State::Pressed && body.h > 6.0 {
        c.rect(
            R::new(
                body.x + rad,
                body.y + 0.5,
                (body.w - 2.0 * rad).max(1.0),
                s.max(1.0) * 0.8,
            ),
            Rgb::WHITE,
            if p.light { 0.55 } else { 0.10 },
        );
    }
}

/// An LED lamp; lit ones glow.
pub fn lamp(c: &mut Canvas, x: f32, y: f32, r: f32, p: &Pal, color: Option<Rgb>) {
    match color {
        Some(col) => {
            c.circle(x, y, r * 2.1, col, 0.18);
            c.circle(x, y, r, col.mix(Rgb::WHITE, 0.15), 1.0);
            c.circle(x - r * 0.3, y - r * 0.3, r * 0.42, Rgb::WHITE, 0.55);
        }
        None => {
            c.circle(x, y, r, p.k.led_off, 1.0);
            c.ring(x, y, r, Rgb::BLACK, 0.35, 0.8);
        }
    }
}

/// Width in pixels of retro text at a dot size.
pub fn retro_width(text: &str, px: f32) -> f32 {
    // The glyphs have one empty column on the right; centre the ink.
    text.chars().count() as f32 * 8.0 * px - px
}

/// Retro text centred in a rectangle, with a one-dot shadow when there is room.
pub fn retro_center(c: &mut Canvas, r: R, px: f32, col: Rgb, shadow: Option<Rgb>, text: &str) {
    let w = retro_width(text, px);
    // Glyph ink starts one column in for most letters.
    let x = (r.cx() - w * 0.5 - px * 0.5).round();
    let y = (r.cy() - 3.5 * px).round();
    if let Some(sh) = shadow {
        c.retro_dots(x + px.max(1.0), y + px.max(1.0), px, 1.0, sh, None, text);
    }
    c.retro_dots(x, y, px, 1.0, col, None, text);
}

/// The biggest whole (or half) dot size that fits `text` into `r`.
pub fn retro_fit(text: &str, r: R, max: f32) -> f32 {
    let n = text.chars().count().max(1) as f32;
    let by_w = (r.w - 2.0) / (n * 8.0 - 1.0);
    let by_h = (r.h - 2.0) / 7.0;
    let px = by_w.min(by_h).min(max);
    if px >= 1.0 {
        (px * 2.0).floor() / 2.0
    } else {
        px.max(0.5)
    }
}

/// A bitmap glyph (rows of '#' and '.') centred in a rectangle.
pub fn bitmap(c: &mut Canvas, r: R, px: f32, col: Rgb, a: f32, rows: &[&str]) {
    let h = rows.len() as f32;
    let w = rows.iter().map(|l| l.len()).max().unwrap_or(0) as f32;
    let x0 = (r.cx() - w * px * 0.5).round();
    let y0 = (r.cy() - h * px * 0.5).round();
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.bytes().enumerate() {
            let alpha = match ch {
                b'#' => a,
                b'+' => a * 0.55,
                _ => continue,
            };
            c.rect(
                R::new(x0 + x as f32 * px, y0 + y as f32 * px, px, px),
                col,
                alpha,
            );
        }
    }
}

/// The dot size for a bitmap of `cells` rows/columns in a box of `size`.
pub fn bitmap_px(cells: usize, size: f32) -> f32 {
    let px = (size / cells as f32).floor();
    px.clamp(1.0, 6.0)
}

/// The retro LCD glass: dark, faint scan lines, a soft inner edge.
pub fn lcd(c: &mut Canvas, r: R, p: &Pal, s: f32, rad: f32) {
    let k = &p.k;
    c.rrect(r, rad, Rgb::BLACK, if p.light { 0.35 } else { 0.6 });
    let glass = r.shrink(s.max(1.0));
    c.rrect(glass, (rad - 1.0).max(0.0), k.lcd_bg, 1.0);
    let mut y = glass.y + 1.0;
    let step = (3.0 * s).round().max(2.0);
    while y < glass.bottom() - 1.0 {
        c.rect(R::new(glass.x + 1.0, y, glass.w - 2.0, 1.0), k.lcd_on, 0.03);
        y += step;
    }
    c.rrect_stroke(glass, (rad - 1.0).max(0.0), k.lcd_on, 0.06, 1.0);
}

/// A recessed panel (the plugins' groups and insets).
pub fn inset(c: &mut Canvas, r: R, p: &Pal, fill: Rgb, rad: f32) {
    c.rrect(r, rad, fill, 1.0);
    c.rrect_stroke(r, rad, Rgb::BLACK, if p.light { 0.16 } else { 0.45 }, 1.0);
}

/// The plugins' knob: a ring of the travel, the value arc in the accent,
/// a shaded cap and a pointer. `v` is 0..1; a bipolar knob lights from
/// the centre.
#[allow(clippy::too_many_arguments)]
pub fn knob(c: &mut Canvas, cx: f32, cy: f32, size: f32, v: f32, bipolar: bool, p: &Pal, s: f32) {
    let k = &p.k;
    let r = size * 0.5;
    let a0 = (-135.0f32).to_radians();
    let a1 = (135.0f32).to_radians();
    let av = a0 + (a1 - a0) * v.clamp(0.0, 1.0);
    let ring_w = (size * 0.13).clamp(1.5, 3.5 * s);
    let ring_r = r - ring_w * 0.5 - 0.25;
    c.arc(
        cx,
        cy,
        ring_r,
        a0,
        a1,
        Rgb::BLACK,
        if p.light { 0.30 } else { 0.55 },
        ring_w,
    );
    let from = if bipolar { 0.0 } else { a0 };
    let (lo, hi) = if av < from { (av, from) } else { (from, av) };
    if hi - lo > 0.01 {
        c.arc(cx, cy, ring_r, lo, hi, k.accent, 0.95, ring_w);
    }
    let cap = (ring_r - ring_w * 0.5 - 0.6 * s).max(2.0);
    c.circle(cx + 0.5 * s, cy + 0.8 * s, cap, Rgb::BLACK, 0.4);
    c.disc(cx, cy, cap, k.knob_hi, k.knob);
    c.ring(cx, cy, cap, Rgb::BLACK, 0.5, 0.8);
    let (sn, co) = (av.sin(), av.cos());
    c.line(
        cx + sn * cap * 0.2,
        cy - co * cap * 0.2,
        cx + sn * cap * 0.92,
        cy - co * cap * 0.92,
        if p.light { Rgb(240, 236, 228) } else { k.text },
        1.0,
        (size * 0.09).clamp(1.2, 2.2 * s),
    );
}

/// The knob's skirt and shadow under the value ring (a knob background
/// image that REAPER draws its own pointer on).
pub fn knob_body(c: &mut Canvas, cx: f32, cy: f32, size: f32, p: &Pal, s: f32) {
    let k = &p.k;
    let r = size * 0.5;
    c.circle(cx + 0.6 * s, cy + 1.0 * s, r - 0.5, Rgb::BLACK, 0.35);
    c.disc(cx, cy, r - 1.0, k.knob_hi, k.knob.mix(Rgb::BLACK, 0.35));
    c.ring(cx, cy, r - 1.0, Rgb::BLACK, 0.55, 1.0);
    c.disc(
        cx,
        cy,
        (r - 1.0) * 0.72,
        k.knob_hi.mix(Rgb::WHITE, 0.05),
        k.knob,
    );
}

/// A fader cap: dark body, grip lines and an accent line across the middle.
pub fn fader_cap(c: &mut Canvas, r: R, p: &Pal, vertical: bool, s: f32) {
    let k = &p.k;
    let rad = (2.5 * s).min(r.w.min(r.h) * 0.3);
    c.rrect(
        R::new(r.x + 0.5 * s, r.y + 1.0 * s, r.w, r.h),
        rad,
        Rgb::BLACK,
        if p.light { 0.25 } else { 0.5 },
    );
    c.gradient(
        r,
        rad,
        k.knob_hi.mix(Rgb::WHITE, 0.06),
        k.knob.mix(Rgb::BLACK, 0.2),
    );
    c.rrect_stroke(r, rad, Rgb::BLACK, 0.55, 1.0);
    let body = r.shrink(2.0 * s);
    if vertical {
        let n = ((body.h / (3.0 * s)) as i32).clamp(2, 8);
        for i in 0..n {
            let y = body.y + body.h * (i as f32 + 0.5) / n as f32;
            if (y - r.cy()).abs() < 1.5 * s {
                continue;
            }
            c.rect(
                R::new(body.x + 1.0, y.round(), body.w - 2.0, 1.0),
                Rgb::BLACK,
                0.45,
            );
            c.rect(
                R::new(body.x + 1.0, y.round() + 1.0, body.w - 2.0, 1.0),
                Rgb::WHITE,
                0.07,
            );
        }
        c.rect(
            R::new(
                r.x + 1.0,
                (r.cy() - 0.75 * s).round(),
                r.w - 2.0,
                (1.5 * s).max(1.0),
            ),
            k.accent,
            1.0,
        );
    } else {
        let n = ((body.w / (3.0 * s)) as i32).clamp(2, 8);
        for i in 0..n {
            let x = body.x + body.w * (i as f32 + 0.5) / n as f32;
            if (x - r.cx()).abs() < 1.5 * s {
                continue;
            }
            c.rect(
                R::new(x.round(), body.y + 1.0, 1.0, body.h - 2.0),
                Rgb::BLACK,
                0.45,
            );
            c.rect(
                R::new(x.round() + 1.0, body.y + 1.0, 1.0, body.h - 2.0),
                Rgb::WHITE,
                0.07,
            );
        }
        c.rect(
            R::new(
                (r.cx() - 0.75 * s).round(),
                r.y + 1.0,
                (1.5 * s).max(1.0),
                r.h - 2.0,
            ),
            k.accent,
            1.0,
        );
    }
}

/// Engraved small caps text (the plugins' labels).
pub fn engraved(c: &mut Canvas, x: f32, y: f32, align: Align, p: &Pal, text: &str, size: f32) {
    let up = text.to_uppercase();
    let hi = if p.light { Rgb::WHITE } else { Rgb::BLACK };
    c.text_spaced(
        Face::Sans,
        size,
        x,
        y + 0.8,
        align,
        hi,
        0.5,
        &up,
        size * 0.12,
    );
    c.text_spaced(
        Face::Sans,
        size,
        x,
        y,
        align,
        p.k.label,
        1.0,
        &up,
        size * 0.12,
    );
}
