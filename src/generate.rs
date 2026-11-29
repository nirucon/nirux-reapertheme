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

/// The theme's name and folder for a palette.
pub fn names(p: &Pal) -> (String, String) {
    if p.slug == "current" {
        ("NIRUX".into(), "NIRUX".into())
    } else {
        let label = crate::palette::THEMES
            .iter()
            .find(|(s, _)| *s == p.slug)
            .map(|(_, l)| l.to_string())
            .unwrap_or_else(|| p.label.trim_start_matches("Niru ").to_string());
        (
            format!("NIRUX ({label})"),
            format!("NIRUX_{}", p.slug.replace('-', "_")),
        )
    }
}

fn rgb3(c: Rgb) -> String {
    format!("{} {} {}", c.0, c.1, c.2)
}

fn argb(c: Rgb, a: u8) -> String {
    format!("{a:02X}{:02X}{:02X}{:02X}", c.0, c.1, c.2)
}

/// The fallback layout with the palette's colours.
pub fn rtconfig(p: &Pal) -> String {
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
        "made by nirux-reapertheme {}\nversion={}\nlayout={layout}\ntheme={}\nsource={}\n",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_VERSION"),
        p.label,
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
        local::recolor_rtconfig(&src.rtconfig, p).into_bytes(),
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
    }
}
