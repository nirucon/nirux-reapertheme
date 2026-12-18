//! Building a theme: the pictures, the colour file and the layout, in one
//! `.ReaperThemeZip`.
use crate::colors;
use crate::draw;
use crate::fonts;
use crate::local::{self, Source};
use crate::palette::Pal;
use crate::template::{self, Frame, Template};
use niruaudio::gui::canvas::Fonts;
use niruaudio::gui::cheeks::Wood;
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

/// The versions of the theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// The plugins' look with their amber LED meters.
    Standard,
    /// The same theme with the track and mixer meters as backlit VU faces.
    Vintage,
    /// NIRUX Studio: flat, matte and modern, in the NIRUX colours.
    Studio,
    /// NIRUX Studio Wood: Studio with sparse wood like the plugins' cheeks.
    StudioWood,
}

impl Variant {
    pub const ALL: [Variant; 4] = [
        Variant::Standard,
        Variant::Vintage,
        Variant::Studio,
        Variant::StudioWood,
    ];

    /// "standard", "vintage", "studio", "studio-wood" or "all".
    pub fn parse(s: &str) -> Result<Vec<Variant>, String> {
        match s {
            "standard" => Ok(vec![Variant::Standard]),
            "vintage" => Ok(vec![Variant::Vintage]),
            "studio" => Ok(vec![Variant::Studio]),
            "studio-wood" | "studio_wood" | "wood" => Ok(vec![Variant::StudioWood]),
            "all" => Ok(Variant::ALL.to_vec()),
            _ => Err(format!(
                "unknown variant {s:?}; use standard, vintage, studio, studio-wood or all"
            )),
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Variant::Standard => "standard",
            Variant::Vintage => "vintage",
            Variant::Studio => "studio",
            Variant::StudioWood => "studio-wood",
        }
    }

    /// The variant a palette was made for.
    pub fn of(p: &Pal) -> Variant {
        if p.studio_wood {
            Variant::StudioWood
        } else if p.studio {
            Variant::Studio
        } else if p.vintage {
            Variant::Vintage
        } else {
            Variant::Standard
        }
    }

    /// The theme name without the NIRUX theme: "NIRUX", "NIRUX Vintage",
    /// "NIRUX Studio", "NIRUX Studio Wood".
    pub fn theme_name(self) -> &'static str {
        match self {
            Variant::Standard => "NIRUX",
            Variant::Vintage => "NIRUX Vintage",
            Variant::Studio => "NIRUX Studio",
            Variant::StudioWood => "NIRUX Studio Wood",
        }
    }

    /// The palette for this variant. Studio Wood takes the wood of the
    /// shared NIRUX AUDIO setting (see `apply_wood`).
    pub fn apply(self, p: &Pal) -> Pal {
        self.apply_wood(p, None)
    }

    /// The palette for this variant, Studio Wood with `wood` when it is
    /// given (Some(None) is "off"), else with the shared setting.
    pub fn apply_wood(self, p: &Pal, wood: Option<Option<Wood>>) -> Pal {
        match self {
            Variant::Standard => p.clone(),
            Variant::Vintage => p.clone().vintage(),
            Variant::Studio => p.clone().studio(),
            Variant::StudioWood => p
                .clone()
                .studio_wood(wood.unwrap_or_else(draw::wood::setting)),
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
/// "NIRUX Studio", "NIRUX (Noir)", "NIRUX Studio (Noir)".
pub fn names(p: &Pal) -> (String, String) {
    let name = Variant::of(p).theme_name();
    let folder = name.replace(' ', "_");
    let folder = folder.as_str();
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
    recolor_scales(text, grey, |lit, a| vintage_scale(p, lit, a.max(150)))
}

/// A grey colour list (the plain scale colours of a layout).
fn grey(n: &[u32]) -> bool {
    n[0].abs_diff(n[1]) < 12 && n[1].abs_diff(n[2]) < 12
}

/// The meter scale colours for NIRUX Studio: REAPER draws the unlit part
/// of its gradient meters dark in every theme, so the scale over it is a
/// light grey (a light theme's dark label would vanish there); over the
/// lit part it stays dark.
pub fn studio_meters(text: &str, p: &Pal) -> String {
    // Every visible scale colour but the record arm red.
    let rec = [p.rec.0 as u32, p.rec.1 as u32, p.rec.2 as u32];
    let plain = move |n: &[u32]| n[..3] != rec;
    recolor_scales(text, plain, |lit, a| {
        if lit {
            format!("0 0 0 {a} 0 0 0 0")
        } else {
            format!("222 222 218 {} 0 0 0 0", a.max(150))
        }
    })
}

/// Change the colour lists of the meter scale lines that `pick` chooses
/// with `f(lit, alpha)`. Only plain 8-number lists that show text (alpha
/// above 0) are looked at; hidden scales stay.
fn recolor_scales(
    text: &str,
    pick: impl Fn(&[u32]) -> bool,
    f: impl Fn(bool, u32) -> String,
) -> String {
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
            let chosen = nums
                .as_ref()
                .is_some_and(|n| n.len() == 8 && n[3] > 0 && pick(n));
            new.push('[');
            if chosen {
                new.push_str(&f(lit, nums.unwrap()[3]));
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
    } else if has_wood(p) {
        wood_layout(&studio_layout(&text, p))
    } else if p.studio {
        studio_layout(&text, p)
    } else {
        text
    }
}

/// Studio Wood's changes to the NIRUX layout: room for the cheeks. The
/// transport keeps a cheek's width free at both ends (what sits at the
/// left moves right, what sits at the right moves left, what is centred
/// stays) and the master strip is two cheeks wider with everything on it
/// moved in by one.
pub fn wood_layout(text: &str) -> String {
    let ct = draw::wood::TRANSPORT;
    let cm = draw::wood::MASTER;
    let mut out = String::with_capacity(text.len());
    let mut mac = String::new();
    for line in text.split_inclusive('\n') {
        let code = line.trim_start();
        if let Some(m) = code.strip_prefix("macro ") {
            mac = m.split_whitespace().next().unwrap_or("").to_string();
        } else if code.starts_with("endmacro") {
            mac.clear();
        }
        let new = match mac.as_str() {
            "nxTrans" => shift_line(line, "trans.", |name, n| {
                if name.ends_with(".size") {
                    return false;
                }
                let (l, r) = if n.len() >= 8 {
                    (n[4], n[6])
                } else {
                    (0.0, 0.0)
                };
                let x = n[0] + ct * (1.0 - 2.0 * l);
                let right = n[0] + n[2] + ct * (1.0 - 2.0 * r);
                n[0] = x;
                n[2] = right - x;
                true
            }),
            "nxMasterMcp" => shift_line(line, "master.mcp.", |name, n| {
                if name == "master.mcp.size" {
                    n[0] += 2.0 * cm;
                    if n.len() >= 3 {
                        n[2] += 2.0 * cm;
                    }
                } else {
                    n[0] += cm;
                }
                true
            }),
            _ => None,
        };
        out.push_str(new.as_deref().unwrap_or(line));
    }
    out
}

/// A `set NAME * nx_k [x y w h ...]` line of an element under `prefix`
/// with its numbers changed by `f` (false: leave the line). Margins,
/// fonts, colours and the like are never changed.
fn shift_line(line: &str, prefix: &str, f: impl Fn(&str, &mut Vec<f32>) -> bool) -> Option<String> {
    let code = line.trim_start();
    let rest = code.strip_prefix("set ")?;
    let (name, rest) = rest.split_once(' ')?;
    if !name.starts_with(prefix) || name.contains(".margin") || name.contains(".size.") {
        return None;
    }
    let rest = rest.trim_start().strip_prefix("* nx_k [")?;
    let (inner, tail) = rest.split_once(']')?;
    let mut n: Vec<f32> = inner
        .split_whitespace()
        .map(|v| v.parse().ok())
        .collect::<Option<_>>()?;
    if n.len() != 4 && n.len() != 8 && !name.ends_with(".size") {
        return None;
    }
    if !f(name, &mut n) {
        return None;
    }
    let indent = &line[..line.len() - code.len()];
    let nums: Vec<String> = n.iter().map(|v| format!("{v}")).collect();
    Some(format!(
        "{indent}set {name} * nx_k [{}]{tail}",
        nums.join(" ")
    ))
}

/// NIRUX Studio's changes to a layout: the same placement, a fine one
/// pixel peak line on the track and mixer meters, and meter scales that
/// read over REAPER's gradient meters.
pub fn studio_layout(text: &str, p: &Pal) -> String {
    studio_meters(
        &text
            .replace("\ntcp_vupeakwidth 2\n", "\ntcp_vupeakwidth 1\n")
            .replace("\nmcp_vupeakheight 2\n", "\nmcp_vupeakheight 1\n"),
        p,
    )
}

fn rtconfig_tokens(p: &Pal) -> String {
    let k = &p.k;
    let seltext = if p.light { Rgb(20, 18, 16) } else { Rgb::WHITE };
    // Studio has no LCD: its read-outs are plain text on a flat field.
    let (lcd_on, lcd_bg) = if p.studio {
        (k.text, p.edit_bg)
    } else {
        (k.lcd_on, k.lcd_bg)
    };
    RTCONFIG
        .replace("{ACCENT}", &rgb3(k.accent))
        .replace("{LABEL}", &rgb3(k.label))
        .replace("{TEXT}", &rgb3(k.text))
        .replace("{SELTEXT}", &rgb3(seltext))
        .replace("{LCDON}", &rgb3(lcd_on))
        .replace("{LCDBG}", &rgb3(lcd_bg))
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
        "made by nirux-reapertheme {}\nversion={}\nlayout={layout}\ntheme={}\nvariant={}\nsource={}\n{}",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_VERSION"),
        p.label,
        Variant::of(p).slug(),
        p.source,
        if p.studio_wood {
            format!("wood={}\n", draw::wood::word(p.wood))
        } else {
            String::new()
        }
    )
    .into_bytes()
}

fn encode(pm: &tiny_skia::Pixmap) -> Vec<u8> {
    pm.encode_png().expect("png encoding")
}

/// The fallback image list for a palette: NIRUX Studio keeps the track
/// colour stripe unstretched and leaves the meters to REAPER.
pub fn fallback_templates_for(p: &Pal) -> Vec<Template> {
    let mut list = fallback_templates();
    if p.studio {
        draw::studio::adapt_templates(&mut list);
    }
    if has_wood(p) {
        draw::wood::adapt_templates(&mut list, &["", "150/", "200/"], false);
    }
    list
}

/// Whether a palette draws wood (Studio Wood with walnut or ebony).
pub fn has_wood(p: &Pal) -> bool {
    p.studio_wood && p.wood.is_some()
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
    let list = fallback_templates_for(p);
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
    let p = &Pal {
        local_layout: true,
        ..p.clone()
    };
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
    if p.studio {
        list.retain(|t| !draw::studio::skips(&t.name()));
    }
    if has_wood(p) {
        // Wood only where the layout's own pictures are; its scaled
        // pictures are filled in only beside ones it has.
        let has = |d: &str| list.iter().any(|t| t.path.starts_with(d));
        let scales: Vec<&str> = ["150/", "200/"].into_iter().filter(|d| has(d)).collect();
        draw::wood::adapt_templates(&mut list, &scales, true);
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
            } else if p.studio {
                studio_layout(&text, p)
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
        assert_eq!(Variant::ALL.len(), 4);
        assert_eq!(
            Variant::parse("studio-wood").unwrap(),
            vec![Variant::StudioWood]
        );
        assert_eq!(Variant::parse("vintage").unwrap(), vec![Variant::Vintage]);
        assert_eq!(Variant::parse("studio").unwrap(), vec![Variant::Studio]);
        assert!(Variant::parse("retro").is_err());
        for v in Variant::ALL {
            let p = v.apply(&Pal::resolve(&Choice::Named("niru-noir".into())));
            assert_eq!(Variant::of(&p), v);
        }
    }

    #[test]
    fn studio_names_and_layout() {
        let p = Variant::Studio.apply(&Pal::resolve(&Choice::Named("niru-nord".into())));
        assert_eq!(names(&p).0, "NIRUX Studio (Nord)");
        assert_eq!(names(&p).1, "NIRUX_Studio_nord");
        let c = Variant::Studio.apply(&Pal::resolve(&Choice::Current));
        assert_eq!(names(&c), ("NIRUX Studio".into(), "NIRUX_Studio".into()));
        let r = rtconfig(&p);
        for line in r.lines().filter(|l| !l.trim_start().starts_with(';')) {
            assert!(!line.contains('{') || line.contains("{0}"), "{line}");
        }
        // The unlit meter scale is light (over REAPER's dark unlit
        // gradient) in a light theme too; record arm red stays.
        let light =
            Variant::Studio.apply(&Pal::resolve(&Choice::Named("niru-carl-larsson".into())));
        let r = rtconfig(&light);
        let unlit = r
            .lines()
            .find(|l| l.contains("mcp.meter.scale.color.unlit.top"))
            .unwrap();
        assert!(unlit.contains("[222 222 218 "), "{unlit}");
        assert!(unlit.contains(&format!(
            "[{} {} {} 255",
            light.rec.0, light.rec.1, light.rec.2
        )));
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
