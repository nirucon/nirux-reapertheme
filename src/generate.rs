//! Building a theme: the pictures, the colour file and the layout, in one
//! `.ReaperThemeZip`.
use crate::colors;
use crate::draw;
use crate::fonts;
use crate::local::{self, Source};
use crate::palette::Pal;
use crate::template::{self, Frame, Template};
use niruaudio::gui::canvas::Fonts;
use niruaudio::gui::theme::Rgb;
use std::collections::HashMap;

static RTCONFIG: &str = include_str!("../assets/rtconfig.txt");
static IMAGES: &str = include_str!("../assets/images.txt");

/// Which layout to build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// The Reapertips layout when it is installed, else the NIRUX one.
    Auto,
    Reapertips,
    Nirux,
}

impl Layout {
    pub fn parse(s: &str) -> Result<Layout, String> {
        match s {
            "auto" => Ok(Layout::Auto),
            "reapertips" => Ok(Layout::Reapertips),
            "nirux" | "fallback" => Ok(Layout::Nirux),
            _ => Err(format!(
                "unknown layout {s:?}; use auto, reapertips or nirux"
            )),
        }
    }
}

/// The two versions of the theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// The plugins' amber LED meters.
    Standard,
    /// The same theme with the track and mixer meters as backlit VU faces.
    Vintage,
}

impl Variant {
    pub const ALL: [Variant; 2] = [Variant::Standard, Variant::Vintage];

    /// "standard", "vintage" or "all".
    pub fn parse(s: &str) -> Result<Vec<Variant>, String> {
        match s {
            "standard" | "modern" => Ok(vec![Variant::Standard]),
            "vintage" => Ok(vec![Variant::Vintage]),
            "all" | "both" => Ok(Variant::ALL.to_vec()),
            _ => Err(format!(
                "unknown variant {s:?}; use standard, vintage or all"
            )),
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Variant::Standard => "standard",
            Variant::Vintage => "vintage",
        }
    }

    /// The palette for this variant.
    pub fn apply(self, p: &Pal) -> Pal {
        match self {
            Variant::Standard => p.clone(),
            Variant::Vintage => p.clone().vintage(),
        }
    }
}

/// A built theme, ready to be zipped.
pub struct Theme {
    /// "NIRUX (Noir)"
    pub name: String,
    /// The image folder inside the archive.
    pub folder: String,
    /// "nirux" or "reapertips"
    pub layout: &'static str,
    pub files: Vec<(String, Vec<u8>)>,
    pub images: usize,
}

impl Theme {
    pub fn zip(&self) -> Vec<u8> {
        crate::zip::write(&self.files)
    }

    pub fn file_name(&self) -> String {
        format!("{}.ReaperThemeZip", self.name)
    }
}

/// The theme's name and folder for a palette: "NIRUX", "NIRUX Vintage",
/// "NIRUX (Noir)", "NIRUX Vintage (Noir)".
pub fn names(p: &Pal) -> (String, String) {
    let (name, folder) = if p.vintage {
        ("NIRUX Vintage", "NIRUX_Vintage")
    } else {
        ("NIRUX", "NIRUX")
    };
    if p.slug == "current" {
        (name.into(), folder.into())
    } else {
        let label = crate::palette::THEMES
            .iter()
            .find(|(s, _)| *s == p.slug)
            .map(|(_, l)| l.to_string())
            .unwrap_or_else(|| p.label.trim_start_matches("Niru ").to_string());
        (
            format!("{name} ({label})"),
            format!("{folder}_{}", p.slug.replace('-', "_")),
        )
    }
}

/// The colours of the meter scale text in the Vintage variant: ink on the
/// cream face, cream on the ink of the level.
fn vintage_scale(p: &Pal, lit: bool, alpha: u32) -> String {
    let c = if lit { p.k.vu_top } else { p.k.ink };
    format!("{} {} {} {alpha} 0 0 0 0", c.0, c.1, c.2)
}

/// Rewrite the meter scale colours of a layout for the Vintage variant.
/// Only plain 8-number lists that show text (alpha above 0) and are grey
/// are changed; red record-arm colours and hidden scales stay.
pub fn vintage_meters(text: &str, p: &Pal) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let code = line.split(';').next().unwrap_or("");
        let unlit = code.contains("meter.scale.color.unlit");
        let lit = code.contains("meter.scale.color.lit");
        if !(unlit || lit) {
            out.push_str(line);
            continue;
        }
        let mut rest = line;
        let mut new = String::new();
        while let Some(i) = rest.find('[') {
            new.push_str(&rest[..i]);
            let Some(j) = rest[i..].find(']') else {
                break;
            };
            let inner = &rest[i + 1..i + j];
            let nums: Option<Vec<u32>> = inner.split_whitespace().map(|v| v.parse().ok()).collect();
            let grey = nums.as_ref().is_some_and(|n| {
                n.len() == 8 && n[3] > 0 && n[0].abs_diff(n[1]) < 12 && n[1].abs_diff(n[2]) < 12
            });
            new.push('[');
            if grey {
                let a = nums.unwrap()[3].max(150);
                new.push_str(&vintage_scale(p, lit, a));
            } else {
                new.push_str(inner);
            }
            new.push(']');
            rest = &rest[i + j + 1..];
        }
        new.push_str(rest);
        out.push_str(&new);
    }
    out
}

fn rgb3(c: Rgb) -> String {
    format!("{} {} {}", c.0, c.1, c.2)
}

fn argb(c: Rgb, a: u8) -> String {
    format!("{a:02X}{:02X}{:02X}{:02X}", c.0, c.1, c.2)
}

/// The fallback layout with the palette's colours.
pub fn rtconfig(p: &Pal) -> String {
    let text = rtconfig_tokens(p);
    if p.vintage {
        vintage_meters(&text, p)
    } else {
        text
    }
}

fn rtconfig_tokens(p: &Pal) -> String {
    let k = &p.k;
    let seltext = if p.light { Rgb(20, 18, 16) } else { Rgb::WHITE };
    RTCONFIG
        .replace("{ACCENT}", &rgb3(k.accent))
        .replace("{LABEL}", &rgb3(k.label))
        .replace("{TEXT}", &rgb3(k.text))
        .replace("{SELTEXT}", &rgb3(seltext))
        .replace("{LCDON}", &rgb3(k.lcd_on))
        .replace("{LCDBG}", &rgb3(k.lcd_bg))
        .replace("{REC}", &rgb3(p.rec))
        .replace("{COOL}", &rgb3(p.cool))
        .replace("{VALUE}", &rgb3(k.label.mix(k.text, 0.3)))
        .replace("{GRID_A}", &argb(k.label, 0x66))
        .replace(
            "{KNOBFG}",
            &format!(
                "{} {} {}",
                argb(Rgb::BLACK, 0x85),
                argb(k.accent, 0xFF),
                argb(k.knob, 0x00)
            ),
        )
}

/// The `[REAPER]` section: fonts and the image folder.
fn reaper_section(folder: &str, source_fonts: Option<&[(String, String)]>) -> String {
    let mut out = String::from("[REAPER]\n");
    match source_fonts {
        Some(list) => {
            for (k, v) in list {
                let v = fonts::restyle(k, v).unwrap_or_else(|| v.clone());
                out.push_str(&format!("{k}={v}\n"));
            }
        }
        None => {
            for (k, f) in fonts::fonts() {
                out.push_str(&format!("{k}={}\n", f.encode()));
            }
        }
    }
    out.push_str(&format!("ui_img={folder}\n"));
    out
}

/// A note in the archive for `status`.
fn info(p: &Pal, layout: &str) -> Vec<u8> {
    format!(
        "made by nirux-reapertheme {}\nversion={}\nlayout={layout}\ntheme={}\nvariant={}\nsource={}\n",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_VERSION"),
        p.label,
        if p.vintage { "vintage" } else { "standard" },
        p.source
    )
    .into_bytes()
}

fn encode(pm: &tiny_skia::Pixmap) -> Vec<u8> {
    pm.encode_png().expect("png encoding")
}

/// The fallback image list, without what REAPER draws better itself.
pub fn fallback_templates() -> Vec<Template> {
    let mut list = template::parse_table(IMAGES).expect("assets/images.txt");
    list.retain(|t| !draw::fallback_skips(&t.name()));
    // Plugin knobs for volume, pan and width (REAPER takes a knob stack
    // over its own pointer when there is one).
    for (dir, size) in [("", 20u32), ("150/", 30), ("200/", 40)] {
        for name in [
            "tcp_vol_knob_stack",
            "tcp_pan_knob_stack",
            "tcp_wid_knob_stack",
        ] {
            list.push(Template {
                path: format!("{dir}{name}"),
                w: size,
                h: size * 61,
                frame: None,
            });
        }
    }
    list
}

/// Draw a list of templates into archive files under `folder`.
fn draw_all(
    p: &Pal,
    folder: &str,
    list: &[Template],
    sources: Option<&HashMap<String, tiny_skia::Pixmap>>,
) -> Vec<(String, Vec<u8>)> {
    let sizes: HashMap<String, (u32, u32)> = list
        .iter()
        .map(|t| (t.path.to_ascii_lowercase(), (t.w, t.h)))
        .collect();
    let mut fonts_cache = Fonts::new();
    let mut out = Vec::with_capacity(list.len());
    for t in list {
        let dir = match t.path.rfind('/') {
            Some(i) => &t.path[..=i],
            None => "",
        };
        let sibling = |name: &str| -> Option<(u32, u32)> {
            sizes
                .get(&format!("{dir}{name}").to_ascii_lowercase())
                .copied()
        };
        let src = sources.and_then(|m| m.get(&t.path));
        let pm = draw::render(t, p, &mut fonts_cache, src, &sibling);
        out.push((format!("{folder}/{}.png", t.path), encode(&pm)));
    }
    out
}

/// The theme with the NIRUX layout.
pub fn build_nirux(p: &Pal) -> Theme {
    let (name, folder) = names(p);
    let list = fallback_templates();
    let mut files = vec![(
        format!("{name}.ReaperTheme"),
        format!(
            "{}\n{}",
            colors::color_section(p, &[]),
            reaper_section(&folder, None)
        )
        .into_bytes(),
    )];
    files.push((format!("{folder}/rtconfig.txt"), rtconfig(p).into_bytes()));
    files.push((format!("{folder}/nirux-reapertheme.txt"), info(p, "nirux")));
    let images = draw_all(p, &folder, &list, None);
    let n = images.len();
    files.extend(images);
    Theme {
        name,
        folder,
        layout: "nirux",
        files,
        images: n,
    }
}

/// The theme with the layout of an installed Reapertips theme, built on
/// this computer from that theme's own layout and picture list.
pub fn build_local(p: &Pal, src: &Source) -> Result<Theme, String> {
    let (name, folder) = names(p);
    let mut list = Vec::new();
    let mut pictures = HashMap::new();
    for (path, bytes) in &src.images {
        let pm = tiny_skia::Pixmap::decode_png(bytes).map_err(|e| format!("{}: {e}", path))?;
        let frame = Frame::from_pixmap(&pm);
        list.push(Template {
            path: path.clone(),
            w: pm.width(),
            h: pm.height(),
            frame,
        });
        pictures.insert(path.clone(), pm);
    }
    // The source's colour keys REAPER 7 does not list keep a mapped value.
    let known: std::collections::HashSet<String> =
        colors::keys().into_iter().map(|k| k.name).collect();
    let extra: Vec<(String, i64)> = src
        .colors
        .iter()
        .filter(|(k, _)| !known.contains(k))
        .map(|(k, v)| {
            let v = local::map_value(p, k, *v);
            (k.clone(), v)
        })
        .collect();
    let mut files = vec![(
        format!("{name}.ReaperTheme"),
        format!(
            "{}\n{}",
            colors::color_section(p, &extra),
            reaper_section(&folder, Some(&src.fonts))
        )
        .into_bytes(),
    )];
    files.push((
        format!("{folder}/rtconfig.txt"),
        {
            let text = local::recolor_rtconfig(&src.rtconfig, p);
            if p.vintage {
                vintage_meters(&text, p)
            } else {
                text
            }
        }
        .into_bytes(),
    ));
    files.push((
        format!("{folder}/nirux-reapertheme.txt"),
        info(p, "reapertips"),
    ));
    let images = draw_all(p, &folder, &list, Some(&pictures));
    let n = images.len();
    files.extend(images);
    Ok(Theme {
        name,
        folder,
        layout: "reapertips",
        files,
        images: n,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::Choice;

    #[test]
    fn rtconfig_has_no_tokens_left() {
        let p = Pal::resolve(&Choice::Named("niru-noir".into()));
        let r = rtconfig(&p);
        for line in r.lines().filter(|l| !l.trim_start().starts_with(';')) {
            assert!(!line.contains('{') || line.contains("{0}"), "{line}");
        }
    }

    #[test]
    fn names_per_theme() {
        let p = Pal::resolve(&Choice::Named("niru-carl-larsson".into()));
        assert_eq!(names(&p).0, "NIRUX (Carl Larsson)");
        assert_eq!(names(&p).1, "NIRUX_carl_larsson");
        let v = Variant::Vintage.apply(&p);
        assert_eq!(names(&v).0, "NIRUX Vintage (Carl Larsson)");
        assert_eq!(names(&v).1, "NIRUX_Vintage_carl_larsson");
        let c = Variant::Vintage.apply(&Pal::resolve(&Choice::Current));
        assert_eq!(names(&c), ("NIRUX Vintage".into(), "NIRUX_Vintage".into()));
    }

    #[test]
    fn variants_parse() {
        assert_eq!(Variant::parse("all").unwrap(), Variant::ALL.to_vec());
        assert_eq!(Variant::parse("vintage").unwrap(), vec![Variant::Vintage]);
        assert!(Variant::parse("retro").is_err());
    }

    #[test]
    fn vintage_meters_change_only_grey_scale_text() {
        let p = Variant::Vintage.apply(&Pal::resolve(&Choice::Named("niru-noir".into())));
        let src = "  set tcp.meter.scale.color.unlit.top ?recarm [255 64 0 255 0 0 0 0] [255 255 255 60 0 0 0 0]\n  set tcp.meter.scale.color.lit.top ?hide{0} [0 0 0 0 0 0 0 0] [0 0 0 170 0 0 0 0]\n  set tcp.label.color [200 200 200]\n";
        let out = vintage_meters(src, &p);
        let l: Vec<&str> = out.lines().collect();
        assert!(l[0].contains("[255 64 0 255 0 0 0 0]"));
        assert!(!l[0].contains("[255 255 255 60 0 0 0 0]"));
        assert!(l[1].contains("[0 0 0 0 0 0 0 0]"));
        assert!(!l[1].contains("[0 0 0 170 0 0 0 0]"));
        assert_eq!(l[2], "  set tcp.label.color [200 200 200]");
        // The fallback layout differs between the two variants only in
        // the meter scale colours.
        let std = rtconfig(&Pal::resolve(&Choice::Named("niru-noir".into())));
        let vin = rtconfig(&p);
        for (a, b) in std.lines().zip(vin.lines()) {
            if a != b {
                assert!(a.contains("meter.scale.color"), "{a}");
            }
        }
    }
}
