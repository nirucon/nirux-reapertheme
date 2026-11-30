//! Line icons for NIRUX Studio: the same set as the retro pixel icons,
//! drawn as smooth anti-aliased strokes and shapes on a 16 x 16 grid with
//! round ends, so they stay crisp at 100, 150 and 200 %.
use super::icons;
use niruaudio::gui::canvas::{Canvas, R};
use niruaudio::gui::theme::Rgb;
use std::f32::consts::PI;

/// A 16 x 16 icon grid mapped into a square in device pixels.
struct Pen<'a, 'b> {
    c: &'a mut Canvas<'b>,
    x0: f32,
    y0: f32,
    u: f32,
    col: Rgb,
    a: f32,
    w: f32,
}

impl Pen<'_, '_> {
    fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (self.x0 + x * self.u, self.y0 + y * self.u)
    }

    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        let (a, b) = self.p(x0, y0);
        let (c, d) = self.p(x1, y1);
        self.c.line(a, b, c, d, self.col, self.a, self.w);
    }

    fn poly(&mut self, pts: &[(f32, f32)]) {
        let v: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.c.polyline(&v, self.col, self.a, self.w);
    }

    fn closed(&mut self, pts: &[(f32, f32)]) {
        let mut v: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        if let Some(first) = v.first().copied() {
            v.push(first);
        }
        self.c.polyline(&v, self.col, self.a, self.w);
    }

    fn fill(&mut self, pts: &[(f32, f32)]) {
        let v: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.c.polygon(&v, self.col, self.a);
    }

    fn ring(&mut self, x: f32, y: f32, r: f32) {
        let (cx, cy) = self.p(x, y);
        self.c.ring(cx, cy, r * self.u, self.col, self.a, self.w);
    }

    fn dot(&mut self, x: f32, y: f32, r: f32) {
        let (cx, cy) = self.p(x, y);
        self.c.circle(cx, cy, r * self.u, self.col, self.a);
    }

    /// An arc in degrees, 0 up and clockwise.
    fn arc(&mut self, x: f32, y: f32, r: f32, d0: f32, d1: f32) {
        let (cx, cy) = self.p(x, y);
        self.c.arc(
            cx,
            cy,
            r * self.u,
            d0 * PI / 180.0,
            d1 * PI / 180.0,
            self.col,
            self.a,
            self.w,
        );
    }

    fn box_fill(&mut self, x: f32, y: f32, w: f32, h: f32, rad: f32) {
        let (px, py) = self.p(x, y);
        self.c.rrect(
            R::new(px, py, w * self.u, h * self.u),
            rad * self.u,
            self.col,
            self.a,
        );
    }

    fn box_line(&mut self, x: f32, y: f32, w: f32, h: f32, rad: f32) {
        let (px, py) = self.p(x, y);
        self.c.rrect_stroke(
            R::new(px, py, w * self.u, h * self.u),
            rad * self.u,
            self.col,
            self.a,
            self.w,
        );
    }
}

/// The name of the line icon for a pixel icon, when there is one.
pub fn name_of(rows: &[&str]) -> Option<&'static str> {
    let table: &[(&[&str], &str)] = &[
        (icons::PLAY, "play"),
        (icons::STOP, "stop"),
        (icons::PAUSE, "pause"),
        (icons::REC, "rec"),
        (icons::REPEAT, "repeat"),
        (icons::HOME, "home"),
        (icons::END, "end"),
        (icons::PREV, "prev"),
        (icons::NEXT, "next"),
        (icons::ENV, "env"),
        (icons::PHASE, "phase"),
        (icons::SPEAKER, "speaker"),
        (icons::SPEAKER_AUTO, "speaker_auto"),
        (icons::FOLDER, "folder"),
        (icons::FOLDER_OPEN, "folder_open"),
        (icons::LOCK, "lock"),
        (icons::UNLOCK, "unlock"),
        (icons::NOTE, "note"),
        (icons::UNDO, "undo"),
        (icons::REDO, "redo"),
        (icons::NEW, "new"),
        (icons::SAVE, "save"),
        (icons::LOAD, "load"),
        (icons::METRO, "metro"),
        (icons::SNAP, "snap"),
        (icons::GRID, "grid"),
        (icons::XFADE, "xfade"),
        (icons::FILTER, "filter"),
        (icons::DOCK, "dock"),
        (icons::RIPPLE, "ripple"),
        (icons::PIANO, "piano"),
        (icons::LIST, "list"),
        (icons::GEAR, "gear"),
        (icons::FX, "fx"),
        (icons::POWER, "power"),
        (icons::PLUS, "plus"),
        (icons::MINUS, "minus"),
        (icons::DROP, "drop"),
        (icons::CROSS, "cross"),
        (icons::DOWN, "down"),
        (icons::UP, "up"),
        (icons::LEFT, "left"),
        (icons::RIGHT, "right"),
        (icons::EYE, "eye"),
        (icons::TARGET, "target"),
        (icons::DIAMOND, "diamond"),
        (icons::TRIANGLE, "triangle"),
        (icons::RECT, "rect"),
        (icons::LINK, "link"),
        (icons::STEP, "step"),
        (icons::DB, "db"),
    ];
    table.iter().find(|(r, _)| *r == rows).map(|(_, n)| *n)
}

/// Every icon this module draws.
pub const ALL: &[&str] = &[
    "play",
    "stop",
    "pause",
    "rec",
    "repeat",
    "home",
    "end",
    "prev",
    "next",
    "env",
    "phase",
    "speaker",
    "speaker_auto",
    "folder",
    "folder_open",
    "lock",
    "unlock",
    "note",
    "undo",
    "redo",
    "new",
    "save",
    "load",
    "metro",
    "snap",
    "grid",
    "xfade",
    "filter",
    "dock",
    "ripple",
    "piano",
    "list",
    "gear",
    "fx",
    "power",
    "plus",
    "minus",
    "drop",
    "cross",
    "down",
    "up",
    "left",
    "right",
    "eye",
    "target",
    "diamond",
    "triangle",
    "rect",
    "link",
    "step",
    "db",
];

/// Draw icon `name` centred in `r`, `size` pixels square, with a stroke of
/// `stroke` pixels. Returns false for an unknown name.
pub fn draw(c: &mut Canvas, name: &str, r: R, size: f32, col: Rgb, stroke: f32) -> bool {
    let size = size.max(6.0);
    let u = size / 16.0;
    let x0 = (r.cx() - size * 0.5).round();
    let y0 = (r.cy() - size * 0.5).round();
    let mut g = Pen {
        c,
        x0,
        y0,
        u,
        col,
        a: 1.0,
        w: stroke,
    };
    match name {
        "play" => g.fill(&[(4.5, 2.5), (13.5, 8.0), (4.5, 13.5)]),
        "stop" => g.box_fill(3.0, 3.0, 10.0, 10.0, 1.6),
        "pause" => {
            g.box_fill(3.5, 2.5, 3.2, 11.0, 1.0);
            g.box_fill(9.3, 2.5, 3.2, 11.0, 1.0);
        }
        "rec" => g.dot(8.0, 8.0, 5.2),
        "repeat" => {
            g.poly(&[(2.5, 9.0), (2.5, 7.0)]);
            g.arc(5.5, 7.0, 3.0, 270.0, 360.0);
            g.line(5.5, 4.0, 12.5, 4.0);
            g.poly(&[(10.5, 2.0), (12.5, 4.0), (10.5, 6.0)]);
            g.poly(&[(13.5, 7.0), (13.5, 9.0)]);
            g.arc(10.5, 9.0, 3.0, 90.0, 180.0);
            g.line(10.5, 12.0, 3.5, 12.0);
            g.poly(&[(5.5, 10.0), (3.5, 12.0), (5.5, 14.0)]);
        }
        "home" => {
            g.line(3.0, 3.0, 3.0, 13.0);
            g.fill(&[(13.5, 3.0), (5.5, 8.0), (13.5, 13.0)]);
        }
        "end" => {
            g.line(13.0, 3.0, 13.0, 13.0);
            g.fill(&[(2.5, 3.0), (10.5, 8.0), (2.5, 13.0)]);
        }
        "prev" => {
            g.fill(&[(8.0, 3.5), (2.0, 8.0), (8.0, 12.5)]);
            g.fill(&[(14.0, 3.5), (8.0, 8.0), (14.0, 12.5)]);
        }
        "next" => {
            g.fill(&[(2.0, 3.5), (8.0, 8.0), (2.0, 12.5)]);
            g.fill(&[(8.0, 3.5), (14.0, 8.0), (8.0, 12.5)]);
        }
        "env" => {
            g.poly(&[(2.0, 12.0), (6.0, 5.0), (10.0, 9.5), (14.0, 3.5)]);
            for (x, y) in [(2.0, 12.0), (6.0, 5.0), (10.0, 9.5), (14.0, 3.5)] {
                g.dot(x, y, 1.6);
            }
        }
        "phase" => {
            g.ring(8.0, 8.0, 4.6);
            g.line(3.0, 13.0, 13.0, 3.0);
        }
        "speaker" | "speaker_auto" => {
            g.fill(&[
                (2.0, 6.0),
                (4.8, 6.0),
                (8.5, 2.8),
                (8.5, 13.2),
                (4.8, 10.0),
                (2.0, 10.0),
            ]);
            g.arc(8.5, 8.0, 3.0, 45.0, 135.0);
            if name == "speaker" {
                g.arc(8.5, 8.0, 5.8, 45.0, 135.0);
            } else {
                g.dot(13.5, 3.5, 1.8);
            }
        }
        "folder" | "load" => {
            g.closed(&[
                (2.0, 3.5),
                (6.0, 3.5),
                (7.5, 5.0),
                (14.0, 5.0),
                (14.0, 12.5),
                (2.0, 12.5),
            ]);
            if name == "load" {
                g.poly(&[(6.0, 9.5), (8.0, 7.5), (10.0, 9.5)]);
            }
        }
        "folder_open" => {
            let pts = [
                (2.0, 3.5),
                (6.0, 3.5),
                (7.5, 5.0),
                (14.0, 5.0),
                (14.0, 12.5),
                (2.0, 12.5),
            ];
            g.a = 0.35;
            g.fill(&pts);
            g.a = 1.0;
            g.closed(&pts);
        }
        "lock" | "unlock" => {
            g.box_fill(3.0, 7.5, 10.0, 6.5, 1.5);
            if name == "lock" {
                g.arc(8.0, 5.5, 3.0, 270.0, 450.0);
                g.line(5.0, 5.5, 5.0, 7.5);
                g.line(11.0, 5.5, 11.0, 7.5);
            } else {
                g.arc(8.0, 4.5, 3.0, 270.0, 450.0);
                g.line(5.0, 4.5, 5.0, 7.5);
            }
        }
        "note" => {
            g.dot(5.3, 12.0, 2.4);
            g.line(7.5, 12.0, 7.5, 2.5);
            g.poly(&[(7.5, 2.5), (12.0, 4.0), (12.0, 6.5)]);
        }
        "undo" | "redo" => {
            let m = |x: f32| if name == "redo" { 16.0 - x } else { x };
            g.poly(&[(m(5.5), 9.0), (m(2.5), 6.0), (m(5.5), 3.0)]);
            g.line(m(2.5), 6.0, m(9.5), 6.0);
            if name == "undo" {
                g.arc(9.5, 9.5, 3.5, 0.0, 180.0);
            } else {
                g.arc(6.5, 9.5, 3.5, 180.0, 360.0);
            }
            g.line(m(9.5), 13.0, m(6.5), 13.0);
        }
        "new" => {
            g.closed(&[
                (3.5, 1.8),
                (9.5, 1.8),
                (12.5, 4.8),
                (12.5, 14.2),
                (3.5, 14.2),
            ]);
            g.line(8.0, 7.0, 8.0, 11.5);
            g.line(5.8, 9.2, 10.2, 9.2);
        }
        "save" => {
            g.box_line(2.5, 2.5, 11.0, 11.0, 1.6);
            g.box_line(5.0, 2.5, 6.0, 3.5, 0.5);
            g.box_line(5.0, 9.0, 6.0, 4.5, 0.5);
        }
        "metro" => {
            g.closed(&[(4.5, 14.0), (6.5, 2.0), (9.5, 2.0), (11.5, 14.0)]);
            g.line(8.0, 11.0, 12.8, 4.0);
            g.line(5.2, 10.5, 10.8, 10.5);
        }
        "snap" => {
            g.arc(8.0, 8.0, 4.5, 90.0, 270.0);
            g.line(3.5, 8.0, 3.5, 3.0);
            g.line(12.5, 8.0, 12.5, 3.0);
            g.box_fill(2.2, 2.0, 2.6, 2.6, 0.5);
            g.box_fill(11.2, 2.0, 2.6, 2.6, 0.5);
        }
        "grid" => {
            g.box_line(2.5, 2.5, 11.0, 11.0, 1.6);
            g.line(6.2, 2.5, 6.2, 13.5);
            g.line(9.8, 2.5, 9.8, 13.5);
            g.line(2.5, 6.2, 13.5, 6.2);
            g.line(2.5, 9.8, 13.5, 9.8);
        }
        "xfade" => {
            g.poly(&[(2.0, 12.0), (6.0, 11.0), (10.0, 5.0), (14.0, 4.0)]);
            g.poly(&[(2.0, 4.0), (6.0, 5.0), (10.0, 11.0), (14.0, 12.0)]);
        }
        "filter" => g.closed(&[
            (2.5, 3.0),
            (13.5, 3.0),
            (9.3, 8.5),
            (9.3, 13.0),
            (6.7, 11.7),
            (6.7, 8.5),
        ]),
        "dock" => {
            g.box_line(2.0, 2.5, 12.0, 11.0, 1.6);
            g.box_fill(2.0, 9.0, 12.0, 4.5, 1.0);
        }
        "ripple" => {
            g.box_fill(1.5, 4.5, 3.5, 7.0, 0.8);
            g.box_fill(6.0, 4.5, 3.5, 7.0, 0.8);
            g.line(10.5, 8.0, 14.0, 8.0);
            g.poly(&[(12.2, 6.0), (14.2, 8.0), (12.2, 10.0)]);
        }
        "piano" => {
            g.box_line(2.0, 2.5, 12.0, 11.0, 1.2);
            g.line(6.0, 8.0, 6.0, 13.5);
            g.line(10.0, 8.0, 10.0, 13.5);
            g.box_fill(4.8, 2.5, 2.4, 5.8, 0.4);
            g.box_fill(8.8, 2.5, 2.4, 5.8, 0.4);
        }
        "list" => {
            g.line(3.0, 4.5, 13.0, 4.5);
            g.line(3.0, 8.0, 13.0, 8.0);
            g.line(3.0, 11.5, 13.0, 11.5);
        }
        "gear" => {
            g.ring(8.0, 8.0, 4.2);
            g.ring(8.0, 8.0, 1.6);
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                let (sn, co) = (a.sin(), a.cos());
                g.line(
                    8.0 + sn * 4.4,
                    8.0 - co * 4.4,
                    8.0 + sn * 6.3,
                    8.0 - co * 6.3,
                );
            }
        }
        "power" => {
            g.arc(8.0, 8.5, 5.0, 40.0, 320.0);
            g.line(8.0, 2.0, 8.0, 8.0);
        }
        "plus" => {
            g.line(3.0, 8.0, 13.0, 8.0);
            g.line(8.0, 3.0, 8.0, 13.0);
        }
        "minus" => g.line(3.0, 8.0, 13.0, 8.0),
        "cross" => {
            g.line(4.0, 4.0, 12.0, 12.0);
            g.line(12.0, 4.0, 4.0, 12.0);
        }
        "drop" => g.fill(&[(4.0, 6.0), (12.0, 6.0), (8.0, 10.5)]),
        "down" => g.poly(&[(3.5, 6.0), (8.0, 10.5), (12.5, 6.0)]),
        "up" => g.poly(&[(3.5, 10.0), (8.0, 5.5), (12.5, 10.0)]),
        "left" => g.poly(&[(10.0, 3.5), (5.5, 8.0), (10.0, 12.5)]),
        "right" => g.poly(&[(6.0, 3.5), (10.5, 8.0), (6.0, 12.5)]),
        "eye" => {
            let mut top = Vec::new();
            let mut bottom = Vec::new();
            for i in 0..=12 {
                let t = i as f32 / 12.0;
                let x = 1.5 + 13.0 * t;
                let h = 4.2 * (PI * t).sin();
                top.push((x, 8.0 - h));
                bottom.push((x, 8.0 + h));
            }
            g.poly(&top);
            g.poly(&bottom);
            g.dot(8.0, 8.0, 2.0);
        }
        "target" => {
            g.ring(8.0, 8.0, 5.5);
            g.ring(8.0, 8.0, 2.6);
            g.dot(8.0, 8.0, 0.9);
        }
        "diamond" => g.fill(&[(8.0, 2.5), (13.5, 8.0), (8.0, 13.5), (2.5, 8.0)]),
        "triangle" => g.fill(&[(8.0, 3.0), (13.5, 12.5), (2.5, 12.5)]),
        "rect" => g.box_fill(3.0, 4.5, 10.0, 7.0, 1.2),
        "link" => {
            g.box_line(1.5, 5.5, 7.5, 5.0, 2.5);
            g.box_line(7.0, 5.5, 7.5, 5.0, 2.5);
        }
        "step" => g.poly(&[
            (2.0, 13.0),
            (2.0, 10.0),
            (6.0, 10.0),
            (6.0, 7.0),
            (10.0, 7.0),
            (10.0, 4.0),
            (14.0, 4.0),
        ]),
        "fx" | "db" => {
            // Letters, drawn as strokes so they match the other icons.
            if name == "fx" {
                g.poly(&[(7.0, 13.0), (7.0, 5.0)]);
                g.arc(9.5, 5.0, 2.5, 270.0, 360.0);
                g.line(5.0, 7.5, 9.0, 7.5);
                g.line(10.0, 7.5, 14.0, 13.0);
                g.line(14.0, 7.5, 10.0, 13.0);
            } else {
                g.ring(4.5, 10.0, 2.6);
                g.line(7.1, 4.0, 7.1, 12.6);
                g.line(10.0, 4.0, 10.0, 12.6);
                g.arc(12.0, 9.8, 2.2, 0.0, 180.0);
                g.line(10.0, 7.6, 12.0, 7.6);
                g.line(10.0, 12.0, 12.0, 12.0);
            }
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use niruaudio::gui::canvas::Fonts;
    use tiny_skia::Pixmap;

    #[test]
    fn every_icon_draws_something_inside_its_box() {
        let mut fonts = Fonts::new();
        for name in ALL {
            let mut pm = Pixmap::new(24, 24).unwrap();
            {
                let mut c = Canvas::new(&mut pm, 1.0, &mut fonts);
                assert!(
                    draw(
                        &mut c,
                        name,
                        R::new(4.0, 4.0, 16.0, 16.0),
                        16.0,
                        Rgb::WHITE,
                        1.4
                    ),
                    "{name}"
                );
            }
            let ink = pm.pixels().iter().filter(|p| p.alpha() > 40).count();
            assert!(ink > 8, "{name}: {ink}");
            // Nothing far outside the 16 px box.
            for (i, px) in pm.pixels().iter().enumerate() {
                let (x, y) = (i % 24, i / 24);
                if !(2..22).contains(&x) || !(2..22).contains(&y) {
                    assert!(px.alpha() < 60, "{name} at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn every_pixel_icon_has_a_line_icon() {
        let names: Vec<&str> = ALL.to_vec();
        for rows in [icons::PLAY, icons::LOCK, icons::FX, icons::DB, icons::STEP] {
            let n = name_of(rows).unwrap();
            assert!(names.contains(&n));
        }
        assert_eq!(name_of(&["#"]), None);
    }
}
