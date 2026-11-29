//! Theme fonts. REAPER stores a font as a hex Windows LOGFONT (60 bytes)
//! plus a checksum byte (the sum of the other bytes). On Linux the face
//! name goes to fontconfig, so the faces are ones every NIRUX computer has:
//! Noto Sans (light and regular) for labels and JetBrains Mono for the
//! read-outs.

pub const SANS: &str = "Noto Sans";
pub const MONO: &str = "JetBrains Mono";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Font {
    /// Character height in pixels (stored negative).
    pub height: i32,
    pub weight: i32,
    pub face: String,
    pub mono: bool,
}

impl Font {
    pub fn sans(height: i32, weight: i32) -> Font {
        Font {
            height,
            weight,
            face: SANS.into(),
            mono: false,
        }
    }

    pub fn mono(height: i32, weight: i32) -> Font {
        Font {
            height,
            weight,
            face: MONO.into(),
            mono: true,
        }
    }

    pub fn encode(&self) -> String {
        let mut b = Vec::with_capacity(61);
        b.extend_from_slice(&(-self.height.abs()).to_le_bytes());
        b.extend_from_slice(&0i32.to_le_bytes()); // width
        b.extend_from_slice(&0i32.to_le_bytes()); // escapement
        b.extend_from_slice(&0i32.to_le_bytes()); // orientation
        b.extend_from_slice(&self.weight.to_le_bytes());
        // italic, underline, strike-out, charset, out/clip precision,
        // quality, pitch and family.
        b.extend_from_slice(&[0, 0, 0, 0, 3, 2, 1, if self.mono { 0x31 } else { 0x22 }]);
        let mut face = [0u8; 32];
        for (i, c) in self.face.bytes().take(31).enumerate() {
            face[i] = c;
        }
        b.extend_from_slice(&face);
        let sum = b.iter().fold(0u8, |a, &x| a.wrapping_add(x));
        b.push(sum);
        b.iter().map(|x| format!("{x:02X}")).collect()
    }

    pub fn decode(hex: &str) -> Option<Font> {
        let hex = hex.trim();
        if hex.len() != 122 {
            return None;
        }
        let b: Vec<u8> = (0..61)
            .map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16))
            .collect::<Result<_, _>>()
            .ok()?;
        let i32at = |o: usize| i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
        let face: String = b[28..60]
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| *c as char)
            .collect();
        Some(Font {
            height: i32at(0),
            weight: i32at(16),
            mono: b[27] & 0x0f == 1,
            face,
        })
    }
}

/// The font keys of the theme. `user_font1..5` are the layout fonts at
/// 100 %, 6..10 at 150 % and 11..15 at 200 %, in the order small values,
/// labels, track names, large names, read-outs.
pub fn fonts() -> Vec<(String, Font)> {
    let mut out = vec![
        ("lb_font".to_string(), Font::sans(12, 400)),
        ("lb_font2".to_string(), Font::sans(11, 400)),
        ("tl_font".to_string(), Font::mono(11, 400)),
        ("trans_font".to_string(), Font::mono(13, 400)),
        ("mi_font".to_string(), Font::sans(11, 400)),
        ("user_font0".to_string(), Font::sans(13, 400)),
    ];
    let base: [(i32, i32, bool); 5] = [
        (10, 400, false),
        (11, 400, false),
        (13, 300, false),
        (15, 300, false),
        (11, 400, true),
    ];
    for (set, scale) in [(0usize, 1.0f32), (1, 1.5), (2, 2.0)] {
        for (i, (h, w, mono)) in base.iter().enumerate() {
            let h = (*h as f32 * scale).round() as i32;
            let f = if *mono {
                Font::mono(h, *w)
            } else {
                Font::sans(h, *w)
            };
            out.push((format!("user_font{}", set * 5 + i + 1), f));
        }
    }
    out
}

/// The same fonts in a local layout: the source theme's sizes and weights
/// (so text measures as the layout expects) with the NIRUX faces.
pub fn restyle(key: &str, hex: &str) -> Option<String> {
    let f = Font::decode(hex)?;
    let mono = key == "trans_font" || key == "tl_font";
    let g = if mono {
        Font::mono(f.height.abs(), 400)
    } else {
        Font::sans(
            f.height.abs(),
            if f.weight >= 600 {
                600
            } else {
                f.weight.min(400)
            },
        )
    };
    Some(g.encode())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logfont_round_trip_and_checksum() {
        // REAPER's own encoding of Calibri, -13 px, weight 400.
        let calibri = "F3FFFFFF00000000000000000000000090010000000000000302012243616C69627269000000000000000000000000000000000000000000000000005F";
        let f = Font::decode(calibri).unwrap();
        assert_eq!((f.height, f.weight, f.face.as_str()), (-13, 400, "Calibri"));
        let mut again = Font::sans(13, 400);
        again.face = "Calibri".into();
        assert_eq!(again.encode(), calibri);
        let n = Font::mono(12, 400).encode();
        assert_eq!(Font::decode(&n).unwrap().face, MONO);
    }
}
