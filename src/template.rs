//! The geometry of one theme image: its path, its size and the pink and
//! yellow marker pixels on its border that tell REAPER how to stretch it
//! and how far it reaches outside its element. The generator keeps the
//! markers exactly and draws new pictures inside them.
use tiny_skia::Pixmap;

/// One marker pixel on the border.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    None,
    Pink,
    Yellow,
}

impl Mark {
    pub fn rgba(self) -> Option<[u8; 4]> {
        match self {
            Mark::None => None,
            Mark::Pink => Some([255, 0, 255, 255]),
            Mark::Yellow => Some([255, 255, 0, 255]),
        }
    }
}

/// The four border lines of an image with markers: top and bottom from
/// left to right, left and right from top to bottom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub top: Vec<Mark>,
    pub left: Vec<Mark>,
    pub bottom: Vec<Mark>,
    pub right: Vec<Mark>,
}

/// Margins in pixels (left, top, right, bottom).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Sides {
    pub l: u32,
    pub t: u32,
    pub r: u32,
    pub b: u32,
}

/// Runs along one edge from its start corner: (yellow, pink) lengths, the
/// corner pixel not counted.
fn runs(line: &[Mark]) -> (u32, u32) {
    let mut it = line.iter().peekable();
    let mut yellow = 0;
    let mut pink = 0;
    let mut first = true;
    while let Some(&&m) = it.peek() {
        if m != Mark::Yellow {
            break;
        }
        yellow += 1;
        it.next();
    }
    if yellow > 0 {
        yellow -= 1;
        first = false;
    }
    while let Some(&&m) = it.peek() {
        if m != Mark::Pink {
            break;
        }
        pink += 1;
        it.next();
    }
    if first && pink > 0 {
        pink -= 1;
    }
    (yellow, pink)
}

impl Frame {
    /// Yellow margins: how far the picture reaches outside its element.
    pub fn outer(&self) -> Sides {
        let rev = |v: &[Mark]| v.iter().rev().copied().collect::<Vec<_>>();
        Sides {
            l: runs(&self.top).0,
            t: runs(&self.left).0,
            r: runs(&rev(&self.bottom)).0,
            b: runs(&rev(&self.right)).0,
        }
    }

    /// Pink margins: the parts that are not stretched (or, for an overlay,
    /// the area outside the button).
    pub fn fixed(&self) -> Sides {
        let rev = |v: &[Mark]| v.iter().rev().copied().collect::<Vec<_>>();
        Sides {
            l: runs(&self.top).1,
            t: runs(&self.left).1,
            r: runs(&rev(&self.bottom)).1,
            b: runs(&rev(&self.right)).1,
        }
    }

    /// Parse the compact form used in `assets/images.txt`: "P1,.47".
    pub fn parse_line(s: &str, len: usize) -> Option<Vec<Mark>> {
        let mut out = Vec::with_capacity(len);
        for run in s.split(',') {
            let (c, n) = run.split_at(1);
            let n: usize = n.parse().ok()?;
            let m = match c {
                "P" => Mark::Pink,
                "Y" => Mark::Yellow,
                "." => Mark::None,
                _ => return None,
            };
            out.extend(std::iter::repeat_n(m, n));
        }
        (out.len() == len).then_some(out)
    }

    /// The markers of a decoded picture, when its top left pixel is one.
    pub fn from_pixmap(pm: &Pixmap) -> Option<Frame> {
        let (w, h) = (pm.width() as usize, pm.height() as usize);
        if w < 3 || h < 3 {
            return None;
        }
        let at = |x: usize, y: usize| -> Mark {
            let p = pm.pixels()[y * w + x].demultiply();
            match (p.red(), p.green(), p.blue(), p.alpha()) {
                (255, 0, 255, a) if a > 0 => Mark::Pink,
                (255, 255, 0, a) if a > 0 => Mark::Yellow,
                _ => Mark::None,
            }
        };
        let f = Frame {
            top: (0..w).map(|x| at(x, 0)).collect(),
            left: (0..h).map(|y| at(0, y)).collect(),
            bottom: (0..w).map(|x| at(x, h - 1)).collect(),
            right: (0..h).map(|y| at(w - 1, y)).collect(),
        };
        let any = |v: &[Mark]| v.iter().any(|m| *m != Mark::None);
        (any(&f.top) || any(&f.left) || any(&f.bottom) || any(&f.right)).then_some(f)
    }

    /// A classic frame for a `w` x `h` picture (markers included) whose
    /// parts `fixed` from each side are not stretched and which reaches
    /// nowhere outside its element.
    pub fn with_fixed(w: u32, h: u32, fixed: Sides) -> Frame {
        // The corner pixel and then `n` pink pixels from the start.
        let head = |len: u32, n: u32| -> Vec<Mark> {
            (0..len)
                .map(|i| if i <= n { Mark::Pink } else { Mark::None })
                .collect()
        };
        let tail = |len: u32, n: u32| {
            let mut v = head(len, n);
            v.reverse();
            v
        };
        Frame {
            top: head(w, fixed.l),
            left: head(h, fixed.t),
            bottom: tail(w, fixed.r),
            right: tail(h, fixed.b),
        }
    }

    /// True for the classic frame whose top left pixel is a marker: its
    /// runs from the corners are stretch and extent margins.
    pub fn classic(&self) -> bool {
        self.top.first().is_some_and(|m| *m != Mark::None)
    }

    /// Which border lines are marker lines (left, top, right, bottom). A
    /// row with a marker is one; a column is one when it has a marker
    /// outside the marker rows.
    pub fn lines(&self) -> (bool, bool, bool, bool) {
        let any = |v: &[Mark]| v.iter().any(|m| *m != Mark::None);
        let top = any(&self.top);
        let bottom = any(&self.bottom);
        let h = self.left.len();
        let inner = |v: &[Mark]| {
            v.iter()
                .enumerate()
                .any(|(i, m)| *m != Mark::None && !(top && i == 0) && !(bottom && i + 1 == h))
        };
        (inner(&self.left), top, inner(&self.right), bottom)
    }

    /// Write the markers into a picture; other border pixels become clear.
    pub fn apply(&self, pm: &mut Pixmap) {
        let w = pm.width() as usize;
        let h = pm.height() as usize;
        let data = pm.data_mut();
        let mut put = |x: usize, y: usize, m: Mark| {
            let i = (y * w + x) * 4;
            let v = m.rgba().unwrap_or([0, 0, 0, 0]);
            data[i..i + 4].copy_from_slice(&v);
        };
        for x in 0..w {
            put(x, 0, Mark::None);
            put(x, h - 1, Mark::None);
        }
        for y in 0..h {
            put(0, y, Mark::None);
            put(w - 1, y, Mark::None);
        }
        for (x, m) in self.top.iter().enumerate() {
            if *m != Mark::None {
                put(x, 0, *m);
            }
        }
        for (x, m) in self.bottom.iter().enumerate() {
            if *m != Mark::None {
                put(x, h - 1, *m);
            }
        }
        for (y, m) in self.left.iter().enumerate() {
            if *m != Mark::None {
                put(0, y, *m);
            }
        }
        for (y, m) in self.right.iter().enumerate() {
            if *m != Mark::None {
                put(w - 1, y, *m);
            }
        }
    }
}

/// One image to draw.
#[derive(Clone, Debug, PartialEq)]
pub struct Template {
    /// The path inside the theme's image folder, with `/` and without
    /// `.png` ("150/tcp_mute_on_ol").
    pub path: String,
    pub w: u32,
    pub h: u32,
    pub frame: Option<Frame>,
}

impl Template {
    /// The file name without folder and extension, lower case, without a
    /// `_hidpi` suffix.
    pub fn name(&self) -> String {
        let base = self.path.rsplit('/').next().unwrap_or(&self.path);
        let base = base.to_ascii_lowercase();
        base.strip_suffix("_hidpi").unwrap_or(&base).to_string()
    }

    /// The drawing scale of the folder: 150 is 1.5, 200 is 2, `_hidpi` 2.
    pub fn scale(&self) -> f32 {
        let mut s = 1.0;
        for part in self.path.split('/') {
            match part {
                "150" => s = 1.5,
                "200" => s = 2.0,
                "250" => s = 2.5,
                _ => {}
            }
        }
        if self.path.to_ascii_lowercase().ends_with("_hidpi") {
            s *= 2.0;
        }
        s
    }

    /// The drawable area: inside the marker border when there is one.
    pub fn content(&self) -> (u32, u32, u32, u32) {
        let Some(f) = &self.frame else {
            return (0, 0, self.w, self.h);
        };
        let (l, t, r, b) = f.lines();
        let (l, t, r, b) = (l as u32, t as u32, r as u32, b as u32);
        (
            l,
            t,
            self.w.saturating_sub(l + r),
            self.h.saturating_sub(t + b),
        )
    }

    fn classic(&self) -> Option<&Frame> {
        self.frame.as_ref().filter(|f| f.classic())
    }

    pub fn outer(&self) -> Sides {
        self.classic().map(Frame::outer).unwrap_or_default()
    }

    pub fn fixed(&self) -> Sides {
        self.classic().map(Frame::fixed).unwrap_or_default()
    }
}

/// The fallback image table (`assets/images.txt`).
pub fn parse_table(text: &str) -> Result<Vec<Template>, String> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let err = || format!("images.txt line {}: {line}", n + 1);
        let mut parts = line.split_whitespace();
        let path = parts.next().ok_or_else(err)?.to_string();
        let w: u32 = parts.next().and_then(|v| v.parse().ok()).ok_or_else(err)?;
        let h: u32 = parts.next().and_then(|v| v.parse().ok()).ok_or_else(err)?;
        let rest: Vec<&str> = parts.collect();
        let frame = if rest.is_empty() {
            None
        } else {
            let get = |k: &str| rest.iter().find_map(|p| p.strip_prefix(k));
            let t = get("T=").ok_or_else(err)?;
            let l = get("L=").ok_or_else(err)?;
            let b = get("B=").ok_or_else(err)?;
            let r = get("R=").ok_or_else(err)?;
            Some(Frame {
                top: Frame::parse_line(t, w as usize).ok_or_else(err)?,
                left: Frame::parse_line(l, h as usize).ok_or_else(err)?,
                bottom: Frame::parse_line(b, w as usize).ok_or_else(err)?,
                right: Frame::parse_line(r, h as usize).ok_or_else(err)?,
            })
        };
        out.push(Template { path, w, h, frame });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn margins_from_runs() {
        let t = parse_table("tcp_bg 48 12 T=P1,.47 L=P1,.11 B=.15,P33 R=.10,P2\n").unwrap();
        let f = t[0].fixed();
        assert_eq!(
            f,
            Sides {
                l: 0,
                t: 0,
                r: 32,
                b: 1
            }
        );
        assert_eq!(t[0].outer(), Sides::default());
        let k =
            parse_table("knob 25 26 T=Y3,P1,.21 L=Y2,P1,.23 B=.22,P1,Y2 R=.21,P1,Y4\n").unwrap();
        assert_eq!(
            k[0].outer(),
            Sides {
                l: 2,
                t: 1,
                r: 1,
                b: 3
            }
        );
        assert_eq!(
            k[0].fixed(),
            Sides {
                l: 1,
                t: 1,
                r: 1,
                b: 1
            }
        );
        let th = parse_table("thumb 21 31 T=.20,P1 L=.31 B=.20,P1 R=P5,.21,P5\n").unwrap();
        assert_eq!(th[0].content(), (0, 1, 20, 29));
        assert_eq!(th[0].fixed(), Sides::default());
    }

    #[test]
    fn scale_and_name() {
        let t = Template {
            path: "150/Track_Mute_On_hidpi".into(),
            w: 4,
            h: 4,
            frame: None,
        };
        assert_eq!(t.name(), "track_mute_on");
        assert_eq!(t.scale(), 3.0);
    }
}
