//! The wood of NIRUX Studio Wood. It is the wood of the NIRUX AUDIO
//! plugins' cheeks (`niruaudio::gui::cheeks`), drawn by the kit itself, and
//! the choice is the plugins' own setting (`cheeks = "walnut" | "ebony" |
//! "off"` in `~/.config/nirux-audio/config.toml`, also in NIRUSETTINGS), so
//! REAPER and the plugins show the same wood.
//!
//! REAPER stretches its pictures between the pink markers, so the wood
//! here is straight grain that runs the way a part is stretched: a cheek
//! is one clean slice across a plugin cheek (away from its knot and
//! screws), repeated down the whole height, so it stays the same however
//! tall REAPER makes it; a rail is the same slice turned to run along.
use super::Draw;
use crate::template::{Frame, Sides, Template};
use niruaudio::gui::canvas::{Canvas, R};
use niruaudio::gui::cheeks::{self, Wood};
use niruaudio::gui::settings::Settings;
use niruaudio::gui::theme::Rgb;

/// The width of a cheek at the ends of the transport (logical pixels).
pub const TRANSPORT: f32 = 12.0;
/// The width of a cheek on each side of the master strip in the mixer.
pub const MASTER: f32 = 8.0;
/// The height of the rail under the name of a mixer strip.
pub const RAIL: f32 = 3.0;
/// The master strip's cheek in a local (Reapertips) layout: only on its
/// right side and narrower, in the free margin that layout leaves there
/// (its meter, value and menu button reach the left edge, its buttons end
/// 7 pixels before the right one).
pub const LOCAL_MASTER: f32 = 5.0;

/// The wood the plugins show: the shared NIRUX AUDIO setting.
pub fn setting() -> Option<Wood> {
    Wood::parse(&Settings::load().cheeks)
}

/// The setting's word for a wood: "walnut", "ebony" or "off".
pub fn word(w: Option<Wood>) -> &'static str {
    match w {
        Some(Wood::Walnut) => "walnut",
        Some(Wood::Ebony) => "ebony",
        None => "off",
    }
}

/// A wood from the command line: walnut, ebony, off, or `setting` for the
/// shared NIRUX AUDIO setting.
pub fn parse(s: &str) -> Result<Option<Option<Wood>>, String> {
    match s {
        "setting" | "auto" => Ok(None),
        "walnut" => Ok(Some(Some(Wood::Walnut))),
        "ebony" => Ok(Some(Some(Wood::Ebony))),
        "off" => Ok(Some(None)),
        _ => Err(format!(
            "unknown wood {s:?}; use setting, walnut, ebony or off"
        )),
    }
}

/// One slice across a plugin cheek `w` device pixels wide at `scale`: the
/// colour of each column, outer edge first when `outer_last` is false.
/// `piece` picks the piece of wood (as a plugin's name does).
pub fn slice(wood: Wood, piece: &str, right: bool, scale: f32, w: u32) -> Vec<Rgb> {
    let s = scale.max(0.5);
    // A tall cheek: its screws sit 16 px from the ends and its knot
    // between 20 % and 80 % of the height, so the rows near 34 (logical)
    // are clean wood near the top of its gradient. Two rows, so the grain
    // stays crisp.
    let h = (400.0 * s).round() as u32;
    let Some(pm) = cheeks::draw(wood, piece, right, s, w.max(1), h) else {
        return vec![Rgb(60, 36, 20); w as usize];
    };
    let y0 = (34.0 * s) as u32;
    let y1 = y0 + 2;
    let n = (y1 - y0).max(1) as f32;
    (0..w)
        .map(|x| {
            let (mut r, mut g, mut b) = (0.0f32, 0.0, 0.0);
            for y in y0..y1 {
                let px = pm.pixels()[(y * w + x) as usize].demultiply();
                r += px.red() as f32;
                g += px.green() as f32;
                b += px.blue() as f32;
            }
            Rgb(
                (r / n).round() as u8,
                (g / n).round() as u8,
                (b / n).round() as u8,
            )
        })
        .collect()
}

/// A cheek with straight grain running down: `r` in device pixels, its
/// outer edge on the left (`right` false) or on the right.
pub fn cheek(c: &mut Canvas, wood: Wood, piece: &str, right: bool, scale: f32, r: R) {
    let w = r.w.round().max(1.0) as u32;
    for (i, col) in slice(wood, piece, right, scale, w).into_iter().enumerate() {
        c.rect(R::new(r.x + i as f32, r.y, 1.0, r.h), col, 1.0);
    }
}

/// A rail with straight grain running along: `r` in device pixels, its
/// lit outer edge at the bottom and its seam at the top.
pub fn rail(c: &mut Canvas, wood: Wood, piece: &str, scale: f32, r: R) {
    let h = r.h.round().max(1.0) as u32;
    // The slice of a right cheek has its seam first and its lit outer
    // edge last: turned, the seam is on top.
    for (i, col) in slice(wood, piece, true, scale, h).into_iter().enumerate() {
        c.rect(R::new(r.x, r.y + i as f32, r.w, 1.0), col, 1.0);
    }
}

/// The pieces of wood (each its own grain, like each plugin's).
const PIECE_TRANSPORT: &str = "nirux-reapertheme transport";
const PIECE_MASTER: &str = "nirux-reapertheme master";
const PIECE_STRIP: &str = "nirux-reapertheme strip";

/// The pictures that carry wood, at one scale: (name, content width,
/// content height, fixed margins), all in device pixels. A local layout
/// (`local`) gets a right-only master cheek and no name field rail: the
/// Reapertips layout shows no mixer name field, so its rail goes on the
/// track number field instead, which that layout frames itself.
fn shapes(s: f32, local: bool) -> Vec<(&'static str, u32, u32, Sides)> {
    let px = |v: f32| (v * s).round().max(1.0) as u32;
    let cheek = |w: u32| Sides {
        l: w,
        t: 1,
        r: w,
        b: 1,
    };
    let (ct, cm) = (px(TRANSPORT), px(MASTER));
    // The name field: rounded corners fixed, the rail and the field's
    // bottom corners in the fixed bottom, only the flat middle stretched.
    let corner = px(4.0);
    let name = Sides {
        l: corner,
        t: corner,
        r: corner,
        b: px(RAIL) + corner,
    };
    if local {
        let master = Sides {
            l: 1,
            t: 1,
            r: px(LOCAL_MASTER),
            b: 1,
        };
        let mw = master.l + master.r + 6;
        return vec![
            ("transport_bg", 2 * ct + 6, 6, cheek(ct)),
            ("mcp_mainbg", mw, 6, master),
            ("mcp_mainbgsel", mw, 6, master),
        ];
    }
    vec![
        ("transport_bg", 2 * ct + 6, 6, cheek(ct)),
        ("mcp_mainbg", 2 * cm + 6, 6, cheek(cm)),
        ("mcp_mainbgsel", 2 * cm + 6, 6, cheek(cm)),
        ("mcp_namebg", name.l + name.r + 4, name.t + name.b + 4, name),
    ]
}

/// A template of the given content size and fixed margins.
fn framed(path: String, w: u32, h: u32, fixed: Sides) -> Template {
    let (w, h) = (w + 2, h + 2);
    Template {
        path,
        w,
        h,
        frame: Some(Frame::with_fixed(w, h, fixed)),
    }
}

/// Whether a picture of a layout can only be stretched as a whole (no
/// frame, or a tiny one): Studio Wood then draws its own, with the wood in
/// parts REAPER does not stretch across the grain.
fn plain(t: &Template) -> bool {
    match &t.frame {
        None => true,
        Some(_) => t.w.max(t.h) <= 12,
    }
}

/// Studio Wood's pictures in a layout: the transport, the master strip's
/// background and the mixer name field are drawn with wood where REAPER
/// stretches them along the grain. Pictures a layout already frames with
/// room for the wood keep their geometry. `scales` are the folders to
/// fill in where the layout has no picture of its own ("" for 100 %,
/// "150/", "200/"). `local` is a local (Reapertips) layout (see `shapes`).
pub fn adapt_templates(list: &mut Vec<Template>, scales: &[&str], local: bool) {
    let open: Vec<&str> = shapes(1.0, local)
        .into_iter()
        .map(|(name, ..)| name)
        .filter(|name| base_plain(list, name))
        .collect();
    for (dir, s) in [("", 1.0f32), ("150/", 1.5), ("200/", 2.0)] {
        for (name, w, h, fixed) in shapes(s, local) {
            let at = list
                .iter()
                .position(|t| t.path.eq_ignore_ascii_case(&format!("{dir}{name}")));
            match at {
                Some(i) if plain(&list[i]) => {
                    let path = list[i].path.clone();
                    list[i] = framed(path, w, h, fixed);
                }
                Some(_) => {}
                None if scales.contains(&dir) && open.contains(&name) => {
                    list.push(framed(format!("{dir}{name}"), w, h, fixed));
                }
                None => {}
            }
        }
    }
}

/// Whether the 100 % picture of `name` is missing or plain: only then are
/// scaled pictures added (a layout's own frame is never second-guessed).
fn base_plain(list: &[Template], name: &str) -> bool {
    list.iter()
        .find(|t| t.path.eq_ignore_ascii_case(name))
        .is_none_or(plain)
}

impl Draw<'_> {
    /// The wood of Studio Wood on a background picture that has a place
    /// for it, drawn over Studio's drawing of it. False when the picture
    /// has no wood.
    pub(super) fn studio_wood(&self, c: &mut Canvas) -> bool {
        let Some(wood) = self.p.wood.filter(|_| self.p.studio_wood) else {
            return false;
        };
        let n = self.name;
        let s = self.s;
        let e = self.element();
        let fx = self.t.fixed();
        let px = |v: f32| (v * s).round().max(1.0);
        let cheeks = |c: &mut Canvas, want: f32, piece: &str| {
            // Only in the fixed ends: REAPER stretches those up and down,
            // along the grain, never across it.
            let l = want.min(fx.l as f32);
            let r = want.min(fx.r as f32);
            if l >= 2.0 {
                cheek(c, wood, piece, false, s, R::new(e.x, e.y, l, e.h));
            }
            if r >= 2.0 {
                cheek(c, wood, piece, true, s, R::new(e.right() - r, e.y, r, e.h));
            }
        };
        if n.starts_with("transport_bg") {
            cheeks(c, px(TRANSPORT), PIECE_TRANSPORT);
            return true;
        }
        if n == "mcp_mainbg" || n == "mcp_mainbgsel" {
            if self.p.local_layout {
                // The layout's meter and value reach the strip's left
                // edge: a narrow cheek on the right only.
                let r = px(LOCAL_MASTER).min(fx.r as f32);
                if r < 2.0 {
                    return false;
                }
                cheek(
                    c,
                    wood,
                    PIECE_MASTER,
                    true,
                    s,
                    R::new(e.right() - r, e.y, r, e.h),
                );
            } else {
                cheeks(c, px(MASTER), PIECE_MASTER);
            }
            return true;
        }
        if n == "mcp_idxbg" || n == "mcp_idxbg_sel" {
            // A local layout: the rail at the top of the track number
            // field, right under the name, where the layout keeps it fixed.
            let Some(r) = self.idx_rail() else {
                return false;
            };
            rail(c, wood, PIECE_STRIP, s, r);
            return true;
        }
        if n == "mcp_namebg" || n == "mcp_namebg_sel" {
            let h = px(RAIL);
            if (fx.b as f32) < h + 1.0 {
                return false;
            }
            let r = R::new(e.x, e.bottom() - h, e.w, h);
            rail(c, wood, PIECE_STRIP, s, r);
            return true;
        }
        false
    }

    /// Where a local layout's track number field has its rail: the top
    /// of the field, when the layout keeps that part fixed (not
    /// stretched). None in the NIRUX layout (its rail is under the name
    /// field) and without wood.
    pub(super) fn idx_rail(&self) -> Option<R> {
        if !(self.p.local_layout && self.p.studio_wood && self.p.wood.is_some()) {
            return None;
        }
        if !self.name.starts_with("mcp_idxbg") {
            return None;
        }
        let h = (RAIL * self.s).round().max(1.0);
        if (self.t.fixed().t as f32) < h + 1.0 {
            return None;
        }
        let e = self.element();
        (e.h > h + 1.0).then(|| R::new(e.x, e.y, e.w, h))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_parsing() {
        assert_eq!(parse("walnut").unwrap(), Some(Some(Wood::Walnut)));
        assert_eq!(parse("ebony").unwrap(), Some(Some(Wood::Ebony)));
        assert_eq!(parse("off").unwrap(), Some(None));
        assert_eq!(parse("setting").unwrap(), None);
        assert!(parse("oak").is_err());
        assert_eq!(word(Some(Wood::Ebony)), "ebony");
        assert_eq!(word(None), "off");
    }

    #[test]
    fn a_slice_is_wood_coloured_and_stable() {
        for (wood, warm) in [(Wood::Walnut, true), (Wood::Ebony, false)] {
            let a = slice(wood, "nirux-reapertheme-transport", false, 1.0, 10);
            let b = slice(wood, "nirux-reapertheme-transport", false, 1.0, 10);
            assert_eq!(a, b);
            assert_eq!(a.len(), 10);
            let mid = a[5];
            assert!(mid.luma() < 0.35, "{wood:?} {mid:?}");
            if warm {
                assert!(mid.0 > mid.2 + 15, "walnut is warm: {mid:?}");
            } else {
                assert!(mid.0.abs_diff(mid.2) < 20, "ebony is near neutral: {mid:?}");
            }
            // Grain: the columns are not all the same.
            assert!(a.iter().any(|c| c != &a[0]));
        }
    }
}
