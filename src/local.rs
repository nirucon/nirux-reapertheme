//! The local layout: an installed Reapertips theme is read on this
//! computer and its layout and picture list are used for the NIRUX theme.
//! Nothing of it is part of this program or its repository; the result is
//! written into the user's own REAPER folder for personal use.
use crate::draw::remap;
use crate::palette::Pal;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// A theme read from disk.
pub struct Source {
    pub path: PathBuf,
    /// The layout text.
    pub rtconfig: String,
    /// Pictures by path inside the image folder, without `.png`.
    pub images: BTreeMap<String, Vec<u8>>,
    /// Colour keys and values of its `.ReaperTheme`.
    pub colors: Vec<(String, i64)>,
    /// Font keys and values.
    pub fonts: Vec<(String, String)>,
}

fn is_reapertips(name: &str) -> bool {
    name.to_ascii_lowercase().contains("reapertips")
}

/// The Reapertips theme in a ColorThemes folder: a `.ReaperThemeZip`, or a
/// `.ReaperTheme` with its image folder next to it.
pub fn find(color_themes: &Path) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(color_themes)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let n = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            is_reapertips(&n)
                && (n.ends_with(".ReaperThemeZip") || n.ends_with(".ReaperTheme") || p.is_dir())
        })
        .collect();
    // A zip first, then a theme file, then a bare folder.
    found.sort_by_key(|p| {
        let n = p.to_string_lossy();
        if n.ends_with(".ReaperThemeZip") {
            0
        } else if n.ends_with(".ReaperTheme") {
            1
        } else {
            2
        }
    });
    found.into_iter().next()
}

/// Colour keys, font keys and the image folder of a theme file.
type Ini = (Vec<(String, i64)>, Vec<(String, String)>, Option<String>);

fn parse_ini(text: &str) -> Ini {
    let mut colors = Vec::new();
    let mut fonts = Vec::new();
    let mut ui_img = None;
    let mut section = String::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(s) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = s.to_ascii_lowercase();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        if section == "color theme" {
            if let Ok(n) = v.trim().parse::<i64>() {
                colors.push((k.trim().to_string(), n));
            }
        } else if section == "reaper" {
            if k.trim() == "ui_img" {
                ui_img = Some(v.trim().to_string());
            } else if k.contains("font") {
                fonts.push((k.trim().to_string(), v.trim().to_string()));
            }
        }
    }
    (colors, fonts, ui_img)
}

/// Read a theme from a zip, a `.ReaperTheme` file or a folder.
pub fn read(path: &Path) -> Result<Source, String> {
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let name = path.to_string_lossy();
    let is_zip = name.ends_with(".ReaperThemeZip")
        || (path.is_file()
            && fs::read(path)
                .map(|d| d.starts_with(b"PK\x03\x04"))
                .unwrap_or(false));
    if is_zip {
        let data = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        files = crate::zip::read(&data)?;
    } else {
        let root = if path.is_dir() {
            path.to_path_buf()
        } else {
            path.parent().unwrap_or(Path::new(".")).to_path_buf()
        };
        if !path.is_dir() {
            let ini = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
            files.insert(
                path.file_name().unwrap().to_string_lossy().into_owned(),
                ini,
            );
        }
        let (_, _, ui) = if path.is_dir() {
            (Vec::new(), Vec::new(), None)
        } else {
            parse_ini(&String::from_utf8_lossy(
                &files.values().next().cloned().unwrap_or_default(),
            ))
        };
        let dir = match ui {
            Some(u) if root.join(&u).is_dir() => root.join(u),
            _ if path.is_dir() => path.to_path_buf(),
            _ => return Err(format!("{}: its image folder is missing", path.display())),
        };
        walk(&dir, &dir, &mut files)?;
    }
    // The theme file and the folder with rtconfig.txt.
    let (ini_name, ini) = files
        .iter()
        .find(|(k, _)| k.ends_with(".ReaperTheme") && !k.contains('/'))
        .map(|(k, v)| (k.clone(), String::from_utf8_lossy(v).into_owned()))
        .unwrap_or_default();
    let (colors, fonts, ui_img) = parse_ini(&ini);
    let rt_key = ui_img
        .as_ref()
        .map(|u| format!("{u}/rtconfig.txt"))
        .filter(|k| files.contains_key(k))
        .or_else(|| {
            files
                .keys()
                .filter(|k| k.ends_with("rtconfig.txt") && !k.contains("!optional"))
                .min_by_key(|k| k.matches('/').count())
                .cloned()
        })
        .ok_or_else(|| format!("{}: no rtconfig.txt (not a WALTER theme)", path.display()))?;
    let prefix = rt_key.trim_end_matches("rtconfig.txt").to_string();
    let rtconfig = String::from_utf8_lossy(&files[&rt_key]).into_owned();
    let images = files
        .iter()
        .filter(|(k, _)| k.starts_with(&prefix) && k.to_ascii_lowercase().ends_with(".png"))
        .filter(|(k, _)| !k.contains("!optional"))
        .map(|(k, v)| (k[prefix.len()..k.len() - 4].to_string(), v.clone()))
        .collect();
    let _ = ini_name;
    Ok(Source {
        path: path.to_path_buf(),
        rtconfig,
        images,
        colors,
        fonts,
    })
}

fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
    for e in fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .flatten()
    {
        let p = e.path();
        if p.is_dir() {
            walk(root, &p, out)?;
        } else if let Ok(rel) = p.strip_prefix(root) {
            let key = format!(
                "{}/{}",
                root.file_name().unwrap_or_default().to_string_lossy(),
                rel.to_string_lossy()
            );
            out.insert(
                key,
                fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?,
            );
        }
    }
    Ok(())
}

/// A colour value of the source mapped to the palette (draw modes kept).
pub fn map_value(p: &Pal, key: &str, v: i64) -> i64 {
    if key.contains("mode") || key.ends_with("dm") {
        return v;
    }
    let u = v as u32;
    let (r, g, b) = (
        (u & 0xff) as u8,
        ((u >> 8) & 0xff) as u8,
        ((u >> 16) & 0xff) as u8,
    );
    let c = remap::color(p, (r, g, b));
    let n = (u & 0xff00_0000) | c.0 as u32 | (c.1 as u32) << 8 | (c.2 as u32) << 16;
    n as i32 as i64
}

/// Recolour the colour literals of a layout: greys in colour settings and
/// colour macros take the palette's text and panel colours, so text the
/// layout draws stays readable on light themes. Coordinates, offsets
/// (negative numbers) and everything else stay as they are.
pub fn recolor_rtconfig(text: &str, p: &Pal) -> String {
    let mut out = String::with_capacity(text.len());
    let mut macro_colors = false;
    for line in text.split_inclusive('\n') {
        let t = line.trim_start().to_ascii_lowercase();
        if t.starts_with("macro ") {
            macro_colors = t.contains("label") || t.contains("col") || t.contains("text");
        } else if t.starts_with("endmacro") {
            macro_colors = false;
        }
        let code = t.split(';').next().unwrap_or("");
        // Lines that choose text by a track colour's brightness keep their
        // light and dark text; every other colour follows the theme.
        let by_track_colour = code.contains("luma") || code.contains("custom_col");
        let colour_line = (macro_colors || code.contains(".color") || code.contains("color "))
            && !by_track_colour;
        if colour_line && !t.starts_with(';') {
            out.push_str(&recolor_line(line, p));
        } else if by_track_colour && !p.light && !t.starts_with(';') {
            // The NIRUX panels lie dark over a track colour: text that
            // the layout darkens on a bright track colour is lightened.
            out.push_str(&lighten_offsets(line));
        } else {
            out.push_str(line);
        }
    }
    out
}

/// `[-150 -150 -150]` offsets that darken text by a track colour become
/// `[150 150 150]`, which lighten it.
fn lighten_offsets(line: &str) -> String {
    let (code, comment) = match line.find(';') {
        Some(i) => (&line[..i], &line[i..]),
        None => (line, ""),
    };
    let mut out = String::new();
    let mut rest = code;
    while let Some(i) = rest.find('[') {
        out.push_str(&rest[..i]);
        let Some(j) = rest[i..].find(']') else {
            out.push_str(&rest[i..]);
            rest = "";
            break;
        };
        let inner = &rest[i + 1..i + j];
        let nums: Option<Vec<i32>> = inner.split_whitespace().map(|v| v.parse().ok()).collect();
        out.push('[');
        match nums {
            Some(n) if n.len() == 3 && n.iter().all(|&v| (-255..0).contains(&v)) => {
                let v: Vec<String> = n.iter().map(|v| (-v).to_string()).collect();
                out.push_str(&v.join(" "));
            }
            _ => out.push_str(inner),
        }
        out.push(']');
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    out.push_str(comment);
    out
}

fn recolor_line(line: &str, p: &Pal) -> String {
    // Split off a comment.
    let (code, comment) = match line.find(';') {
        Some(i) => (&line[..i], &line[i..]),
        None => (line, ""),
    };
    let mut out = String::new();
    let mut rest = code;
    while let Some(i) = rest.find('[') {
        let before = &rest[..i];
        out.push_str(before);
        let Some(j) = rest[i..].find(']') else {
            out.push_str(&rest[i..]);
            rest = "";
            break;
        };
        let inner = &rest[i + 1..i + j];
        out.push('[');
        // The colour a layout gives a selected track is the bright text.
        if before.trim_end().ends_with("?track_selected") && is_rgb_list(inner) {
            let c = selected_text(p);
            out.push_str(&format!("{} {} {}", c.0, c.1, c.2));
            if inner.split_whitespace().count() == 4 {
                out.push(' ');
                out.push_str(inner.split_whitespace().last().unwrap_or("255"));
            }
        } else {
            out.push_str(&recolor_list(inner, p));
        }
        out.push(']');
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    out.push_str(comment);
    out
}

fn is_rgb_list(inner: &str) -> bool {
    let n: Vec<&str> = inner.split_whitespace().collect();
    (n.len() == 3 || n.len() == 4) && n.iter().all(|v| v.parse::<u8>().is_ok())
}

/// Text on a selected track: the brightest text of the theme.
fn selected_text(p: &Pal) -> niruaudio::gui::theme::Rgb {
    if p.light {
        p.k.text.mix(niruaudio::gui::theme::Rgb::BLACK, 0.2)
    } else {
        p.k.text.mix(niruaudio::gui::theme::Rgb::WHITE, 0.35)
    }
}

/// "r g b [a] [r g b [a]]" with plain non-negative numbers: greys and
/// colours are mapped, anything else is returned unchanged.
fn recolor_list(inner: &str, p: &Pal) -> String {
    let parts: Vec<&str> = inner.split_whitespace().collect();
    let nums: Option<Vec<u32>> = parts.iter().map(|s| s.parse::<u32>().ok()).collect();
    let Some(nums) = nums else {
        return inner.to_string();
    };
    if !(nums.len() == 3 || nums.len() == 4 || nums.len() == 8) || nums.iter().any(|&n| n > 255) {
        return inner.to_string();
    }
    let mut out = Vec::new();
    let groups: Vec<&[u32]> = if nums.len() == 8 {
        vec![&nums[..4], &nums[4..]]
    } else {
        vec![&nums[..]]
    };
    for g in groups {
        let c = text_color(p, (g[0] as u8, g[1] as u8, g[2] as u8));
        out.push(format!("{} {} {}", c.0, c.1, c.2));
        if g.len() == 4 {
            out.push(g[3].to_string());
        }
    }
    out.join(" ")
}

/// A colour the layout draws text with: greys become the theme's text or
/// label colour by how much they stand out, colours are mapped like the
/// pictures.
pub fn text_color(p: &Pal, c: (u8, u8, u8)) -> niruaudio::gui::theme::Rgb {
    let rgb = niruaudio::gui::theme::Rgb(c.0, c.1, c.2);
    if rgb.saturation() > 0.35 {
        return remap::color(p, c);
    }
    let k = &p.k;
    let l = rgb.luma();
    if p.light {
        if l >= 0.55 || l < 0.3 {
            k.text
        } else {
            k.label.mix(k.text, 0.5)
        }
    } else if l >= 0.55 {
        k.text
    } else if l >= 0.3 {
        k.label.mix(k.text, 0.3)
    } else {
        k.label.mix(k.text, 0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{Choice, Pal};

    #[test]
    fn colour_literals_only() {
        let p = Pal::resolve(&Choice::Named("niru-carl-larsson".into()));
        let src = "set tcp.label.color [200 200 200]\nset tcp.mute [0 0 20 20]\nmacro trackLabelColor e\n  set e ?x [-150 -150 -150] [240 240 240]\nendmacro\nmacro text_over_custom e\n  set e luma{0}<9 [240 240 240]\nendmacro\n";
        let out = recolor_rtconfig(src, &p);
        let lines: Vec<&str> = out.lines().collect();
        assert_ne!(lines[0], "set tcp.label.color [200 200 200]");
        assert_eq!(lines[1], "set tcp.mute [0 0 20 20]");
        assert!(lines[3].contains("[-150 -150 -150]"));
        assert!(!lines[3].contains("[240 240 240]"));
        assert!(lines[5].contains("[240 240 240]") || lines[6].contains("[240 240 240]"));
        let lum = recolor_rtconfig("set x.color [240 240 240] luma{0}<1 [1 2 3]\n", &p);
        assert_eq!(lum, "set x.color [240 240 240] luma{0}<1 [1 2 3]\n");
    }

    #[test]
    fn selected_track_text_is_bright_in_a_dark_theme() {
        let p = Pal::resolve(&Choice::Named("niru-noir".into()));
        let src = "macro text_over_custom element\n    set element ?trackcolor_valid \\\n        + custom_col luma{0}<swapLuma{0} [240 240 240] [-150 -150 -150] \\\n        ?track_selected [66 67 67] [54 57 57]\nendmacro\nset main_val_color ?track_selected [160 160 160] [115 115 115]\n";
        let out = recolor_rtconfig(src, &p);
        let l: Vec<&str> = out.lines().collect();
        assert!(l[2].contains("[150 150 150]"), "{}", l[2]);
        assert!(!l[3].contains("[66 67 67]"), "{}", l[3]);
        let sel = selected_text(&p);
        assert!(
            l[3].contains(&format!("[{} {} {}]", sel.0, sel.1, sel.2)),
            "{}",
            l[3]
        );
        assert!(sel.luma() > 0.75);
        assert!(l[5].contains(&format!("?track_selected [{} {} {}]", sel.0, sel.1, sel.2)));
    }
}
