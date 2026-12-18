//! NIRUX Studio: the modern variant. Flat matte surfaces in a few tonal
//! layers of the NIRUX theme, small rounded corners, thin one pixel
//! separators instead of bevels, smooth line icons and Noto Sans labels,
//! the accent for what is on, and fixed signal colours for levels and for
//! mute, solo and record. The geometry (sizes, states, markers) is the
//! template's, exactly as in the other variants.
use super::parts::{Lit, State};
use super::{is_marker, rf, vicons, Draw, Face, Glyph, Kind, SCROLLBAR_MARKS, SCROLLBAR_SIZE};
use crate::palette::{signal, Pal};
use crate::template::{Mark, Template};
use niruaudio::gui::canvas::{Align, Canvas, Face as Font, R};
use niruaudio::gui::theme::Rgb;
use tiny_skia::Pixmap;

/// The tonal layers of a Studio palette.
pub struct Tones {
    pub panel: Rgb,
    /// A button at rest, under the mouse, pressed.
    pub raised: Rgb,
    pub hover: Rgb,
    pub pressed: Rgb,
    /// Recessed fields: meters, slider tracks, lists, value fields.
    pub field: Rgb,
    /// A one pixel separator.
    pub sep: Rgb,
    pub text: Rgb,
    pub dim: Rgb,
    pub accent: Rgb,
}

pub fn tones(p: &Pal) -> Tones {
    let k = &p.k;
    let panel = p.tcp;
    if p.light {
        Tones {
            panel,
            raised: panel.mix(Rgb::BLACK, 0.075),
            hover: panel.mix(Rgb::BLACK, 0.12),
            pressed: panel.mix(Rgb::BLACK, 0.18),
            field: panel.mix(Rgb::BLACK, 0.13),
            sep: panel.mix(Rgb::BLACK, 0.16),
            text: k.text,
            dim: k.label,
            accent: k.accent,
        }
    } else {
        Tones {
            panel,
            raised: panel.mix(Rgb::WHITE, 0.075),
            hover: panel.mix(Rgb::WHITE, 0.13),
            pressed: panel.mix(Rgb::BLACK, 0.25),
            field: panel.mix(Rgb::BLACK, 0.38),
            sep: panel.mix(Rgb::BLACK, 0.55),
            text: k.text,
            dim: k.label,
            accent: k.accent,
        }
    }
}

/// Text that reads on a filled colour: near black or near white.
pub fn ink_on(fill: Rgb) -> Rgb {
    if fill.luma() > 0.52 {
        Rgb(22, 20, 18)
    } else {
        Rgb(250, 248, 244)
    }
}

/// How wide the track colour stripe is in a track or mixer panel picture,
/// and on which side: the picture leaves that many pixels clear so REAPER's
/// track colour (painted under the panel) shows through. Only a part that
/// REAPER does not stretch can hold the stripe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stripe {
    Left(u32),
    Top(u32),
}

fn panel_kind(n: &str) -> Option<bool> {
    // Some(true) for a mixer strip, Some(false) for a track panel.
    if n.contains("main") {
        return None;
    }
    if matches!(n, "tcp_bg" | "tcp_bgsel" | "tcp_bg_sel") {
        Some(false)
    } else if matches!(n, "mcp_bg" | "mcp_bgsel" | "mcp_bg_sel") {
        Some(true)
    } else {
        None
    }
}

/// The stripe of a panel picture, when it has one.
pub fn stripe(t: &Template) -> Option<Stripe> {
    let n = t.name();
    let mixer = panel_kind(&n)?;
    let s = t.scale();
    let sel = n.ends_with("sel");
    let want = ((if sel { 5.0 } else { 3.0 }) * s).round() as u32;
    let fx = t.fixed();
    let o = t.outer();
    if mixer {
        return (fx.t > want + o.t).then_some(Stripe::Top(want));
    }
    if fx.l > want + o.l {
        return Some(Stripe::Left(want));
    }
    // A layout that stretches nearly all of its track panel picture: the
    // stripe takes the fixed edge and enough of the stretched part to be
    // about as wide on a panel of a usual width (300 px at 100 %).
    let (_, _, cw, _) = t.content();
    let stretch = cw.saturating_sub(fx.l + fx.r + o.l + o.r);
    (stretch >= 24).then(|| {
        let part = (want as f32 * stretch as f32 / (300.0 * s))
            .round()
            .max(1.0) as u32;
        Stripe::Left(fx.l + part)
    })
}

/// The NIRUX layout's panel pictures for Studio: the track panel keeps its
/// left edge unstretched for the track colour stripe (the other variants
/// stretch all but one pixel of it).
pub fn adapt_templates(list: &mut Vec<Template>) {
    for t in list.iter_mut() {
        let n = t.name();
        if n != "tcp_bg" && n != "tcp_bgsel" {
            continue;
        }
        let keep = (7.0 * t.scale()).round() as usize;
        let Some(f) = t.frame.as_mut() else { continue };
        if f.top.len() > keep + 4 {
            for m in f.top.iter_mut().take(keep + 1) {
                *m = Mark::Pink;
            }
        }
    }
    // The master's mono and stereo button: REAPER cuts the picture into
    // three states and stretches one to the element (77 x 20 in the NIRUX
    // layout). Pictures of exactly that size are not stretched, so their
    // label stays crisp.
    for t in list.iter_mut() {
        let n = t.name();
        if n == "mcp_mono" || n == "mcp_stereo" {
            let s = t.scale();
            t.w = 3 * (77.0 * s).round() as u32;
            t.h = (20.0 * s).round() as u32;
            t.frame = None;
        }
    }
    // REAPER draws the meters itself from the colour file: a smooth
    // gradient, which segment pictures cannot give.
    list.retain(|t| !skips(&t.name()));
}

/// Pictures Studio leaves to REAPER.
pub fn skips(name: &str) -> bool {
    name.starts_with("meter_strip")
}

impl Draw<'_> {
    fn tones(&self) -> Tones {
        tones(self.p)
    }

    /// Studio's drawing of a picture: Some(drawn) when it has one for the
    /// kind, None to use the shared drawing.
    pub(super) fn studio(
        &self,
        c: &mut Canvas,
        kind: Kind,
        src: Option<&Pixmap>,
        _sibling: &dyn Fn(&str) -> Option<(u32, u32)>,
    ) -> Option<bool> {
        let p = self.p;
        let t = self.tones();
        Some(match kind {
            Kind::KnobStack => {
                self.studio_knob_stack(c, src);
                true
            }
            Kind::KnobBody => {
                let e = self.element();
                let size = e.w.min(e.h);
                self.studio_knob(c, e.cx(), e.cy(), size, None, false);
                true
            }
            Kind::ItemVolKnob => {
                let (x, y, w, h) = self.t.content();
                let sw = w / 3;
                for (i, st) in State::ALL.iter().enumerate() {
                    let r = rf(x + sw * i as u32, y, sw, h);
                    let size = r.w.min(r.h) - 1.0;
                    if *st != State::Normal {
                        c.circle(r.cx(), r.cy(), size * 0.5, t.hover, 0.6);
                    }
                    self.studio_knob(c, r.cx(), r.cy(), size, Some(0.72), false);
                }
                true
            }
            Kind::Thumb => {
                self.studio_thumb(c);
                true
            }
            Kind::MeterStrip => {
                self.studio_meter_strip(c);
                true
            }
            Kind::MeterClip => {
                self.studio_meter_clip(c);
                true
            }
            Kind::MeterBg => {
                let e = self.element();
                c.rect(e, meter_bg(p), 1.0);
                true
            }
            Kind::MeterIcon => {
                let e = self.content();
                let (icon, col) = if self.name.contains("mute") {
                    ("cross", p.mute)
                } else if self.name.contains("solodim") {
                    ("minus", t.dim)
                } else {
                    ("diamond", p.solo)
                };
                c.rrect(e.shrink(0.5), 2.5 * self.s, t.field, 1.0);
                let size = (e.w.min(e.h) * 0.62).round();
                vicons::draw(c, icon, e, size, col, (1.3 * self.s).max(1.1));
                true
            }
            Kind::Piano => {
                self.studio_piano(c);
                true
            }
            Kind::Colormap => {
                self.studio_colormap(c);
                true
            }
            Kind::Scrollbar => self.studio_scrollbar(c, src),
            Kind::ListRow => {
                self.studio_list_rows(c);
                true
            }
            Kind::Arrows => {
                if src.is_some() {
                    return Some(false);
                }
                self.studio_arrows(c);
                true
            }
            Kind::Background => {
                if self.name.starts_with("item_bg") && src.is_some() {
                    return Some(false);
                }
                self.studio_background(c);
                true
            }
            _ => return None,
        })
    }

    /// A flat button: one tonal step above the panel, the accent (or the
    /// signal colour of mute, solo and record) as the fill when it is on.
    pub(super) fn studio_button(&self, c: &mut Canvas, r: R, st: State, f: &Face) {
        let p = self.p;
        let t = self.tones();
        let s = self.s;
        if matches!(f.glyph, Glyph::Arm) {
            self.studio_arm(c, r, st, f.lit);
            return;
        }
        let transport = self.name.starts_with("transport_");
        let mut body = if transport {
            r.shrink((1.5 * s).round())
        } else {
            r.shrink(0.5 * s.min(1.5))
        };
        // Where REAPER stretches the end of a picture (a fixed left part
        // and a stretched rest, or a fixed top), the body reaches the edge
        // of its state with a square end, so stretching it does not smear
        // a rounded corner; the glyph stays in the fixed part.
        let fx = self.t.fixed();
        let stretch_right = fx.l > 0 && fx.r == 0 && (fx.l as f32) < r.w - 1.0;
        let stretch_bottom = fx.t > 0 && fx.b == 0 && (fx.t as f32) < r.h - 1.0;
        if stretch_right {
            body.w = r.right() - body.x;
        }
        if stretch_bottom {
            body.h = r.bottom() - body.y;
        }
        let rad = if transport {
            (4.0 * s).min(body.h * 0.5)
        } else {
            (3.0 * s).min(body.h * 0.35)
        };
        // The signal colour of a button that is on (not for a lamp or an
        // LED face: there the lamp shows the state).
        let sem = if f.lamp || matches!(f.glyph, Glyph::Led) {
            None
        } else {
            self.signal(f.lit)
        };
        let fill = match (sem, st) {
            (Some(col), State::Normal) => col,
            (Some(col), State::Hover) => col.mix(Rgb::WHITE, 0.12),
            (Some(col), State::Pressed) => col.mix(Rgb::BLACK, 0.15),
            (None, State::Normal) => t.raised,
            (None, State::Hover) => t.hover,
            (None, State::Pressed) => t.pressed,
        };
        // Transport, folder and item buttons at rest are part of what
        // they sit on, not chips: they get a body under the mouse or when
        // they are on.
        let n = self.name;
        let flat =
            transport || n.starts_with("item_") || n.contains("folder") || n.contains("fcomp");
        let quiet = flat && sem.is_none() && st == State::Normal;
        let fill = if f.lit == Lit::Empty && sem.is_none() {
            t.panel.mix(fill, 0.5)
        } else {
            fill
        };
        if !quiet {
            c.rrect(body, rad, fill, 1.0);
            if stretch_right {
                c.rect(
                    R::new(body.cx(), body.y, body.right() - body.cx(), body.h),
                    fill,
                    1.0,
                );
            }
            if stretch_bottom {
                c.rect(
                    R::new(body.x, body.cy(), body.w, body.bottom() - body.cy()),
                    fill,
                    1.0,
                );
            }
        }
        let col = match (sem, f.lit) {
            (Some(col), _) => ink_on(col.mix(fill, 0.5)),
            (None, Lit::Empty) => t.dim.mix(t.panel, 0.45),
            (None, Lit::Warn) => signal::RED.mix(t.dim, 0.3),
            (None, Lit::Rec) => p.rec,
            _ => {
                if st == State::Hover {
                    t.text
                } else {
                    t.text.mix(t.dim, 0.3)
                }
            }
        };
        // Transport icons carry their own colour: record red, play in
        // the accent while it plays.
        let col = if transport && sem.is_none() && f.lit == Lit::Warn {
            p.rec
        } else {
            col
        };
        let mut area = body.shrink(1.0);
        if f.lamp && area.w > area.h * 1.6 {
            let lr = (area.h * 0.13).clamp(1.8, 3.0 * s);
            let lx = area.x + lr * 2.0 + 2.0 * s;
            let lamp = self.lamp_color(f.lit);
            match lamp {
                Some(lc) => c.circle(lx, area.cy(), lr, lc, 1.0),
                None => c.ring(lx, area.cy(), lr - 0.5, t.dim, 0.7, 1.0),
            }
            area = R::new(lx + lr * 1.8, area.y, area.right() - lx - lr * 1.8, area.h);
        }
        if fx.l as f32 > area.h && (fx.l as f32) < area.w * 0.8 {
            area = R::new(area.x, area.y, fx.l as f32 - 1.0, area.h);
        }
        // A picture that keeps most of its height fixed is made to be
        // squeezed (the mixer's IO and envelope buttons): its glyph goes
        // in the fixed part.
        if stretch_bottom && fx.t as f32 >= 0.6 * r.h {
            let h = (fx.t as f32 - area.y).clamp(area.h * 0.5, area.h);
            area = R::new(area.x, area.y, area.w, h);
        }
        let mono = n.starts_with("mcp_mono") || n.starts_with("mcp_stereo");
        let wide = if n.starts_with("mcp_stereo") {
            "STEREO"
        } else {
            "MONO"
        };
        match &f.glyph {
            _ if mono && self.t.frame.is_some() => {
                // The master's mono and stereo button: REAPER stretches one
                // state to three times its width, so the rings are drawn a
                // third as wide to come out round.
                let t = if n.starts_with("mcp_stereo") {
                    "STEREO"
                } else {
                    "MONO"
                };
                squeezed_label(c, area, t, col, s);
            }
            Glyph::Led => {
                let lr = (area.w.min(area.h) * 0.18).clamp(1.6, 3.2 * s);
                match f.lit {
                    Lit::On => c.circle(area.cx(), area.cy(), lr, t.accent, 1.0),
                    Lit::Warn => c.ring(
                        area.cx(),
                        area.cy(),
                        lr,
                        signal::RED.mix(t.dim, 0.3),
                        1.0,
                        1.0,
                    ),
                    _ => c.ring(area.cx(), area.cy(), lr, t.dim, 0.45, 1.0),
                }
            }
            _ if mono => label(c, area, wide, col, s, false),
            Glyph::Text(text) if !text.is_empty() => {
                label(c, area, text, col, s, transport);
            }
            Glyph::Icon(rows) => {
                let box_ = area.w.min(area.h);
                let size = if transport {
                    (box_ * 0.52).min(14.0 * s)
                } else {
                    (box_ * 0.72).min(13.0 * s)
                };
                let stroke = (1.35 * s).max(1.15);
                match vicons::name_of(rows) {
                    Some(n) => {
                        vicons::draw(c, n, area, size.round(), col, stroke);
                    }
                    None => {
                        let px = super::parts::bitmap_px(8, size).max(1.0);
                        super::parts::bitmap(c, area, px, col, 1.0, rows);
                    }
                }
            }
            _ => {}
        }
        if self.dropdown() && body.w > body.h * 1.8 {
            let a = R::new(body.right() - body.h, body.y, body.h * 0.8, body.h);
            vicons::draw(
                c,
                "down",
                a,
                (body.h * 0.45).round(),
                col.mix(t.dim, 0.5),
                (1.2 * s).max(1.0),
            );
        }
    }

    /// The signal colour of a button that is on, by what it is.
    fn signal(&self, lit: Lit) -> Option<Rgb> {
        let p = self.p;
        let n = self.name;
        match lit {
            Lit::Mute => Some(p.mute),
            Lit::Rec => Some(p.rec),
            Lit::On => {
                if n.contains("solo") {
                    Some(p.solo)
                } else {
                    Some(p.k.accent)
                }
            }
            _ => None,
        }
    }

    /// The lamp of a mode button (automation modes and the like).
    fn lamp_color(&self, lit: Lit) -> Option<Rgb> {
        let n = self.name;
        if !lit.is_on() {
            return None;
        }
        Some(if n.contains("read") {
            signal::GREEN
        } else if n.contains("write") {
            signal::RED
        } else if n.contains("touch") {
            signal::YELLOW
        } else if n.contains("latch") {
            signal::ORANGE
        } else {
            self.p.k.accent
        })
    }

    /// Record arm: a ring at rest, a solid red disc when armed.
    fn studio_arm(&self, c: &mut Canvas, r: R, st: State, lit: Lit) {
        let p = self.p;
        let t = self.tones();
        let s = self.s;
        let size = r.w.min(r.h);
        let (cx, cy) = (r.cx(), r.cy());
        let rad = (size * 0.5 - 1.5 * s).max(3.0).min(8.0 * s);
        if st != State::Normal {
            c.circle(
                cx,
                cy,
                rad + 2.0 * s,
                if st == State::Hover {
                    t.hover
                } else {
                    t.pressed
                },
                1.0,
            );
        }
        let w = (1.4 * s).max(1.2);
        match lit {
            Lit::Rec => {
                c.circle(cx, cy, rad, p.rec, 1.0);
                c.circle(cx, cy, rad * 0.36, Rgb::WHITE, 0.9);
            }
            Lit::On => {
                c.ring(cx, cy, rad - w * 0.5, p.rec, 1.0, w);
                c.circle(cx, cy, rad * 0.36, p.k.accent, 1.0);
            }
            Lit::Warn => {
                c.ring(cx, cy, rad - w * 0.5, p.rec, 0.5, w);
            }
            _ => {
                let col = if st == State::Hover {
                    p.rec
                } else {
                    t.text.mix(t.dim, 0.4)
                };
                c.ring(cx, cy, rad - w * 0.5, col, 1.0, w);
                c.circle(cx, cy, rad * 0.32, col, 0.55);
            }
        }
    }

    /// A toolbar button: flat until the mouse is on it, the accent when on.
    pub(super) fn studio_toolbar(&self, c: &mut Canvas) {
        let t = self.tones();
        let s = self.s;
        let (x, y, w, h) = self.t.content();
        let on = self.name.ends_with("_on");
        let icon = super::icons::toolbar(self.name);
        let text = super::icons::toolbar_label(self.name);
        let states = if w % 3 == 0 { 3 } else { 1 };
        let sw = w / states;
        for i in 0..states {
            let st = State::ALL[i as usize];
            let r = rf(x + sw * i, y, sw, h).shrink((2.0 * s).round());
            let rad = 4.0 * s;
            match (on, st) {
                (true, State::Normal) => c.rrect(r, rad, t.accent, 0.20),
                (true, State::Hover) => c.rrect(r, rad, t.accent, 0.30),
                (true, State::Pressed) => c.rrect(r, rad, t.accent, 0.42),
                (false, State::Hover) => c.rrect(r, rad, t.hover, 1.0),
                (false, State::Pressed) => c.rrect(r, rad, t.pressed, 1.0),
                (false, State::Normal) => {}
            }
            let col = if on {
                t.accent
            } else if st == State::Hover {
                t.text
            } else {
                t.text.mix(t.dim, 0.35)
            };
            let size = (r.w.min(r.h) * 0.62).min(16.0 * s).round();
            let drawn = icon
                .and_then(vicons::name_of)
                .map(|n| vicons::draw(c, n, r, size, col, (1.4 * s).max(1.2)))
                .unwrap_or(false);
            if !drawn && !text.is_empty() {
                label(c, r, &text, col, s, false);
            }
        }
    }

    fn studio_knob_stack(&self, c: &mut Canvas, src: Option<&Pixmap>) {
        let (w, h) = (self.t.w, self.t.h);
        let vertical = h >= w;
        let size = w.min(h);
        let n = (w.max(h)).div_ceil(size).max(2);
        let bipolar = self.name.contains("pan") || self.name.contains("wid");
        for i in 0..n {
            if i == 0 && self.name.contains("send_knob") {
                continue;
            }
            if let Some(src) = src {
                let (x0, y0) = if vertical {
                    (0, i * size)
                } else {
                    (i * size, 0)
                };
                if super::max_alpha(src, x0, y0, size, size) < 48 {
                    continue;
                }
            }
            let v = i as f32 / (n - 1) as f32;
            let (cx, cy) = if vertical {
                (w as f32 * 0.5, (i * size) as f32 + size as f32 * 0.5)
            } else {
                ((i * size) as f32 + size as f32 * 0.5, h as f32 * 0.5)
            };
            self.studio_knob(c, cx, cy, size as f32 - 1.0, Some(v), bipolar);
        }
    }

    /// A small round knob: a thin track ring, the value as an accent arc,
    /// a flat cap and a short pointer. Without a value it is the body
    /// REAPER draws its own pointer on.
    fn studio_knob(
        &self,
        c: &mut Canvas,
        cx: f32,
        cy: f32,
        size: f32,
        v: Option<f32>,
        bipolar: bool,
    ) {
        let p = self.p;
        let t = self.tones();
        let s = self.s;
        let r = size * 0.5;
        let a0 = (-135.0f32).to_radians();
        let a1 = (135.0f32).to_radians();
        let ring_w = (size * 0.11).clamp(1.5, 2.6 * s);
        let ring_r = r - ring_w * 0.5 - 0.3;
        let track = if p.light {
            t.panel.mix(Rgb::BLACK, 0.16)
        } else {
            t.panel.mix(Rgb::BLACK, 0.45)
        };
        c.arc(cx, cy, ring_r, a0, a1, track, 1.0, ring_w);
        let cap_r = (ring_r - ring_w * 0.5 - (1.2 * s).max(1.0)).max(2.0);
        let cap = if p.light {
            Rgb::WHITE.mix(t.panel, 0.25)
        } else {
            t.panel.mix(Rgb::WHITE, 0.16)
        };
        // A very soft shadow, then the flat cap.
        c.circle(
            cx,
            cy + 0.6 * s,
            cap_r + 0.4,
            Rgb::BLACK,
            if p.light { 0.12 } else { 0.30 },
        );
        c.circle(cx, cy, cap_r, cap, 1.0);
        if p.light {
            c.ring(cx, cy, cap_r - 0.25, Rgb::BLACK, 0.10, 0.6);
        }
        let Some(v) = v else { return };
        let av = a0 + (a1 - a0) * v.clamp(0.0, 1.0);
        let from = if bipolar { 0.0 } else { a0 };
        let (lo, hi) = if av < from { (av, from) } else { (from, av) };
        if hi - lo > 0.02 {
            c.arc(cx, cy, ring_r, lo, hi, t.accent, 1.0, ring_w);
        } else if bipolar {
            // The centre: a short tick so the knob never looks empty.
            c.arc(cx, cy, ring_r, -0.06, 0.06, t.accent, 1.0, ring_w);
        }
        let (sn, co) = (av.sin(), av.cos());
        let pc = if p.light { t.text } else { Rgb(246, 244, 240) };
        c.line(
            cx + sn * cap_r * 0.25,
            cy - co * cap_r * 0.25,
            cx + sn * cap_r * 0.78,
            cy - co * cap_r * 0.78,
            pc,
            1.0,
            (size * 0.08).clamp(1.2, 1.9 * s),
        );
    }

    /// A fader thumb: a flat cap with a soft shadow and an accent line
    /// across its middle.
    fn studio_thumb(&self, c: &mut Canvas) {
        let p = self.p;
        let t = self.tones();
        let s = self.s;
        let e = self.content();
        if self.name.contains("scrollthumb") {
            let r = e.shrink(1.0);
            c.rrect(r, r.h.min(r.w) * 0.5, t.dim, 0.55);
            return;
        }
        let vertical =
            (e.h > e.w * 1.15 || self.name.contains("vert")) && !self.name.contains("horz");
        // A vertical fader moves up and down: its cap is wide and short;
        // the picture of a horizontal one is tall and narrow.
        let r = if vertical {
            let w = e.w.min(18.0 * s).max(6.0);
            let h = (w * 1.45).min(e.h - 2.0 * s);
            R::new(
                (e.cx() - w * 0.5).round(),
                (e.cy() - h * 0.5).round(),
                w.round(),
                h.round(),
            )
        } else {
            let h = e.h.min(18.0 * s).max(6.0);
            let w = (h * 0.62).min(e.w - 2.0 * s).max(5.0);
            R::new(
                (e.cx() - w * 0.5).round(),
                (e.cy() - h * 0.5).round(),
                w.round(),
                h.round(),
            )
        };
        let rad = (2.5 * s).min(r.w.min(r.h) * 0.3);
        c.rrect(
            R::new(r.x, r.y + 1.0 * s, r.w, r.h),
            rad,
            Rgb::BLACK,
            if p.light { 0.14 } else { 0.40 },
        );
        let cap = if p.light {
            Rgb::WHITE.mix(t.panel, 0.15)
        } else {
            t.panel.mix(Rgb::WHITE, 0.20)
        };
        c.rrect(r, rad, cap, 1.0);
        if p.light {
            c.rrect_stroke(r.shrink(0.5), rad, Rgb::BLACK, 0.16, 1.0);
        }
        let lw = (1.5 * s).max(1.0).round();
        if vertical {
            c.rect(
                R::new(
                    r.x + 2.0 * s,
                    (r.cy() - lw * 0.5).round(),
                    r.w - 4.0 * s,
                    lw,
                ),
                t.accent,
                1.0,
            );
        } else {
            c.rect(
                R::new(
                    (r.cx() - lw * 0.5).round(),
                    r.y + 2.0 * s,
                    lw,
                    r.h - 4.0 * s,
                ),
                t.accent,
                1.0,
            );
        }
    }

    /// A meter strip for a layout that has one: the four level zones in
    /// the signal colours (REAPER draws the NIRUX layout's meters itself).
    fn studio_meter_strip(&self, c: &mut Canvas) {
        let p = self.p;
        let (w, h) = (self.t.w, self.t.h);
        let vertical = self.name.contains("_v");
        let (across, along) = if vertical { (w, h) } else { (h, w) };
        let slice = (across / 8).max(1);
        let zones = [signal::GREEN, signal::YELLOW, signal::ORANGE, signal::RED];
        let bg = meter_bg(p);
        for (z, col) in zones.iter().enumerate() {
            for lit in [false, true] {
                let a0 = (z as u32 * 2 + lit as u32) * slice;
                let fill = if lit { *col } else { bg.mix(*col, 0.10) };
                let r = if vertical {
                    rf(a0, 0, slice, along)
                } else {
                    rf(0, a0, along, slice)
                };
                c.rect(r, fill, 1.0);
            }
        }
    }

    fn studio_meter_clip(&self, c: &mut Canvas) {
        let p = self.p;
        let (w, h) = (self.t.w, self.t.h);
        let bg = meter_bg(p);
        let off = bg.mix(signal::RED, 0.18);
        if self.name.contains("rms") {
            c.rect(rf(0, 0, w, h / 2), bg, 1.0);
            c.rect(rf(0, h / 2, w, h - h / 2), p.cool, 1.0);
            return;
        }
        if w >= h {
            c.rect(rf(0, 0, w / 2, h), off, 1.0);
            c.rect(rf(w / 2, 0, w - w / 2, h), signal::RED, 1.0);
        } else {
            c.rect(rf(0, 0, w, h / 2), off, 1.0);
            c.rect(rf(0, h / 2, w, h - h / 2), signal::RED, 1.0);
        }
    }

    /// Piano keys: clean ivory and graphite, the accent when selected.
    fn studio_piano(&self, c: &mut Canvas) {
        let p = self.p;
        let e = self.element();
        let sel = self.name.ends_with("_sel");
        if self.name.contains("black") {
            let base = Rgb(38, 39, 42).mix(p.theme.background, 0.2);
            let col = if sel {
                p.k.accent.mix(Rgb::BLACK, 0.35)
            } else {
                base
            };
            c.rect(e, col, 1.0);
        } else {
            let base = Rgb(238, 236, 232).mix(p.theme.foreground, 0.04);
            let col = if sel {
                base.mix(p.k.accent, 0.45)
            } else {
                base
            };
            c.rect(e, col, 1.0);
            c.rect(R::new(e.x, e.bottom() - 1.0, e.w, 1.0), Rgb::BLACK, 0.16);
        }
    }

    /// MIDI note colours by velocity: the accent from a muted, quiet tone
    /// to its full colour and a bright top, one hue across.
    fn studio_colormap(&self, c: &mut Canvas) {
        let p = self.p;
        let k = &p.k;
        let (w, h) = (self.t.w, self.t.h);
        let quiet = if p.light {
            k.accent.mix(Rgb::WHITE, 0.55)
        } else {
            k.accent.mix(p.arrange, 0.55)
        };
        let loud = if p.light {
            k.accent.mix(Rgb::BLACK, 0.25)
        } else {
            k.accent.mix(Rgb::WHITE, 0.30)
        };
        for x in 0..w as usize {
            let t = x as f32 / (w as f32 - 1.0).max(1.0);
            let col = if t < 0.7 {
                quiet.mix(k.accent, t / 0.7)
            } else {
                k.accent.mix(loud, (t - 0.7) / 0.3)
            };
            for y in 0..h as usize {
                let v = if y < 64 {
                    col
                } else if y == 64 {
                    col.mix(Rgb::BLACK, 0.5)
                } else if y <= 128 {
                    col.mix(Rgb::WHITE, 0.5)
                } else {
                    col.mix(Rgb::WHITE, 0.8)
                };
                c.rect(rf(x as u32, y as u32, 1, 1), v, 1.0);
            }
        }
    }

    fn studio_list_rows(&self, c: &mut Canvas) {
        let p = self.p;
        let t = self.tones();
        let s = self.s;
        let (x, y, w, h) = self.t.content();
        let n = self.name;
        let vertical =
            h % 3 == 0 && (n.contains("fxlist") || n.contains("sendlist") || n.contains("fxparm"));
        let lit = if n.contains("byp") || n.contains("mute") {
            Lit::Warn
        } else if n.contains("off") || n.contains("empty") {
            Lit::Empty
        } else {
            Lit::Off
        };
        let states: Vec<R> = if vertical {
            let sh = h / 3;
            (0..3).map(|i| rf(x, y + sh * i, w, sh)).collect()
        } else if w % 3 == 0 {
            let sw = w / 3;
            (0..3).map(|i| rf(x + sw * i, y, sw, h)).collect()
        } else {
            vec![rf(x, y, w, h)]
        };
        let base = if p.light {
            t.panel.mix(Rgb::WHITE, 0.45)
        } else {
            t.panel.mix(Rgb::BLACK, 0.22)
        };
        for (i, r) in states.iter().enumerate() {
            let st = State::ALL[i.min(2)];
            let fill = match lit {
                Lit::Empty => t.panel.mix(base, 0.4),
                _ => base,
            };
            let fill = match st {
                State::Hover => fill.mix(t.hover, 0.6),
                State::Pressed => fill.mix(t.accent, 0.18),
                State::Normal => fill,
            };
            let rr = r.shrink(0.5);
            c.rrect(rr, 2.5 * s, fill, 1.0);
            if rr.h >= 8.0 && !n.contains("empty") {
                let bar = match lit {
                    Lit::Off => Some((t.accent, 1.0)),
                    Lit::Warn => Some((signal::RED.mix(t.dim, 0.4), 0.8)),
                    _ => None,
                };
                if let Some((col, a)) = bar {
                    let bw = (2.0 * s).round().max(2.0);
                    c.rrect(
                        R::new(rr.x + 1.5 * s, rr.y + 2.0 * s, bw, rr.h - 4.0 * s),
                        bw * 0.5,
                        col,
                        a,
                    );
                }
            }
        }
    }

    /// REAPER's scrollbar atlas (204 x 238) in the Studio style: a flat
    /// track the colour of the view and a slim rounded thumb that lights in
    /// the accent while it is dragged. The markers stay where REAPER reads
    /// them.
    fn studio_scrollbar(&self, c: &mut Canvas, src: Option<&Pixmap>) -> bool {
        let p = self.p;
        let t = self.tones();
        if (self.t.w, self.t.h) != SCROLLBAR_SIZE {
            return false;
        }
        if let Some(src) = src {
            if !SCROLLBAR_MARKS.iter().all(|&(x, y, w, h)| {
                (0..w).all(|i| {
                    (0..h).all(|j| {
                        let px = src.pixels()[((y + j) * src.width() + x + i) as usize];
                        is_marker(&px)
                    })
                })
            }) {
                return false;
            }
        }
        let track = p.arrange;
        c.rect(rf(0, 0, 204, 35), track, 1.0);
        c.rect(rf(168, 36, 36, 53), track, 1.0);
        c.rect(rf(168, 90, 36, 148), track, 1.0);
        // A hairline where the bar meets the view.
        c.rect(rf(0, 0, 204, 1), t.sep, 0.6);
        c.rect(rf(168, 90, 1, 148), t.sep, 0.6);
        for (i, st) in State::ALL.iter().enumerate() {
            let i = i as u32;
            self.studio_scroll_thumb(c, rf(3, 40 + 17 * i, 163, 11), *st, false);
            self.studio_scroll_thumb(c, rf(3 + 17 * i, 94, 11, 141), *st, true);
        }
        c.rect(rf(111, 100, 57, 138), track, 1.0);
        let names = ["up", "left", "right", "down", "plus", "minus"];
        for (j, name) in names.iter().enumerate() {
            for (i, st) in State::ALL.iter().enumerate() {
                let cx = 121 + 17 * i as u32;
                let cy = 129 + 20 * j as u32;
                let r = rf(cx - 7, cy - 7, 15, 15);
                let col = match st {
                    State::Normal => t.dim,
                    State::Hover => t.text,
                    State::Pressed => t.accent,
                };
                if *st != State::Normal {
                    c.rrect(r, 3.0, t.hover, 0.8);
                }
                vicons::draw(c, name, r, 10.0, col, 1.2);
            }
        }
        c.rect(rf(161, 105, 2, 9), t.dim, 0.6);
        c.rect(rf(144, 115, 9, 2), t.dim, 0.6);
        for &(x, y, w, h) in SCROLLBAR_MARKS {
            c.rect(rf(x, y, w, h), Rgb(255, 0, 255), 1.0);
        }
        true
    }

    /// A slim scrollbar thumb, inset from the part REAPER cuts.
    fn studio_scroll_thumb(&self, c: &mut Canvas, r: R, st: State, vertical: bool) {
        let t = self.tones();
        let r = if vertical {
            R::new(r.x + 2.0, r.y, r.w - 4.0, r.h)
        } else {
            R::new(r.x, r.y + 2.0, r.w, r.h - 4.0)
        };
        let rad = r.w.min(r.h) * 0.5;
        let (col, a) = match st {
            State::Normal => (t.dim, 0.45),
            State::Hover => (t.text, 0.55),
            State::Pressed => (t.accent, 0.95),
        };
        c.rrect(r, rad, col, a);
    }

    fn studio_arrows(&self, c: &mut Canvas) {
        let t = self.tones();
        let (w, h) = (self.t.w, self.t.h);
        let e = rf(0, 0, w, h);
        let horiz = self.name.contains("lr");
        let (a, b) = if horiz {
            (
                R::new(e.x, e.y, e.w * 0.5, e.h),
                R::new(e.cx(), e.y, e.w * 0.5, e.h),
            )
        } else {
            (
                R::new(e.x, e.y, e.w, e.h * 0.5),
                R::new(e.x, e.cy(), e.w, e.h * 0.5),
            )
        };
        let (na, nb) = if horiz {
            ("left", "right")
        } else {
            ("up", "down")
        };
        for (r, n) in [(a, na), (b, nb)] {
            let size = (r.w.min(r.h) * 0.6).min(12.0 * self.s).round();
            vicons::draw(c, n, r, size, t.dim, (1.3 * self.s).max(1.1));
        }
    }

    pub(super) fn studio_background(&self, c: &mut Canvas) {
        let p = self.p;
        let k = &p.k;
        let t = self.tones();
        let n = self.name;
        let e = self.element();
        let fx = self.t.fixed();
        let sel = n.contains("sel");
        let s = self.s;
        let line = (1.0f32).max(s.floor());
        if n.starts_with("folder_") {
            return;
        }
        if n.starts_with("item_seldot") {
            c.circle(e.cx(), e.cy(), e.w.min(e.h) * 0.32, k.accent, 1.0);
            return;
        }
        if n.starts_with("toosmall") {
            let name = if n.ends_with("_b") { "down" } else { "right" };
            vicons::draw(c, name, e, e.w.min(e.h).round(), t.dim, 1.0);
            return;
        }
        if n.starts_with("transport_status") {
            c.rrect(e, 4.0 * s, p.edit_bg, 1.0);
            if n.ends_with("err") {
                c.rrect(e, 4.0 * s, p.rec, 0.22);
            }
            return;
        }
        if n.starts_with("transport_bpm")
            || n.contains("playspeedbg")
            || n.starts_with("transport_edit")
        {
            c.rrect(e, 3.0 * s, p.edit_bg, 1.0);
            return;
        }
        if n.starts_with("transport_bg") {
            c.rect(e, p.window, 1.0);
            self.studio_wood(c);
            return;
        }
        if n.contains("namebg")
            || n.contains("_label")
            || n == "mcp_recinput"
            || n == "tcp_recinput"
        {
            // Name and value fields: a quiet recessed field.
            let base = if p.light {
                t.panel.mix(Rgb::WHITE, 0.55)
            } else {
                t.panel.mix(Rgb::BLACK, 0.24)
            };
            let fill = if sel { base.mix(k.accent, 0.08) } else { base };
            let rad = (3.0 * s).min(e.h * 0.35);
            // Studio Wood: a thin rail of wood under the name.
            let rail = super::wood::RAIL * s;
            let field = if self.p.wood.is_some()
                && self.p.studio_wood
                && n.starts_with("mcp_namebg")
                && fx.b as f32 >= rail.round() + 1.0
            {
                R::new(e.x, e.y, e.w, e.h - rail.round() - (1.0 * s).round())
            } else {
                e
            };
            c.rrect(field, rad, fill, 1.0);
            self.studio_wood(c);
            return;
        }
        if n.contains("idxbg") {
            // The number sits on the panel; a selected mixer strip marks
            // its number with a soft accent chip.
            // Studio Wood in a local layout: a rail at the top, the chip
            // below it.
            let rail = self.idx_rail();
            if sel && n.starts_with("mcp") {
                let mut r = e.shrink((2.0 * s).round());
                if let Some(w) = rail {
                    let top = w.bottom() + (1.0 * s).round();
                    r = R::new(r.x, top.max(r.y), r.w, (r.bottom() - top.max(r.y)).max(1.0));
                }
                c.rrect(r, 3.0 * s, k.accent, 0.24);
            }
            if rail.is_some() {
                self.studio_wood(c);
            }
            return;
        }
        if n.contains("iconbg") {
            return;
        }
        if n.starts_with("meter_bg") {
            c.rect(e, meter_bg(p), 1.0);
            return;
        }
        if n.contains("fxlist_bg")
            || n.contains("sendlist_bg")
            || n.contains("fxparm_bg")
            || n == "mcp_sendlist_meter"
        {
            c.rect(e, t.panel.mix(t.field, 0.5), 1.0);
            return;
        }
        if n.contains("volbg") || n.contains("panbg") || n.contains("widthbg") {
            self.studio_slider_track(c, e);
            return;
        }
        if n.starts_with("envcp_bg") {
            let fill = if sel {
                p.tcp_sel
            } else {
                t.panel.mix(t.field, 0.18)
            };
            c.rect(e, fill, 1.0);
            if fx.b >= 1 {
                c.rect(R::new(e.x, e.bottom() - line, e.w, line), t.sep, 1.0);
            }
            return;
        }
        if n.starts_with("item_bg") {
            c.rect(e, if sel { p.item_sel } else { p.item }, 1.0);
            return;
        }
        // Track and mixer panels: opaque and flat, a clear stripe for the
        // track colour, a hairline between tracks.
        let mcp = n.starts_with("mcp") || n.contains("mixer");
        let base = if mcp { p.mcp } else { p.tcp };
        let base = if n.contains("main") {
            base.mix(t.field, 0.12)
        } else {
            base
        };
        let fill = if sel {
            if mcp {
                p.mcp_sel
            } else {
                p.tcp_sel
            }
        } else {
            base
        };
        let body = match stripe(self.t) {
            Some(Stripe::Left(w)) => R::new(e.x + w as f32, e.y, e.w - w as f32, e.h),
            Some(Stripe::Top(h)) => R::new(e.x, e.y + h as f32, e.w, e.h - h as f32),
            None => e,
        };
        c.rect(body, fill, 1.0);
        if sel {
            // The selected track: a fine accent line along the stripe.
            match stripe(self.t) {
                Some(Stripe::Left(_)) => {
                    c.rect(R::new(body.x, body.y, line, body.h), k.accent, 0.9)
                }
                Some(Stripe::Top(_)) => c.rect(R::new(body.x, body.y, body.w, line), k.accent, 0.9),
                None => {}
            }
        }
        if mcp {
            if fx.l >= 1 {
                c.rect(R::new(e.x, e.y, line, e.h), t.sep, 1.0);
            }
            self.studio_wood(c);
        } else {
            if fx.b >= 1 {
                c.rect(R::new(e.x, e.bottom() - line, e.w, line), t.sep, 1.0);
            }
            if fx.r >= 1 {
                c.rect(R::new(e.right() - line, e.y, line, e.h), t.sep, 1.0);
            }
        }
    }

    /// A fader or pan slider track: a thin rounded line in the field tone.
    fn studio_slider_track(&self, c: &mut Canvas, e: R) {
        let t = self.tones();
        let n = self.name;
        let vertical = n.contains("vert")
            || (n.starts_with("mcp") && n.contains("volbg") && !n.contains("horz"));
        let g = (3.0 * self.s).round().max(2.0);
        let col = if self.p.light {
            t.panel.mix(Rgb::BLACK, 0.20)
        } else {
            t.panel.mix(Rgb::BLACK, 0.50)
        };
        if vertical {
            let x = (e.cx() - g * 0.5).round();
            let r = R::new(x, e.y + 2.0, g, (e.h - 4.0).max(1.0));
            c.rrect(r, g * 0.5, col, 1.0);
        } else {
            let y = (e.cy() - g * 0.5).round();
            let r = R::new(e.x + 1.0, y, (e.w - 2.0).max(1.0), g);
            c.rrect(r, g * 0.5, col, 1.0);
            if n.contains("pan") || n.contains("width") {
                c.rect(
                    R::new(e.cx().round(), y - g * 0.5, 1.0, g * 2.0),
                    t.dim,
                    0.8,
                );
            }
        }
    }
}

/// A label drawn three times as wide and then narrowed to a third, so it
/// reads normally when REAPER stretches one state of the picture to three
/// times its width (the master's mono and stereo button).
fn squeezed_label(c: &mut Canvas, area: R, text: &str, col: Rgb, s: f32) {
    const K: usize = 3;
    let (w, h) = (
        area.w.floor().max(1.0) as usize,
        area.h.ceil().max(1.0) as usize,
    );
    let Some(mut tmp) = Pixmap::new((w * K) as u32, h as u32) else {
        return;
    };
    {
        let mut tc = Canvas::new(&mut tmp, 1.0, &mut *c.fonts);
        label(
            &mut tc,
            R::new(0.0, 0.0, (w * K) as f32, h as f32),
            text,
            col,
            s,
            false,
        );
    }
    let (x0, y0) = (area.x.round() as i64, area.y.round() as i64);
    let (pw, ph) = (c.pm.width() as i64, c.pm.height() as i64);
    let src = tmp.data();
    let dst = c.pm.data_mut();
    for y in 0..h {
        for x in 0..w {
            let (dx, dy) = (x0 + x as i64, y0 + y as i64);
            if dx < 0 || dy < 0 || dx >= pw || dy >= ph {
                continue;
            }
            let mut acc = [0u32; 4];
            for j in 0..K {
                let i = (y * w * K + x * K + j) * 4;
                for (a, v) in acc.iter_mut().zip(&src[i..i + 4]) {
                    *a += *v as u32;
                }
            }
            let p = acc.map(|v| v / K as u32);
            let d = ((dy * pw + dx) * 4) as usize;
            let inv = 255 - p[3];
            for ch in 0..4 {
                dst[d + ch] = (p[ch] + dst[d + ch] as u32 * inv / 255).min(255) as u8;
            }
        }
    }
}

/// The background of a meter.
pub fn meter_bg(p: &Pal) -> Rgb {
    let t = tones(p);
    if p.light {
        t.panel.mix(Rgb::BLACK, 0.16)
    } else {
        t.panel.mix(Rgb::BLACK, 0.55)
    }
}

/// A short label in Noto Sans, centred, as large as fits (letters drop off
/// the end when even the smallest size does not fit).
fn label(c: &mut Canvas, area: R, text: &str, col: Rgb, s: f32, big: bool) {
    let max = if big { 13.0 * s } else { 11.5 * s };
    let min = 8.0 * s.min(1.25);
    let mut size = (area.h * 0.62).min(max).max(min);
    let mut text = text.to_string();
    let spacing = 0.25 * s;
    loop {
        let w = c.text_width(Font::Sans, size, &text, spacing);
        if w <= area.w - 2.0 {
            break;
        }
        if size > min {
            size = (size - 0.5).max(min);
            continue;
        }
        let words: String = text.chars().filter(|c| *c != ' ').collect();
        if words.chars().count() <= 1 {
            break;
        }
        text = words.chars().take(words.chars().count() - 1).collect();
    }
    // Centre the capitals: Noto Sans capitals are 0.714 of the size.
    let ascent = c.fonts.ascent(Font::Sans, size);
    let cap = 0.714 * size;
    let y = (area.cy() + cap * 0.5 - ascent).round();
    let x = area.cx();
    c.text_spaced(
        Font::Sans,
        size,
        x,
        y,
        Align::Center,
        col,
        1.0,
        &text,
        spacing,
    );
    // A second pass a fraction to the right: a semibold weight for the
    // short state letters, which read better that way at small sizes.
    if text.chars().count() <= 3 && size >= 9.5 {
        c.text_spaced(
            Font::Sans,
            size,
            x + 0.35,
            y,
            Align::Center,
            col,
            0.55,
            &text,
            spacing,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate::{fallback_templates_for, Variant};
    use crate::palette::{Choice, THEMES};
    use crate::template::{parse_table, Frame};
    use niruaudio::gui::canvas::Fonts;

    fn studio(slug: &str) -> Pal {
        Variant::Studio.apply(&Pal::resolve(&Choice::parse(slug).unwrap()))
    }

    fn render(t: &Template, p: &Pal, fonts: &mut Fonts) -> Pixmap {
        super::super::render(t, p, fonts, None, &|_| Some((4, 4)))
    }

    #[test]
    fn every_picture_keeps_size_and_markers_in_dark_and_light() {
        let mut fonts = Fonts::new();
        for slug in ["noir", "carl-larsson"] {
            let p = studio(slug);
            let list = fallback_templates_for(&p);
            assert!(list.iter().all(|t| !t.name().starts_with("meter_strip")));
            for t in &list {
                let pm = render(t, &p, &mut fonts);
                assert_eq!((pm.width(), pm.height()), (t.w, t.h), "{}", t.path);
                if let Some(f) = &t.frame {
                    assert_eq!(
                        Frame::from_pixmap(&pm).as_ref(),
                        Some(f),
                        "{slug}: {}",
                        t.path
                    );
                }
            }
        }
    }

    #[test]
    fn replaced_pictures_keep_their_inner_markers() {
        let p = studio("noir");
        let mut fonts = Fonts::new();
        let table =
            parse_table("scrollbar 20 12\ntrack_fx_norm_ol 12 8\ntoolbar_save 90 30\n").unwrap();
        for t in &table {
            let mut src = Pixmap::new(t.w, t.h).unwrap();
            src.fill(tiny_skia::Color::from_rgba8(51, 51, 51, 255));
            let pink = tiny_skia::ColorU8::from_rgba(255, 0, 255, 255).premultiply();
            let yellow = tiny_skia::ColorU8::from_rgba(255, 255, 0, 255).premultiply();
            let w = t.w as usize;
            for x in 0..w {
                src.pixels_mut()[5 * w + x] = pink;
            }
            src.pixels_mut()[w + 3] = yellow;
            let pm = super::super::render(t, &p, &mut fonts, Some(&src), &|_| Some((4, 4)));
            for (i, (a, b)) in src.pixels().iter().zip(pm.pixels()).enumerate() {
                if is_marker(a) {
                    assert_eq!(a, b, "{} pixel {}", t.path, i);
                }
            }
        }
    }

    #[test]
    fn the_scrollbar_atlas_keeps_reapers_markers() {
        let p = studio("nord");
        let mut fonts = Fonts::new();
        let t = parse_table("scrollbar 204 238\n").unwrap().remove(0);
        let pm = render(&t, &p, &mut fonts);
        for &(x, y, w, h) in SCROLLBAR_MARKS {
            for j in 0..h {
                for i in 0..w {
                    let px = pm.pixels()[((y + j) * 204 + x + i) as usize];
                    assert!(is_marker(&px), "({}, {})", x + i, y + j);
                }
            }
        }
    }

    #[test]
    fn panels_leave_a_clear_stripe_for_the_track_colour() {
        let mut fonts = Fonts::new();
        for slug in ["noir", "carl-larsson"] {
            let p = studio(slug);
            let list = fallback_templates_for(&p);
            for name in ["tcp_bg", "tcp_bgsel", "mcp_bg", "mcp_bgsel"] {
                let t = list.iter().find(|t| t.path == name).unwrap();
                let pm = render(t, &p, &mut fonts);
                let at = |x: u32, y: u32| pm.pixels()[(y * pm.width() + x) as usize];
                let (cx, cy, cw, ch) = t.content();
                let mid = (cx + cw / 2, cy + ch / 2);
                match stripe(t).unwrap_or_else(|| panic!("{name} has no stripe")) {
                    Stripe::Left(w) => {
                        assert!(w >= 3);
                        assert_eq!(at(cx, mid.1).alpha(), 0, "{name}");
                        assert_eq!(at(cx + w - 1, mid.1).alpha(), 0, "{name}");
                    }
                    Stripe::Top(h) => {
                        assert!(h >= 3);
                        assert_eq!(at(mid.0, cy).alpha(), 0, "{name}");
                    }
                }
                // The panel itself is opaque.
                assert_eq!(at(mid.0, mid.1).alpha(), 255, "{name}");
            }
        }
    }

    #[test]
    fn light_and_dark_tones_read() {
        for (slug, _) in THEMES {
            let p = studio(slug);
            let t = tones(&p);
            let c = |a: Rgb, b: Rgb| (a.luma() - b.luma()).abs();
            assert!(c(t.text, t.panel) > 0.45, "{slug}: text on panel");
            assert!(c(t.text, t.raised) > 0.4, "{slug}: text on a button");
            assert!(c(t.raised, t.panel) > 0.015, "{slug}: buttons stand off");
            assert!(c(p.k.text, p.window) > 0.4, "{slug}: text on window");
            assert!(c(p.item, p.lane_a) > 0.06, "{slug}: items on lanes");
            assert!(
                c(p.grid_bar, p.arrange) > c(p.grid, p.arrange),
                "{slug}: bar over beat"
            );
            // Labels on filled buttons pick a readable ink.
            for fill in [p.k.accent, p.solo, p.mute, p.rec] {
                assert!(c(ink_on(fill), fill) > 0.35, "{slug}: ink on {fill:?}");
            }
            assert_eq!(p.light, slug == &"carl-larsson");
        }
    }

    #[test]
    fn on_buttons_take_the_accent_or_their_signal_colour() {
        let mut fonts = Fonts::new();
        for slug in ["noir", "carl-larsson"] {
            let p = studio(slug);
            let has = |name: &str, col: Rgb, fonts: &mut Fonts| {
                let t = parse_table(&format!("{name} 60 20\n")).unwrap().remove(0);
                let pm = render(&t, &p, fonts);
                pm.pixels().iter().any(|px| {
                    let c = px.demultiply();
                    c.alpha() == 255
                        && (c.red() as i32 - col.0 as i32).abs() < 3
                        && (c.green() as i32 - col.1 as i32).abs() < 3
                        && (c.blue() as i32 - col.2 as i32).abs() < 3
                })
            };
            assert!(has("track_fx_norm", p.k.accent, &mut fonts), "{slug} fx");
            assert!(has("track_solo_on", p.solo, &mut fonts), "{slug} solo");
            assert!(has("track_mute_on", p.mute, &mut fonts), "{slug} mute");
            assert!(has("track_recarm_on", p.rec, &mut fonts), "{slug} arm");
            assert!(
                !has("track_mute_off", p.mute, &mut fonts),
                "{slug} mute off"
            );
        }
    }

    #[test]
    fn line_icons_for_the_toolbar() {
        let p = studio("noir");
        let mut fonts = Fonts::new();
        let t = parse_table("toolbar_save 90 30\n").unwrap().remove(0);
        let pm = render(&t, &p, &mut fonts);
        // The icon is smooth: anti-aliased edge pixels, not only solid dots.
        let partial = pm
            .pixels()
            .iter()
            .filter(|px| px.alpha() > 0 && px.alpha() < 255)
            .count();
        assert!(partial > 20, "{partial}");
    }
}
