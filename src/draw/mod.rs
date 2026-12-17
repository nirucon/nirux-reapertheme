//! Every theme image, drawn by what its name says it is. The geometry
//! (size, states, markers) always comes from the template, so a picture
//! fits exactly where the layout expects it.
pub mod icons;
pub mod parts;
pub mod remap;
pub mod studio;
pub mod vicons;
pub mod wood;

use crate::palette::Pal;
use crate::template::Template;
use niruaudio::gui::canvas::{Canvas, Fonts, R};
use niruaudio::gui::theme::Rgb;
use parts::{Lit, State};
use tiny_skia::Pixmap;

/// What an image is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Overlay,
    KnobStack,
    KnobBody,
    ItemVolKnob,
    Thumb,
    MeterStrip,
    MeterClip,
    MeterBg,
    MeterOverlay,
    MeterIcon,
    Vu,
    Piano,
    Colormap,
    Scrollbar,
    Toolbar,
    ListRow,
    Arrows,
    Background,
    Transport,
    Button,
    Unknown,
}

pub fn classify(name: &str) -> Kind {
    let n = name;
    if n.ends_with("_ol") {
        return Kind::Overlay;
    }
    if n.contains("knob_stack") {
        return Kind::KnobStack;
    }
    if n == "item_volknob" {
        return Kind::ItemVolKnob;
    }
    if n.contains("knob") {
        return Kind::KnobBody;
    }
    if n.contains("thumb") || n == "envcp_fader" {
        return Kind::Thumb;
    }
    if n.starts_with("meter_strip") {
        return Kind::MeterStrip;
    }
    if n.starts_with("meter_clip") {
        return Kind::MeterClip;
    }
    if n.starts_with("meter_bg") {
        return Kind::MeterBg;
    }
    if n.starts_with("meter_ol") {
        return Kind::MeterOverlay;
    }
    if n.starts_with("meter_") {
        return Kind::MeterIcon;
    }
    if matches!(n, "tcp_vu" | "mcp_vu" | "mcp_master_vu") {
        return Kind::Vu;
    }
    if n.starts_with("piano_") {
        return Kind::Piano;
    }
    if n.ends_with("colormap") {
        return Kind::Colormap;
    }
    if n.starts_with("scrollbar") {
        return Kind::Scrollbar;
    }
    if n.starts_with("toolbar_") {
        return Kind::Toolbar;
    }
    if n.contains("arrowbuttons") || n.ends_with("_arrows") || n.contains("_arrows_") {
        return Kind::Arrows;
    }
    if (n.contains("fxlist_") || n.contains("sendlist_") || n.contains("fxparm_"))
        && !n.ends_with("_bg")
        && !n.contains("sendlist_meter")
    {
        return Kind::ListRow;
    }
    if is_background(n) {
        return Kind::Background;
    }
    if n.starts_with("transport_") {
        return Kind::Transport;
    }
    Kind::Button
}

fn is_background(n: &str) -> bool {
    n.contains("bg")
        || n.ends_with("_label")
        || n.starts_with("folder_")
        || n.starts_with("toosmall")
        || n == "mcp_recinput"
        || n == "tcp_recinput"
        || n == "mcp_sendlist_meter"
        || n.starts_with("item_seldot")
}

/// Pictures the generator leaves to REAPER in the fallback (it draws them
/// from the theme colours) but repaints in a local layout.
pub fn fallback_skips(name: &str) -> bool {
    name.starts_with("item_bg")
}

/// Draw one image. `src` is the picture being replaced, in a local layout;
/// `sibling` gives the size of another image in the same folder.
pub fn render(
    t: &Template,
    p: &Pal,
    fonts: &mut Fonts,
    src: Option<&Pixmap>,
    sibling: &dyn Fn(&str) -> Option<(u32, u32)>,
) -> Pixmap {
    let mut pm = Pixmap::new(t.w.max(1), t.h.max(1)).expect("image size");
    let name = t.name();
    let kind = classify(&name);
    {
        let mut c = Canvas::new(&mut pm, 1.0, fonts);
        let s = t.scale();
        let d = Draw {
            t,
            p,
            s,
            name: &name,
        };
        let drawn = d.draw(&mut c, kind, src, sibling);
        if !drawn {
            if let Some(src) = src {
                let pix = if kind == Kind::Toolbar && !p.studio {
                    (2.0 * s).round() as u32
                } else {
                    1
                };
                pm = remap::repaint(p, src, pix.max(1));
            } else {
                let mut c = Canvas::new(&mut pm, 1.0, fonts);
                d.button_strip(&mut c, &face_of(&name, p));
            }
        }
    }
    if let Some(f) = &t.frame {
        f.apply(&mut pm);
    }
    if let Some(src) = src {
        keep_markers(src, &mut pm);
    }
    pm
}

/// REAPER reads opaque pure pink and yellow pixels as layout markers: on
/// the edges for stretching, and inside atlases such as `scrollbar` to find
/// the thumb and track parts. Every marker of the replaced picture stays
/// exactly where it was, so the picture is cut up the same way.
fn keep_markers(src: &Pixmap, out: &mut Pixmap) {
    if src.width() != out.width() || src.height() != out.height() {
        return;
    }
    let sp = src.pixels();
    let op = out.pixels_mut();
    for (o, s) in op.iter_mut().zip(sp.iter()) {
        if is_marker(s) {
            *o = *s;
        }
    }
}

/// The size of REAPER's scrollbar atlas.
const SCROLLBAR_SIZE: (u32, u32) = (204, 238);

/// The marker runs (x, y, w, h) of REAPER's scrollbar atlas: the fixed
/// ends of the horizontal parts on rows 35 and 89, the fixed ends and the
/// middle of the vertical parts in columns 52 and 168.
const SCROLLBAR_MARKS: &[(u32, u32, u32, u32)] = &[
    (0, 35, 25, 1),
    (180, 35, 24, 1),
    (0, 89, 13, 1),
    (83, 89, 2, 1),
    (153, 89, 14, 1),
    (52, 91, 1, 6),
    (52, 164, 1, 2),
    (52, 231, 1, 7),
    (168, 37, 1, 29),
    (168, 209, 1, 29),
];

/// The highest alpha in a part of a picture.
fn max_alpha(pm: &Pixmap, x0: u32, y0: u32, w: u32, h: u32) -> u8 {
    let mut a = 0;
    for y in y0..(y0 + h).min(pm.height()) {
        for x in x0..(x0 + w).min(pm.width()) {
            let i = (y * pm.width() + x) as usize;
            a = a.max(pm.pixels()[i].alpha());
        }
    }
    a
}

fn is_marker(c: &tiny_skia::PremultipliedColorU8) -> bool {
    let rgb = (c.red(), c.green(), c.blue());
    c.alpha() == 255 && (rgb == (255, 0, 255) || rgb == (255, 255, 0))
}

/// What goes on a button face.
#[derive(Clone, Debug)]
pub enum Glyph {
    Text(String),
    Icon(&'static [&'static str]),
    /// The record arm lamp: a filled or hollow circle.
    Arm,
    /// A single LED in the middle (FX bypass toggles).
    Led,
    None,
}

#[derive(Clone, Debug)]
pub struct Face {
    pub glyph: Glyph,
    pub lit: Lit,
    /// A lamp at the left when the button is wide enough.
    pub lamp: bool,
}

fn txt(s: &str, lit: Lit) -> Face {
    Face {
        glyph: Glyph::Text(s.into()),
        lit,
        lamp: false,
    }
}

fn ico(rows: &'static [&'static str], lit: Lit) -> Face {
    Face {
        glyph: Glyph::Icon(rows),
        lit,
        lamp: false,
    }
}

fn on_off(n: &str) -> Lit {
    if n.ends_with("_on") || n.contains("_on_") || n.ends_with("_sel") {
        Lit::On
    } else {
        Lit::Off
    }
}

/// The face of a button by its name.
pub fn face_of(name: &str, _p: &Pal) -> Face {
    let n = name.trim_end_matches("_ol");
    let lit = on_off(n);
    let has = |w: &str| n.contains(w);
    if has("recarm") || n.starts_with("envcp_arm") || n.starts_with("table_recarm") {
        let lit = if has("norec") {
            Lit::Warn
        } else if has("_on") {
            Lit::Rec
        } else if has("auto") {
            Lit::On
        } else {
            Lit::Off
        };
        return Face {
            glyph: Glyph::Arm,
            lit,
            lamp: false,
        };
    }
    if has("solodefeat") {
        return txt("S", Lit::Warn);
    }
    if has("mute") && !has("automute") {
        let lit = if lit == Lit::On { Lit::Mute } else { Lit::Off };
        if n.starts_with("item_") {
            return ico(icons::SPEAKER, lit);
        }
        return txt("M", lit);
    }
    if has("solo") {
        if n.starts_with("lane_solo_up") {
            return ico(icons::UP, Lit::Off);
        }
        if n.starts_with("lane_solo_down") {
            return ico(icons::DOWN, Lit::Off);
        }
        return txt("S", lit);
    }
    if has("monitor_fx") {
        let lit = if has("byp") {
            Lit::Warn
        } else if n.ends_with("_on") {
            Lit::On
        } else {
            Lit::Off
        };
        return txt("MON FX", lit);
    }
    if has("monitor") {
        return if has("_on") {
            ico(icons::SPEAKER, Lit::On)
        } else if has("auto") {
            ico(icons::SPEAKER_AUTO, Lit::On)
        } else {
            ico(icons::SPEAKER, Lit::Off)
        };
    }
    if has("phase") {
        return ico(icons::PHASE, if has("inv") { Lit::On } else { Lit::Off });
    }
    if has("recmode") {
        let t = if has("_in") {
            "IN"
        } else if has("_out") {
            "OUT"
        } else {
            "OFF"
        };
        // The usual mode stays quiet; only "off" stands out, dimmed.
        return txt(t, if t == "OFF" { Lit::Empty } else { Lit::Off });
    }
    if has("fcomp") {
        return if has("tiny") {
            ico(icons::MINUS, Lit::On)
        } else if has("small") {
            ico(icons::UP, Lit::On)
        } else {
            ico(icons::DOWN, Lit::Off)
        };
    }
    if has("folder") {
        return if has("last") {
            ico(icons::FOLDER, Lit::Empty)
        } else if has("_on") {
            ico(icons::FOLDER_OPEN, Lit::On)
        } else {
            ico(icons::FOLDER, Lit::Off)
        };
    }
    if has("_io") || n.starts_with("io") {
        let lit = if has("dis") {
            Lit::Warn
        } else if has("_r") || has("_s") {
            Lit::On
        } else {
            Lit::Off
        };
        return txt("IO", lit);
    }
    if has("fxon") || has("fxoff") || has("fxempty") {
        // The small FX on/off toggle next to the FX button.
        let lit = if has("fxon") {
            Lit::On
        } else if has("fxoff") {
            Lit::Warn
        } else {
            Lit::Empty
        };
        return Face {
            glyph: Glyph::Led,
            lit,
            lamp: false,
        };
    }
    if has("fx") {
        let lit = if has("dis") || has("byp") || has("fxoff") {
            Lit::Warn
        } else if has("empty") {
            Lit::Empty
        } else if has("norm") || has("fxon") || has("_on") {
            Lit::On
        } else {
            Lit::Off
        };
        if n.starts_with("item_") || has("fx_in") {
            return ico(icons::FX, lit);
        }
        return txt("FX", lit);
    }
    if has("env") && !has("envcp") || n.starts_with("envcp_learn") {
        if n.starts_with("envcp_learn") {
            return txt("LRN", lit);
        }
        for (w, l) in [
            ("read", "R"),
            ("write", "W"),
            ("touch", "T"),
            ("latch", "L"),
            ("preview", "P"),
        ] {
            if has(w) {
                return Face {
                    glyph: Glyph::Text(l.into()),
                    lit: Lit::On,
                    lamp: true,
                };
            }
        }
        return ico(icons::ENV, lit);
    }
    if n.starts_with("global_") {
        let w = n.trim_start_matches("global_");
        let label = match w {
            "bypass" => "BYPASS",
            "off" => "NONE",
            other => other,
        }
        .to_uppercase();
        let lit = match w {
            "off" => Lit::Off,
            "bypass" => Lit::Warn,
            _ => Lit::On,
        };
        return Face {
            glyph: Glyph::Text(label),
            lit,
            lamp: true,
        };
    }
    if n.starts_with("envcp_bypass") {
        return ico(icons::POWER, if has("_on") { Lit::Warn } else { Lit::On });
    }
    if n.starts_with("envcp_hide") {
        return ico(icons::CROSS, Lit::Off);
    }
    if n.starts_with("envcp_parammod") {
        return txt("MOD", lit);
    }
    if has("mono") {
        return txt("MONO", Lit::Off);
    }
    if has("stereo") {
        return txt("ST", Lit::Off);
    }
    if n.starts_with("item_") {
        let w = n.trim_start_matches("item_");
        return if w.starts_with("lock") {
            ico(
                if lit == Lit::On {
                    icons::LOCK
                } else {
                    icons::UNLOCK
                },
                lit,
            )
        } else if w.starts_with("note") {
            ico(icons::NOTE, lit)
        } else if w.starts_with("props") {
            ico(icons::GEAR, lit)
        } else if w.starts_with("group") {
            ico(icons::LINK, lit)
        } else if w.starts_with("vol") {
            ico(icons::DB, lit)
        } else if w.starts_with("pooled") {
            ico(icons::LINK, lit)
        } else {
            txt(&w.chars().take(2).collect::<String>().to_uppercase(), lit)
        };
    }
    if n.starts_with("table_") {
        let w = n.trim_start_matches("table_");
        return if w.starts_with("expand") || w.starts_with("sub_expand") {
            ico(
                if lit == Lit::On {
                    icons::DOWN
                } else {
                    icons::RIGHT
                },
                Lit::Off,
            )
        } else if w.starts_with("locked") {
            ico(icons::LOCK, if has("partial") { Lit::Empty } else { lit })
        } else if w.starts_with("remove") {
            ico(icons::CROSS, lit)
        } else if w.starts_with("target") {
            ico(icons::TARGET, if has("invalid") { Lit::Warn } else { lit })
        } else if w.starts_with("visible") {
            ico(icons::EYE, if has("partial") { Lit::Empty } else { lit })
        } else {
            txt(&w[..1].to_uppercase(), lit)
        };
    }
    if n.starts_with("midi_inline_") {
        let w = n.trim_start_matches("midi_inline_");
        return if w.starts_with("close") {
            ico(icons::CROSS, Lit::Off)
        } else if w.starts_with("noteview_diamond") {
            ico(icons::DIAMOND, Lit::Off)
        } else if w.starts_with("noteview_triangle") {
            ico(icons::TRIANGLE, Lit::Off)
        } else if w.starts_with("noteview_rect") {
            ico(icons::RECT, Lit::Off)
        } else if w.starts_with("ccwithitems") {
            txt("CC", lit)
        } else if w.starts_with("fold") {
            ico(icons::PIANO, if has("none") { Lit::Off } else { Lit::On })
        } else if w.starts_with("scroll") {
            ico(icons::UP, Lit::Off)
        } else {
            txt(&w.chars().take(2).collect::<String>().to_uppercase(), lit)
        };
    }
    if n == "mixer_menu" || n.ends_with("_menu") {
        return ico(icons::LIST, Lit::Off);
    }
    if n.starts_with("gen_") {
        let w = n.trim_start_matches("gen_");
        return match w {
            "home" => ico(icons::HOME, Lit::Off),
            "end" => ico(icons::END, Lit::Off),
            "play" => ico(icons::PLAY, Lit::Off),
            "play_on" => ico(icons::PLAY, Lit::On),
            "pause" => ico(icons::PAUSE, Lit::Off),
            "pause_on" => ico(icons::PAUSE, Lit::On),
            "stop" => ico(icons::STOP, Lit::Off),
            "repeat_off" => ico(icons::REPEAT, Lit::Off),
            "repeat_on" => ico(icons::REPEAT, Lit::On),
            _ if w.starts_with("midi") => txt("MIDI", lit),
            _ => txt(&w.chars().take(3).collect::<String>().to_uppercase(), lit),
        };
    }
    let short: String = n
        .rsplit('_')
        .find(|w| !matches!(*w, "on" | "off" | "norm" | "sel"))
        .unwrap_or(n)
        .chars()
        .take(3)
        .collect();
    txt(&short.to_uppercase(), lit)
}

/// A transport button face.
fn transport_face(n: &str) -> Option<Face> {
    let w = n.trim_start_matches("transport_");
    let lit = if w.ends_with("_on") {
        Lit::On
    } else {
        Lit::Off
    };
    let f = if w.starts_with("play") {
        let mut f = ico(icons::PLAY, lit);
        if w.contains("sync") {
            f.lamp = true;
        }
        f
    } else if w.starts_with("pause") {
        ico(icons::PAUSE, lit)
    } else if w.starts_with("stop") {
        ico(icons::STOP, Lit::Off)
    } else if w.starts_with("record") {
        let mut f = ico(
            icons::REC,
            if lit == Lit::On { Lit::Rec } else { Lit::Warn },
        );
        if w.contains("item") || w.contains("loop") {
            f.lamp = true;
        }
        f
    } else if w.starts_with("repeat") {
        ico(icons::REPEAT, lit)
    } else if w.starts_with("home") {
        ico(icons::HOME, Lit::Off)
    } else if w.starts_with("end") {
        ico(icons::END, Lit::Off)
    } else if w.starts_with("previous") || w.starts_with("prev") || w.starts_with("rew") {
        ico(icons::PREV, Lit::Off)
    } else if w.starts_with("next") || w.starts_with("fwd") {
        ico(icons::NEXT, Lit::Off)
    } else {
        return None;
    };
    Some(f)
}

struct Draw<'a> {
    t: &'a Template,
    p: &'a Pal,
    s: f32,
    name: &'a str,
}

fn rf(x: u32, y: u32, w: u32, h: u32) -> R {
    R::new(x as f32, y as f32, w as f32, h as f32)
}

impl Draw<'_> {
    /// The drawable area minus the parts outside the element.
    fn element(&self) -> R {
        let (x, y, w, h) = self.t.content();
        let o = self.t.outer();
        rf(
            x + o.l,
            y + o.t,
            w.saturating_sub(o.l + o.r),
            h.saturating_sub(o.t + o.b),
        )
    }

    fn content(&self) -> R {
        let (x, y, w, h) = self.t.content();
        rf(x, y, w, h)
    }

    fn draw(
        &self,
        c: &mut Canvas,
        kind: Kind,
        src: Option<&Pixmap>,
        sibling: &dyn Fn(&str) -> Option<(u32, u32)>,
    ) -> bool {
        let p = self.p;
        if p.studio {
            if let Some(done) = self.studio(c, kind, src, sibling) {
                return done;
            }
        }
        match kind {
            Kind::Overlay => {
                let base = self.name.trim_end_matches("_ol");
                let tiny = sibling(base).map(|(w, h)| w.max(h) <= 8).unwrap_or(true);
                if tiny {
                    self.overlay(c, &face_of(base, p));
                }
                true
            }
            Kind::Button => {
                let (w, h) = (self.t.w, self.t.h);
                if w.max(h) <= 8 {
                    // The look is in the overlay image.
                    let overlay = sibling(&format!("{}_ol", self.name)).is_some();
                    return overlay;
                }
                if src.is_some() && !self.three_states() {
                    return false;
                }
                self.button_strip(c, &face_of(self.name, p));
                true
            }
            Kind::Transport => {
                if let Some(f) = transport_face(self.name) {
                    if !self.three_states() && src.is_some() {
                        return false;
                    }
                    self.button_strip(c, &f);
                    true
                } else {
                    if p.studio {
                        self.studio_background(c);
                    } else {
                        self.background(c);
                    }
                    true
                }
            }
            Kind::Toolbar => {
                if src.is_some() {
                    return false;
                }
                self.toolbar(c);
                true
            }
            Kind::KnobStack => {
                self.knob_stack(c, src);
                true
            }
            Kind::KnobBody => {
                let e = self.element();
                let size = e.w.min(e.h);
                parts::knob_body(c, e.cx(), e.cy(), size, p, self.s);
                true
            }
            Kind::ItemVolKnob => {
                let (x, y, w, h) = self.t.content();
                let sw = w / 3;
                for (i, st) in State::ALL.iter().enumerate() {
                    let r = rf(x + sw * i as u32, y, sw, h);
                    let size = r.w.min(r.h) - 1.0;
                    let v = 0.72;
                    parts::knob(c, r.cx(), r.cy(), size, v, false, p, self.s);
                    if *st == State::Hover {
                        c.ring(r.cx(), r.cy(), size * 0.5, p.k.accent, 0.3, 1.0);
                    }
                }
                true
            }
            Kind::Thumb => {
                let e = self.content();
                let vertical = e.h > e.w * 1.15 || self.name.contains("vert");
                let vertical = if self.name.contains("horz") {
                    false
                } else {
                    vertical
                };
                // The thumb of a horizontal slider is a tall cap (its long
                // side across the travel).
                let cap = if self.name.contains("scrollthumb") {
                    let r = e.shrink(1.0);
                    c.rrect(r, r.h.min(r.w) * 0.4, p.k.label, 0.55);
                    return true;
                } else {
                    e.shrink(self.s.max(1.0))
                };
                parts::fader_cap(c, cap, p, !vertical, self.s);
                true
            }
            Kind::MeterStrip => {
                self.meter_strip(c);
                true
            }
            Kind::MeterClip => {
                self.meter_clip(c);
                true
            }
            Kind::MeterBg => {
                let e = self.element();
                // The vintage meters sit in a black bezel.
                let bg = if p.vintage {
                    Rgb(20, 20, 22)
                } else {
                    p.k.lcd_bg
                };
                c.rect(e, bg, 1.0);
                if e.w > 6.0 && e.h > 6.0 {
                    c.rrect_stroke(e, 1.0, Rgb::BLACK, 0.5, 1.0);
                }
                true
            }
            Kind::MeterOverlay => {
                if let Some(src) = src {
                    let _ = src;
                    return false;
                }
                true
            }
            Kind::MeterIcon => {
                let e = self.content();
                let (rows, col) = if self.name.contains("mute") {
                    (icons::CROSS, p.mute)
                } else if self.name.contains("solodim") {
                    (icons::MINUS, p.k.label)
                } else {
                    (icons::DIAMOND, p.solo)
                };
                c.rrect(e.shrink(0.5), 2.0, p.k.lcd_bg, 0.9);
                let px = parts::bitmap_px(6, e.w.min(e.h) - 2.0);
                parts::bitmap(c, e, px, col, 1.0, rows);
                true
            }
            Kind::Vu => src.is_none(),
            Kind::Piano => {
                self.piano(c);
                true
            }
            Kind::Colormap => {
                self.colormap(c);
                true
            }
            Kind::Scrollbar => self.scrollbar(c, src),
            Kind::ListRow => {
                self.list_rows(c);
                true
            }
            Kind::Arrows => {
                if src.is_some() {
                    return false;
                }
                self.arrows(c);
                true
            }
            Kind::Background => {
                if self.name.starts_with("item_bg") && src.is_some() {
                    return false;
                }
                self.background(c);
                true
            }
            Kind::Unknown => false,
        }
    }

    fn three_states(&self) -> bool {
        let (_, _, w, h) = self.t.content();
        if self.p.studio {
            // REAPER cuts every button picture into three states side by
            // side (a third of the width each, rounded down), whatever
            // the width.
            return w >= 3 && w as f32 >= 1.5 * h as f32;
        }
        (w % 3 == 0 && w / 3 >= h / 3) || (self.dropdown() && w >= 3 * h)
    }

    /// A record mode selector: three states side by side (with a pixel
    /// or two left over), "IN" and a small arrow like a drop-down.
    fn dropdown(&self) -> bool {
        self.name.contains("recmode")
    }

    /// Three button states side by side, filling the content.
    fn button_strip(&self, c: &mut Canvas, f: &Face) {
        let (x, y, w, h) = self.t.content();
        if !self.three_states() {
            let r = rf(x, y, w, h);
            self.button(c, r.shrink(0.0), State::Normal, f);
            return;
        }
        let sw = w / 3;
        for (i, st) in State::ALL.iter().enumerate() {
            let r = rf(x + sw * i as u32, y, sw, h);
            self.button(c, r, *st, f);
        }
    }

    /// An overlay: the states side by side, each with the outside margins.
    fn overlay(&self, c: &mut Canvas, f: &Face) {
        let (x, y, w, h) = self.t.content();
        let m = self.t.fixed();
        let o = self.t.outer();
        let (ml, mt, mr, mb) = (m.l + o.l, m.t + o.t, m.r + o.r, m.b + o.b);
        let sw = w / 3;
        if sw == 0 {
            return;
        }
        for (i, st) in State::ALL.iter().enumerate() {
            let sx = x + sw * i as u32;
            let r = rf(
                sx + ml.min(sw / 3),
                y + mt.min(h / 3),
                sw.saturating_sub(ml + mr).max(sw / 2),
                h.saturating_sub(mt + mb).max(h / 2),
            );
            self.button(c, r, *st, f);
        }
    }

    fn button(&self, c: &mut Canvas, r: R, st: State, f: &Face) {
        if self.p.studio {
            self.studio_button(c, r, st, f);
            return;
        }
        let p = self.p;
        let s = self.s;
        let round = self.name.starts_with("transport_");
        if matches!(f.glyph, Glyph::Arm) {
            // A record arm button is a round lamp in a dark socket.
            let size = r.w.min(r.h);
            let (cx, cy) = (r.cx(), r.cy());
            let rad = size * 0.5 - 1.0;
            c.circle(
                cx,
                cy + 0.5,
                rad,
                Rgb::BLACK,
                if p.light { 0.25 } else { 0.55 },
            );
            c.disc(cx, cy, rad - 0.8, p.k.chassis_hi, p.k.chassis_lo);
            let hover = st == State::Hover;
            let inner = rad * 0.52;
            match f.lit {
                Lit::Rec => {
                    c.circle(cx, cy, inner * 1.9, p.rec, 0.2);
                    c.circle(
                        cx,
                        cy,
                        inner,
                        p.rec.mix(Rgb::WHITE, if hover { 0.2 } else { 0.05 }),
                        1.0,
                    );
                    c.circle(
                        cx - inner * 0.3,
                        cy - inner * 0.3,
                        inner * 0.35,
                        Rgb::WHITE,
                        0.5,
                    );
                }
                Lit::On => {
                    c.ring(cx, cy, inner, p.rec, 0.9, (1.2 * s).max(1.0));
                    c.circle(cx, cy, inner * 0.4, p.k.accent, 1.0);
                }
                Lit::Warn => {
                    c.ring(cx, cy, inner, p.rec, 0.45, (1.2 * s).max(1.0));
                }
                _ => {
                    c.circle(cx, cy, inner, p.k.led_off, 1.0);
                    c.ring(
                        cx,
                        cy,
                        inner,
                        if hover { p.rec } else { p.k.label },
                        if hover { 0.8 } else { 0.5 },
                        (1.0 * s).max(1.0),
                    );
                }
            }
            if st == State::Pressed {
                c.circle(cx, cy, rad - 0.8, Rgb::BLACK, 0.15);
            }
            return;
        }
        let body = if round {
            r.shrink((1.0 * s).round())
        } else {
            r
        };
        parts::button(c, body, p, st, f.lit, s);
        let lit_col = f.lit.color(p);
        let col = match f.lit {
            Lit::Off => {
                if st == State::Hover {
                    p.k.text
                } else {
                    p.k.label.mix(p.k.text, 0.35)
                }
            }
            Lit::Empty => p.k.label.mix(p.k.chassis, 0.45),
            _ => lit_col,
        };
        let shadow = Some(if p.light {
            Rgb::WHITE.mix(p.k.chassis_hi, 0.3)
        } else {
            Rgb::BLACK
        });
        let mut area = body.shrink(1.0);
        if f.lamp && area.w > area.h * 1.6 {
            let lr = (area.h * 0.16).clamp(1.5, 3.0 * s);
            let lx = area.x + lr * 2.2 + 1.0;
            parts::lamp(
                c,
                lx,
                area.cy(),
                lr,
                p,
                if f.lit.is_on() { Some(lit_col) } else { None },
            );
            area = R::new(lx + lr * 1.6, area.y, area.right() - lx - lr * 1.6, area.h);
        }
        // Wide stretched buttons keep their label in the fixed left part.
        let fx = self.t.fixed();
        if fx.l as f32 > area.h && (fx.l as f32) < area.w * 0.8 {
            area = R::new(area.x, area.y, fx.l as f32 - 1.0, area.h);
        }
        match &f.glyph {
            Glyph::Led => {
                let r = (area.w.min(area.h) * 0.2).clamp(1.5, 3.5 * s);
                let col = match f.lit {
                    Lit::On => Some(lit_col),
                    Lit::Warn => Some(p.rec.mix(p.k.led_off, 0.35)),
                    _ => None,
                };
                parts::lamp(c, area.cx(), area.cy(), r, p, col);
            }
            Glyph::Text(t) if !t.is_empty() => {
                let px =
                    parts::retro_fit(t, area, (s * 1.0).max(1.0) * if round { 2.0 } else { 1.0 });
                // Text that does not fit at one dot per pixel loses letters.
                let mut t = t.clone();
                let px = if px >= 1.0 {
                    px
                } else {
                    let fit = (((area.w - 1.0) / 8.0).floor() as usize).max(1);
                    t = t.chars().filter(|c| *c != ' ').take(fit).collect();
                    1.0
                };
                let t = &t;
                parts::retro_center(c, area, px, col, shadow, t);
                if f.lit.is_on() && !p.light {
                    // A faint glow around lit letters.
                    c.rrect(area.shrink(area.h * 0.2), 2.0, lit_col, 0.06);
                }
            }
            Glyph::Icon(rows) => {
                let cells = rows
                    .len()
                    .max(rows.iter().map(|l| l.len()).max().unwrap_or(1));
                let max = (area.w.min(area.h) * if round { 0.55 } else { 0.72 }).max(4.0);
                let px = parts::bitmap_px(cells, max);
                let px = px.min(s.max(1.0) * if round { 2.0 } else { 1.0 }).max(1.0);
                if let Some(sh) = shadow {
                    let sr = R::new(area.x + px.min(1.5), area.y + px.min(1.5), area.w, area.h);
                    parts::bitmap(c, sr, px, sh, 0.6, rows);
                }
                parts::bitmap(c, area, px, col, 1.0, rows);
            }
            _ => {}
        }
        if self.dropdown() && body.w > body.h * 1.8 {
            let a = R::new(body.right() - body.h, body.y, body.h * 0.8, body.h);
            parts::bitmap(
                c,
                a,
                1.0 * s.max(1.0).floor(),
                col.mix(p.k.label, 0.5),
                1.0,
                icons::DROP,
            );
        }
    }

    fn toolbar(&self, c: &mut Canvas) {
        if self.p.studio {
            self.studio_toolbar(c);
            return;
        }
        let p = self.p;
        let (x, y, w, h) = self.t.content();
        let lit = if self.name.ends_with("_on") {
            Lit::On
        } else {
            Lit::Off
        };
        let icon = icons::toolbar(self.name);
        let label = icons::toolbar_label(self.name);
        let states = if w % 3 == 0 { 3 } else { 1 };
        let sw = w / states;
        for i in 0..states {
            let st = State::ALL[i as usize];
            let r = rf(x + sw * i, y, sw, h);
            // Toolbar buttons are flat until the mouse is on them.
            if st != State::Normal || lit == Lit::On {
                parts::button(c, r.shrink(1.0), p, st, lit, self.s);
            }
            let col = if lit == Lit::On {
                p.solo
            } else if st == State::Hover {
                p.k.text
            } else {
                p.k.label.mix(p.k.text, 0.45)
            };
            let area = r.shrink(3.0 * self.s);
            if let Some(rows) = icon {
                let cells = rows
                    .len()
                    .max(rows.iter().map(|l| l.len()).max().unwrap_or(1));
                let px = parts::bitmap_px(cells, area.w.min(area.h) * 0.8).min(2.0 * self.s);
                parts::bitmap(c, area, px.max(1.0), col, 1.0, rows);
            } else if !label.is_empty() {
                let px = parts::retro_fit(&label, area, 1.0 * self.s);
                parts::retro_center(c, area, px.max(1.0), col, None, &label);
            }
        }
    }

    fn knob_stack(&self, c: &mut Canvas, src: Option<&Pixmap>) {
        let p = self.p;
        let (w, h) = (self.t.w, self.t.h);
        let vertical = h >= w;
        let size = w.min(h);
        let n = (w.max(h)).div_ceil(size).max(2);
        let bipolar = self.name.contains("pan") || self.name.contains("wid");
        for i in 0..n {
            // A frame the layout leaves (nearly) empty stays empty: REAPER
            // shows the first frame of a send knob on every empty slot.
            if i == 0 && self.name.contains("send_knob") {
                continue;
            }
            if let Some(src) = src {
                let (x0, y0) = if vertical {
                    (0, i * size)
                } else {
                    (i * size, 0)
                };
                if max_alpha(src, x0, y0, size, size) < 48 {
                    continue;
                }
            }
            let v = i as f32 / (n - 1) as f32;
            let (cx, cy) = if vertical {
                (w as f32 * 0.5, (i * size) as f32 + size as f32 * 0.5)
            } else {
                ((i * size) as f32 + size as f32 * 0.5, h as f32 * 0.5)
            };
            parts::knob(c, cx, cy, size as f32 - 1.0, v, bipolar, p, self.s);
        }
    }

    /// The colour of a meter strip in level zone `z` (0 low, 1 middle,
    /// 2 high, 3 over), lit or not, at `t` along the meter (0 quiet end).
    fn meter_color(&self, z: usize, lit: bool, t: f32) -> Rgb {
        let p = self.p;
        let k = &p.k;
        let rms = self.name.contains("rms");
        if p.vintage {
            // A backlit VU face: amber at the quiet end, cream towards the
            // top, ink for the level and a red band over 0.
            let ink = if rms { k.ink.mix(p.cool, 0.35) } else { k.ink };
            let _ = t;
            let face = k.vu_top.mix(k.vu_bottom, 0.3);
            return match (z, lit) {
                (3, false) => Rgb(238, 180, 156),
                (3, true) => k.needle_red,
                (2, true) => Rgb(112, 58, 30),
                (_, true) => ink,
                (_, false) => face,
            };
        }
        let zones = [
            (k.accent.mix(Rgb::BLACK, 0.15), k.accent),
            (
                k.accent.mix(Rgb::BLACK, 0.05),
                k.accent.mix(Rgb::WHITE, 0.2),
            ),
            (Rgb(230, 130, 50), Rgb(245, 150, 60)),
            (p.rec, p.rec.mix(Rgb::WHITE, 0.1)),
        ];
        let (lo, hi) = zones[z.min(3)];
        let (lo, hi) = if rms {
            (lo.mix(p.cool, 0.6), hi.mix(p.cool, 0.6))
        } else {
            (lo, hi)
        };
        let base = lo.mix(hi, t);
        if lit {
            base
        } else {
            k.lcd_bg.mix(base, 0.16)
        }
    }

    fn meter_strip(&self, c: &mut Canvas) {
        let (w, h) = (self.t.w, self.t.h);
        // Slices of (unlit, lit) pairs across the short side, one pair for
        // each level zone, the level along the long side (top is loud for
        // a vertical meter).
        let vertical = self.name.contains("_v");
        let (across, along) = if vertical { (w, h) } else { (h, w) };
        let slice = (across / 8).max(1);
        for z in 0..4usize {
            for lit in [false, true] {
                let a0 = (z as u32 * 2 + lit as u32) * slice;
                for j in 0..along {
                    let t = if vertical {
                        1.0 - j as f32 / along.max(1) as f32
                    } else {
                        j as f32 / along.max(1) as f32
                    };
                    let r = if vertical {
                        rf(a0, j, slice, 1)
                    } else {
                        rf(j, a0, 1, slice)
                    };
                    c.rect(r, self.meter_color(z, lit, t), 1.0);
                }
            }
        }
    }

    fn meter_clip(&self, c: &mut Canvas) {
        let p = self.p;
        let (w, h) = (self.t.w, self.t.h);
        let (off, on) = if p.vintage {
            (Rgb(240, 186, 160), p.k.needle_red)
        } else {
            (p.k.lcd_bg.mix(p.rec, 0.15), p.rec)
        };
        if self.name.contains("rms") {
            // Top half unlit, bottom half lit.
            let lit = if p.vintage {
                p.k.ink.mix(p.cool, 0.35)
            } else {
                p.cool
            };
            let unlit = if p.vintage { p.k.vu_top } else { p.k.lcd_bg };
            c.rect(rf(0, 0, w, h / 2), unlit, 1.0);
            c.rect(rf(0, h / 2, w, h - h / 2), lit, 1.0);
            return;
        }
        // Unlit then lit, along the long side.
        if w >= h {
            c.rect(rf(0, 0, w / 2, h), off, 1.0);
            c.rect(rf(w / 2, 0, w - w / 2, h), on, 1.0);
        } else {
            c.rect(rf(0, 0, w, h / 2), off, 1.0);
            c.rect(rf(0, h / 2, w, h - h / 2), on, 1.0);
        }
    }

    fn piano(&self, c: &mut Canvas) {
        let p = self.p;
        let e = self.element();
        let sel = self.name.ends_with("_sel");
        if self.name.contains("black") {
            let col = if sel {
                p.k.accent.mix(Rgb::BLACK, 0.45)
            } else {
                Rgb(26, 26, 28)
            };
            c.rect(e, col, 1.0);
            c.rect(R::new(e.x, e.y, 1.0, e.h), Rgb::WHITE, 0.12);
        } else {
            let base = Rgb(226, 222, 212).mix(p.k.vu_top, 0.3);
            let col = if sel { base.mix(p.k.accent, 0.5) } else { base };
            c.rect(e, col, 1.0);
            c.rect(R::new(e.x, e.bottom() - 1.0, e.w, 1.0), Rgb::BLACK, 0.35);
        }
    }

    /// MIDI note colours: velocity across the width. Rows: normal, a dark
    /// edge row, selected, and a light row.
    fn colormap(&self, c: &mut Canvas) {
        let p = self.p;
        let (w, h) = (self.t.w, self.t.h);
        for x in 0..w as usize {
            // Velocity (or whatever REAPER reads across): dim steel,
            // through the accent, to a hot red.
            let t = x as f32 / (w as f32 - 1.0).max(1.0);
            let lo = p.cool.mix(p.k.label, 0.4).mix(Rgb::BLACK, 0.25);
            let col = if t < 0.6 {
                lo.mix(p.k.accent, t / 0.6)
            } else {
                p.k.accent.mix(Rgb(236, 88, 56), (t - 0.6) / 0.4)
            };
            for y in 0..h as usize {
                let v = if y < 64 {
                    col
                } else if y == 64 {
                    col.mix(Rgb::BLACK, 0.55)
                } else if y <= 128 {
                    col.mix(Rgb::WHITE, 0.55)
                } else {
                    col.mix(Rgb::WHITE, 0.85)
                };
                c.rect(rf(x as u32, y as u32, 1, 1), v, 1.0);
            }
        }
    }

    fn list_rows(&self, c: &mut Canvas) {
        let p = self.p;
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
        for (i, r) in states.iter().enumerate() {
            let st = State::ALL[i.min(2)];
            let fill = match lit {
                Lit::Warn => p.k.inset.mix(p.k.warn, 0.18),
                Lit::Empty => p.k.inset.mix(p.tcp, 0.4),
                _ => p.k.inset,
            };
            let fill = match st {
                State::Hover => fill.mix(Rgb::WHITE, 0.06),
                State::Pressed => fill.mix(p.k.accent, 0.15),
                State::Normal => fill,
            };
            let rr = r.shrink(0.5);
            c.rrect(rr, 2.0 * self.s, fill, 1.0);
            c.rrect_stroke(rr, 2.0 * self.s, Rgb::BLACK, 0.4, 1.0);
            if lit == Lit::Off && !n.contains("empty") && rr.h >= 8.0 {
                // A lit edge: the plugin is on.
                c.rect(
                    R::new(rr.x + 1.0, rr.y + 2.0, (1.5 * self.s).max(1.0), rr.h - 4.0),
                    p.k.accent,
                    0.8,
                );
            }
        }
    }

    /// REAPER's scrollbar atlas (204 x 238): the horizontal track on top,
    /// three horizontal thumbs (normal, hover, pressed), three vertical
    /// thumbs, the vertical track at the right and the arrow buttons. The
    /// parts are drawn like the plugins' sliders: a dark inset track and a
    /// raised thumb with a grip notch that lights in the accent. Another
    /// shape of the atlas is repainted instead.
    fn scrollbar(&self, c: &mut Canvas, src: Option<&Pixmap>) -> bool {
        let p = self.p;
        let k = &p.k;
        if (self.t.w, self.t.h) != SCROLLBAR_SIZE {
            return false;
        }
        if let Some(src) = src {
            // The layout must have REAPER's markers where REAPER puts them.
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
        let light = p.light;
        let track = if light {
            k.chassis_lo.mix(Rgb::BLACK, 0.08)
        } else {
            p.arrange.mix(Rgb::BLACK, 0.35)
        };
        let shade = if light { 0.10 } else { 0.35 };
        // Horizontal track: dark inset with a shadow on top.
        c.rect(rf(0, 0, 204, 35), track, 1.0);
        c.gradient(rf(0, 0, 204, 12), 0.0, Rgb::BLACK.mix(track, 0.5), track);
        c.rect(rf(0, 0, 204, 2), Rgb::BLACK, shade);
        c.rect(
            rf(0, 33, 204, 2),
            Rgb::WHITE,
            if light { 0.3 } else { 0.03 },
        );
        // Corner and vertical track.
        c.rect(rf(168, 36, 36, 53), track, 1.0);
        c.rect(rf(168, 90, 36, 148), track, 1.0);
        c.rect(rf(168, 90, 3, 148), Rgb::BLACK, shade);
        c.rect(
            rf(201, 90, 3, 148),
            Rgb::WHITE,
            if light { 0.3 } else { 0.03 },
        );
        // Thumbs: normal, hover, pressed.
        for (i, st) in State::ALL.iter().enumerate() {
            let i = i as u32;
            self.scroll_thumb(c, rf(3, 40 + 17 * i, 163, 11), *st, false);
            self.scroll_thumb(c, rf(3 + 17 * i, 94, 11, 141), *st, true);
        }
        // Arrow buttons: up, left, right, down, plus, minus in three states.
        c.rect(rf(111, 100, 57, 138), track, 1.0);
        let glyphs = [
            icons::UP,
            icons::LEFT,
            icons::RIGHT,
            icons::DOWN,
            icons::PLUS,
            icons::MINUS,
        ];
        for (j, rows) in glyphs.iter().enumerate() {
            for (i, st) in State::ALL.iter().enumerate() {
                let cx = 121 + 17 * i as u32;
                let cy = 129 + 20 * j as u32;
                let r = rf(cx - 7, cy - 7, 15, 15);
                let col = match st {
                    State::Normal => k.label,
                    State::Hover => k.text,
                    State::Pressed => k.accent,
                };
                if *st != State::Normal {
                    c.rrect(r, 3.0, if light { Rgb::WHITE } else { k.chassis_hi }, 0.25);
                }
                parts::bitmap(c, r, 1.0, col, 1.0, rows);
            }
        }
        // Two small dividers REAPER cuts from the top of this part.
        c.rect(rf(161, 105, 2, 9), k.label, 0.8);
        c.rect(rf(144, 115, 9, 2), k.label, 0.8);
        // REAPER's markers.
        for &(x, y, w, h) in SCROLLBAR_MARKS {
            c.rect(rf(x, y, w, h), Rgb(255, 0, 255), 1.0);
        }
        true
    }

    /// A scrollbar thumb: a raised pill with a grip notch in the middle
    /// (the part REAPER does not stretch).
    fn scroll_thumb(&self, c: &mut Canvas, r: R, st: State, vertical: bool) {
        let p = self.p;
        let k = &p.k;
        let rad = r.w.min(r.h) * 0.5;
        let (mut top, mut bottom) = if p.light {
            (
                k.chassis_hi.mix(Rgb::WHITE, 0.3),
                k.chassis.mix(Rgb::BLACK, 0.06),
            )
        } else {
            (
                k.chassis_hi.mix(Rgb::WHITE, 0.10),
                k.chassis.mix(Rgb::WHITE, 0.02),
            )
        };
        match st {
            State::Hover => {
                top = top.mix(Rgb::WHITE, 0.10);
                bottom = bottom.mix(k.accent, 0.12);
            }
            State::Pressed => {
                top = top.mix(k.accent, 0.45);
                bottom = bottom.mix(k.accent, 0.35);
            }
            State::Normal => {}
        }
        c.rrect(
            r.grow(0.5),
            rad + 0.5,
            Rgb::BLACK,
            if p.light { 0.35 } else { 0.7 },
        );
        if vertical {
            // Lit from the left: a flat body with a light and a dark edge.
            c.rrect(r, rad, top.mix(bottom, 0.5), 1.0);
            c.rect(
                R::new(r.right() - 2.0, r.y + rad, 1.0, r.h - 2.0 * rad),
                Rgb::BLACK,
                0.25,
            );
        } else {
            c.gradient(r, rad, top, bottom);
        }
        // Highlight edge.
        if vertical {
            c.rect(
                R::new(r.x + 1.0, r.y + rad, 1.0, r.h - 2.0 * rad),
                Rgb::WHITE,
                if p.light { 0.5 } else { 0.10 },
            );
        } else {
            c.rect(
                R::new(r.x + rad, r.y + 1.0, r.w - 2.0 * rad, 1.0),
                Rgb::WHITE,
                if p.light { 0.5 } else { 0.12 },
            );
        }
        if st == State::Hover {
            c.rrect_stroke(r, rad, k.accent, 0.55, 1.0);
        }
        // The grip notch, in the two pixels REAPER keeps unstretched.
        let notch = if st == State::Pressed {
            k.accent.mix(Rgb::WHITE, 0.3)
        } else {
            Rgb::BLACK
        };
        let na = if st == State::Pressed {
            1.0
        } else if p.light {
            0.35
        } else {
            0.6
        };
        if vertical {
            c.rect(R::new(r.x + 2.0, 164.0, r.w - 4.0, 1.0), notch, na);
            c.rect(
                R::new(r.x + 2.0, 165.0, r.w - 4.0, 1.0),
                Rgb::WHITE,
                if p.light { 0.6 } else { 0.12 },
            );
        } else {
            c.rect(R::new(83.0, r.y + 2.0, 1.0, r.h - 4.0), notch, na);
            c.rect(
                R::new(84.0, r.y + 2.0, 1.0, r.h - 4.0),
                Rgb::WHITE,
                if p.light { 0.6 } else { 0.12 },
            );
        }
    }

    fn arrows(&self, c: &mut Canvas) {
        let p = self.p;
        let (w, h) = (self.t.w, self.t.h);
        let e = rf(0, 0, w, h);
        let horiz = self.name.contains("lr");
        // Two arrows, each over half of the picture, all states alike.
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
        let (ra, rb) = if horiz {
            (icons::LEFT, icons::RIGHT)
        } else {
            (icons::UP, icons::DOWN)
        };
        for (r, rows) in [(a, ra), (b, rb)] {
            let px = parts::bitmap_px(8, r.w.min(r.h) * 0.6).min(self.s.max(1.0));
            parts::bitmap(c, r, px, p.k.label, 1.0, rows);
        }
    }

    fn background(&self, c: &mut Canvas) {
        let p = self.p;
        let k = &p.k;
        let n = self.name;
        let e = self.element();
        let fx = self.t.fixed();
        let sel = n.contains("sel");
        let s = self.s;
        let line = (1.0f32).max(s.floor());
        // Edge lines only where the edge is not stretched.
        let edges = |c: &mut Canvas, top: Rgb, ta: f32, bottom: Rgb, ba: f32| {
            if fx.t >= 1 {
                c.rect(R::new(e.x, e.y, e.w, line), top, ta);
            }
            if fx.b >= 1 {
                c.rect(R::new(e.x, e.bottom() - line, e.w, line), bottom, ba);
            }
        };
        if n.starts_with("folder_") || n.starts_with("item_seldot") {
            if n.starts_with("item_seldot") {
                c.circle(e.cx(), e.cy(), e.w.min(e.h) * 0.35, k.accent, 1.0);
            }
            return;
        }
        if n.starts_with("toosmall") {
            let rows = if n.ends_with("_b") {
                icons::DOWN
            } else {
                icons::RIGHT
            };
            parts::bitmap(c, e, 1.0, k.label, 0.8, rows);
            return;
        }
        if n.starts_with("transport_status") {
            parts::lcd(c, e, p, s, 4.0 * s);
            if n.ends_with("err") {
                c.rrect(e.shrink(2.0), 3.0 * s, p.rec, 0.18);
            }
            return;
        }
        if n.starts_with("transport_bpm")
            || n.contains("playspeedbg")
            || n.starts_with("transport_edit")
        {
            if p.light {
                c.rrect(e, 3.0 * s, k.chassis_hi, 1.0);
                c.rrect_stroke(e, 3.0 * s, Rgb::BLACK, 0.15, 1.0);
            } else {
                parts::lcd(c, e, p, s, 3.0 * s);
            }
            return;
        }
        if n.starts_with("transport_bg") || n == "transport_bg" {
            c.gradient(e, 0.0, k.chassis_hi.mix(k.chassis, 0.4), k.chassis_lo);
            return;
        }
        if n.contains("namebg")
            || n.contains("_label")
            || n == "mcp_recinput"
            || n == "tcp_recinput"
        {
            // Name and value fields are small LCD windows in a dark theme
            // and light paper fields in a light one (the text follows).
            let base = if p.light { k.chassis_hi } else { k.lcd_bg };
            let fill = if sel { base.mix(k.accent, 0.10) } else { base };
            let rad = (2.0 * s).min(e.h * 0.3);
            c.rrect(e, rad, fill, if p.light { 0.9 } else { 0.85 });
            if p.light {
                c.rrect_stroke(e, rad, Rgb::BLACK, 0.12, 1.0);
            }
            return;
        }
        if n.contains("idxbg") {
            let fill = if sel {
                k.accent.mix(p.tcp, 0.25)
            } else {
                p.tcp.mix(Rgb::BLACK, if p.light { 0.06 } else { 0.18 })
            };
            c.rect(e, fill, 1.0);
            return;
        }
        if n.contains("iconbg") {
            c.rect(e, if sel { p.tcp_sel } else { p.tcp }, 1.0);
            return;
        }
        if n.starts_with("meter_bg")
            || n.contains("fxlist_bg")
            || n.contains("sendlist_bg")
            || n.contains("fxparm_bg")
            || n == "mcp_sendlist_meter"
        {
            c.rect(e, k.inset, 1.0);
            return;
        }
        if n.contains("volbg") || n.contains("panbg") || n.contains("widthbg") {
            self.slider_track(c, e);
            return;
        }
        if n.starts_with("envcp_bg") {
            let fill = if sel {
                p.tcp_sel
            } else {
                p.tcp.mix(Rgb::BLACK, if p.light { 0.04 } else { 0.12 })
            };
            c.rect(e, fill, 1.0);
            edges(
                c,
                Rgb::WHITE,
                if p.light { 0.4 } else { 0.05 },
                Rgb::BLACK,
                0.5,
            );
            return;
        }
        if n.starts_with("item_bg") {
            let fill = if sel { p.item_sel } else { p.item };
            c.rect(e, fill, 1.0);
            return;
        }
        // Track and mixer panels.
        let mcp = n.starts_with("mcp") || n.contains("mixer");
        let base = if mcp { p.mcp } else { p.tcp };
        let base = if n.contains("main") {
            base.mix(Rgb::BLACK, if p.light { 0.03 } else { 0.08 })
        } else {
            base
        };
        let fill = if sel {
            base.mix(k.accent, if p.light { 0.16 } else { 0.10 })
        } else {
            base
        };
        // Track and mixer panels are half transparent: REAPER paints the
        // track colour (or the window colour) under them, so coloured
        // tracks show a muted tint of their colour.
        let tinted = !n.contains("main")
            && (n.starts_with("tcp_bg")
                || n.starts_with("mcp_bg")
                || n.contains("folderbg")
                || n.contains("extmixbg"));
        if tinted {
            let a = if sel { 0.42 } else { 0.55 };
            c.rect(e, fill, a);
            c.rect(
                R::new(e.x, e.y, e.w, (e.h * 0.5).max(1.0)),
                Rgb::WHITE,
                if p.light { 0.05 } else { 0.012 },
            );
        } else {
            let lightish = fill.mix(Rgb::WHITE, if p.light { 0.25 } else { 0.035 });
            c.gradient(e, 0.0, lightish, fill);
        }
        edges(
            c,
            Rgb::WHITE,
            if p.light { 0.5 } else { 0.06 },
            Rgb::BLACK,
            if p.light { 0.25 } else { 0.6 },
        );
        if mcp {
            if fx.l >= 1 {
                c.rect(
                    R::new(e.x, e.y, line, e.h),
                    Rgb::WHITE,
                    if p.light { 0.4 } else { 0.05 },
                );
            }
            if fx.r >= 1 {
                c.rect(R::new(e.right() - line, e.y, line, e.h), Rgb::BLACK, 0.5);
            }
        } else if fx.r >= 1 && !mcp {
            c.rect(R::new(e.right() - line, e.y, line, e.h), Rgb::BLACK, 0.4);
        }
    }

    /// A groove for a fader or a pan slider, horizontal or vertical by
    /// shape.
    fn slider_track(&self, c: &mut Canvas, e: R) {
        let p = self.p;
        let n = self.name;
        let vertical = n.contains("vert")
            || (n.starts_with("mcp") && n.contains("volbg") && !n.contains("horz"));
        let g = (2.0 * self.s).round().max(2.0);
        if vertical {
            let x = (e.cx() - g * 0.5).round();
            let r = R::new(x, e.y + 2.0, g, (e.h - 4.0).max(1.0));
            c.rect(r, Rgb::BLACK, if p.light { 0.45 } else { 0.7 });
            c.rect(
                R::new(x + g, r.y, 1.0, r.h),
                Rgb::WHITE,
                if p.light { 0.5 } else { 0.06 },
            );
        } else {
            let y = (e.cy() - g * 0.5).round();
            let r = R::new(e.x + 1.0, y, (e.w - 2.0).max(1.0), g);
            c.rect(r, Rgb::BLACK, if p.light { 0.45 } else { 0.7 });
            c.rect(
                R::new(r.x, y + g, r.w, 1.0),
                Rgb::WHITE,
                if p.light { 0.5 } else { 0.06 },
            );
            if n.contains("pan") || n.contains("width") {
                // Centre mark.
                c.rect(R::new(e.cx().round(), y - g, 1.0, g * 3.0), p.k.label, 0.7);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{Choice, Pal};
    use crate::template::parse_table;

    #[test]
    fn classes() {
        assert_eq!(classify("track_mute_off_ol"), Kind::Overlay);
        assert_eq!(classify("tcp_vol_knob_stack"), Kind::KnobStack);
        assert_eq!(classify("tcp_vol_knob_small"), Kind::KnobBody);
        assert_eq!(classify("mcp_volthumb"), Kind::Thumb);
        assert_eq!(classify("tcp_bg"), Kind::Background);
        assert_eq!(classify("mcp_fxlist_norm"), Kind::ListRow);
        assert_eq!(classify("toolbar_save"), Kind::Toolbar);
        assert_eq!(classify("transport_play"), Kind::Transport);
        assert_eq!(classify("track_fx_norm"), Kind::Button);
    }

    #[test]
    fn every_picture_keeps_size_and_markers() {
        let p = Pal::resolve(&Choice::Named("niru-noir".into()));
        let mut fonts = Fonts::new();
        let table = parse_table(include_str!("../../assets/images.txt")).unwrap();
        for t in table.iter().filter(|t| !t.path.contains('/')) {
            let pm = render(t, &p, &mut fonts, None, &|_| Some((4, 4)));
            assert_eq!((pm.width(), pm.height()), (t.w, t.h), "{}", t.path);
            if let Some(f) = &t.frame {
                assert_eq!(
                    crate::template::Frame::from_pixmap(&pm).as_ref(),
                    Some(f),
                    "{}",
                    t.path
                );
            }
        }
    }

    #[test]
    fn local_pictures_keep_inner_markers() {
        // A scrollbar atlas with a pink divider row inside: REAPER finds the
        // thumb parts by it, so a repainted picture must keep it.
        let p = Pal::resolve(&Choice::Named("niru-noir".into()));
        let mut fonts = Fonts::new();
        let table = parse_table("scrollbar 20 12\ntrack_fx_norm_ol 12 8\n").unwrap();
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
            let pm = render(t, &p, &mut fonts, Some(&src), &|_| Some((4, 4)));
            for (i, (a, b)) in src.pixels().iter().zip(pm.pixels()).enumerate() {
                if is_marker(a) {
                    assert_eq!(a, b, "{} pixel {}", t.path, i);
                }
            }
        }
    }
}
