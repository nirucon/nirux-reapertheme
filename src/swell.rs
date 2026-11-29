//! Menus, the menu bar and the dialogs of REAPER on Linux are drawn by
//! SWELL, which reads its colours from `libSwell.colortheme` next to
//! `libSwell.so` and then from `libSwell-user.colortheme` in REAPER's
//! resource folder (REAPER 7: it looks there right after its own file, at
//! start). The NIRUX file sets the colours of both theme variants; it is
//! marked with a header line so a file the user wrote is never replaced
//! without a backup.
use crate::palette::Pal;
use niruaudio::gui::theme::Rgb;
use std::fs;
use std::path::{Path, PathBuf};

pub const FILE: &str = "libSwell-user.colortheme";
pub const BACKUP: &str = "libSwell-user.colortheme.nirux-reapertheme.bak";
/// The mark of a file nirux-reapertheme wrote.
pub const MARK: &str = "; made by nirux-reapertheme";

fn hex(c: Rgb) -> String {
    format!("#{:02X}{:02X}{:02X}", c.0, c.1, c.2)
}

/// Text that reads on a fill: near black or near white.
fn on(fill: Rgb) -> Rgb {
    if fill.luma() > 0.55 {
        Rgb(20, 18, 16)
    } else {
        Rgb(250, 248, 244)
    }
}

/// The SWELL colours for a palette, as (key, colour).
pub fn colors(p: &Pal) -> Vec<(&'static str, Rgb)> {
    let k = &p.k;
    let light = p.light;
    let face = if light {
        k.chassis
    } else {
        k.chassis.mix(Rgb::BLACK, 0.12)
    };
    let hi = face.mix(Rgb::WHITE, if light { 0.45 } else { 0.10 });
    let sh = face.mix(Rgb::BLACK, if light { 0.18 } else { 0.35 });
    let dk = face.mix(Rgb::BLACK, if light { 0.45 } else { 0.65 });
    let text = k.text;
    let dim = k.label.mix(face, 0.35);
    let field = if light {
        k.chassis_hi.mix(Rgb::WHITE, 0.4)
    } else {
        k.inset
    };
    let field_off = field.mix(face, 0.5);
    let sel = k.accent;
    let sel_text = on(sel);
    let list_sel = if light {
        k.accent.mix(Rgb::WHITE, 0.25)
    } else {
        k.accent.mix(field, 0.35)
    };
    let list_sel_ia = field.mix(k.label, 0.25);
    let menu = if light {
        k.chassis_hi
    } else {
        k.chassis.mix(Rgb::BLACK, 0.25)
    };
    let button = if light {
        k.chassis_hi
    } else {
        k.chassis_hi.mix(k.chassis, 0.3)
    };
    vec![
        ("_3dface", face),
        ("_3dshadow", sh),
        ("_3dhilight", hi),
        ("_3ddkshadow", dk),
        ("button_bg", button),
        ("button_text", text),
        ("button_text_disabled", dim),
        ("button_shadow", dk),
        ("button_hilight", hi),
        ("checkbox_text", text),
        ("checkbox_text_disabled", dim),
        ("checkbox_fg", k.accent),
        ("checkbox_inter", k.label),
        ("checkbox_bg", field),
        ("scrollbar", k.label),
        ("scrollbar_fg", k.label.mix(face, 0.3)),
        ("scrollbar_bg", field),
        ("edit_cursor", k.accent),
        ("edit_bg", field),
        ("edit_bg_disabled", field_off),
        ("edit_text", text),
        ("edit_text_disabled", dim),
        ("edit_bg_sel", list_sel),
        ("edit_text_sel", on(list_sel)),
        ("edit_hilight", hi),
        ("edit_shadow", sh),
        // Tooltips are the plugins' LCD.
        ("info_bk", if light { Rgb(250, 246, 232) } else { k.lcd_bg }),
        ("info_text", if light { Rgb(40, 34, 28) } else { k.lcd_on }),
        ("menu_bg", menu),
        ("menu_shadow", dk),
        ("menu_hilight", hi),
        ("menu_text", text),
        ("menu_text_disabled", dim),
        ("menu_bg_sel", sel),
        ("menu_text_sel", sel_text),
        ("menu_scroll", k.label),
        ("menu_scroll_arrow", k.label),
        ("menu_submenu_arrow", k.label),
        ("menu_submenu_arrow_sel", sel_text),
        ("menubar_bg", menu),
        ("menubar_text", text),
        ("menubar_text_disabled", dim),
        ("menubar_bg_sel", sel),
        ("menubar_text_sel", sel_text),
        ("menubar_bg_inactive", menu),
        ("menubar_text_inactive", dim),
        ("trackbar_track", field),
        ("trackbar_mark", k.label),
        ("trackbar_knob", k.accent),
        ("progress", k.accent),
        ("label_text", text),
        ("label_text_disabled", dim),
        ("combo_text", text),
        ("combo_text_disabled", dim),
        ("combo_bg", button),
        ("combo_bg2", button),
        ("combo_shadow", dk),
        ("combo_hilight", hi),
        ("combo_arrow", k.label),
        ("combo_arrow_press", k.accent),
        ("listview_bg", field),
        ("listview_bg_sel", list_sel),
        ("listview_text", text),
        ("listview_text_sel", on(list_sel)),
        ("listview_bg_sel_inactive", list_sel_ia),
        ("listview_text_sel_inactive", text),
        ("listview_grid", field.mix(k.label, 0.18)),
        ("listview_hilight", hi),
        ("listview_shadow", dk),
        ("listview_hdr_arrow", k.label),
        ("listview_hdr_shadow", dk),
        ("listview_hdr_hilight", hi),
        ("listview_hdr_bg", face),
        ("listview_hdr_text", k.label.mix(text, 0.4)),
        ("treeview_text", text),
        ("treeview_bg", field),
        ("treeview_bg_sel", list_sel),
        ("treeview_text_sel", on(list_sel)),
        ("treeview_bg_sel_inactive", list_sel_ia),
        ("treeview_text_sel_inactive", text),
        ("treeview_arrow", k.label),
        ("treeview_hilight", hi),
        ("treeview_shadow", dk),
        ("tab_shadow", dk),
        ("tab_hilight", hi),
        ("tab_text", text),
        ("focusrect", k.accent),
        ("group_text", k.label.mix(text, 0.3)),
        ("group_shadow", sh),
        ("group_hilight", hi),
        ("focus_hilight", k.accent),
    ]
}

/// The file text.
pub fn text(p: &Pal) -> String {
    let mut out = format!(
        "{MARK} {} for {} (menus, dialogs and lists in REAPER on Linux).\n\
         ; nirux-reapertheme install rewrites it when the NIRUX theme changes;\n\
         ; REAPER reads it at start. To keep your own colours, delete the first\n\
         ; line: then nirux-reapertheme leaves the file alone.\n",
        env!("CARGO_PKG_VERSION"),
        p.label
    );
    for (k, c) in colors(p) {
        out.push_str(&format!("{k} {}\n", hex(c)));
    }
    out
}

/// True when the file at `path` was written by nirux-reapertheme.
pub fn is_ours(path: &Path) -> bool {
    fs::read_to_string(path)
        .map(|t| t.lines().next().unwrap_or("").starts_with(MARK))
        .unwrap_or(false)
}

/// What `install` did with the file.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Written(PathBuf),
    /// The user's own file was kept as this backup and replaced.
    BackedUp(PathBuf, PathBuf),
    /// The user's own file stays (a backup of an earlier one exists).
    LeftAlone(PathBuf),
}

/// Write the file into a resource folder. A file without the NIRUX mark
/// is backed up once before it is replaced; when that backup already
/// exists, the file is left as it is.
pub fn install(resource: &Path, p: &Pal) -> std::io::Result<Outcome> {
    let path = resource.join(FILE);
    let data = text(p);
    if path.exists() && !is_ours(&path) {
        let backup = resource.join(BACKUP);
        if backup.exists() {
            return Ok(Outcome::LeftAlone(path));
        }
        fs::copy(&path, &backup)?;
        crate::install::write_atomic(&path, data.as_bytes())?;
        return Ok(Outcome::BackedUp(path, backup));
    }
    crate::install::write_atomic(&path, data.as_bytes())?;
    Ok(Outcome::Written(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::Choice;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("nxsw-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn keys_are_swell_keys_and_readable() {
        for t in ["noir", "nord", "satie", "carl-larsson"] {
            let p = Pal::resolve(&Choice::parse(t).unwrap());
            let c: std::collections::HashMap<_, _> = colors(&p).into_iter().collect();
            let contrast = |a: &str, b: &str| (c[a].luma() - c[b].luma()).abs();
            assert!(contrast("menu_text", "menu_bg") > 0.4, "{t} menu");
            assert!(
                contrast("menu_text_sel", "menu_bg_sel") > 0.4,
                "{t} menu sel"
            );
            assert!(contrast("edit_text", "edit_bg") > 0.4, "{t} edit");
            assert!(contrast("listview_text", "listview_bg") > 0.4, "{t} list");
            assert!(contrast("button_text", "button_bg") > 0.35, "{t} button");
            assert!(contrast("info_text", "info_bk") > 0.4, "{t} tooltip");
        }
        let s = text(&Pal::resolve(&Choice::parse("noir").unwrap()));
        assert!(s.starts_with(MARK));
        for l in s.lines().filter(|l| !l.starts_with(';')) {
            let (k, v) = l.split_once(' ').unwrap();
            assert!(k
                .chars()
                .all(|c| c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit()));
            assert!(v.starts_with('#') && v.len() == 7, "{l}");
        }
    }

    #[test]
    fn a_users_file_is_backed_up_once_and_then_left_alone() {
        let d = tmp("own");
        let p = Pal::resolve(&Choice::parse("noir").unwrap());
        fs::write(d.join(FILE), "menu_bg #123456\n").unwrap();
        let r = install(&d, &p).unwrap();
        assert!(matches!(r, Outcome::BackedUp(..)));
        assert_eq!(
            fs::read_to_string(d.join(BACKUP)).unwrap(),
            "menu_bg #123456\n"
        );
        assert!(is_ours(&d.join(FILE)));
        // Ours is replaced freely.
        assert!(matches!(install(&d, &p).unwrap(), Outcome::Written(_)));
        // A new own file while a backup exists stays.
        fs::write(d.join(FILE), "menu_bg #654321\n").unwrap();
        assert!(matches!(install(&d, &p).unwrap(), Outcome::LeftAlone(_)));
        assert_eq!(
            fs::read_to_string(d.join(FILE)).unwrap(),
            "menu_bg #654321\n"
        );
        assert_eq!(
            fs::read_to_string(d.join(BACKUP)).unwrap(),
            "menu_bg #123456\n"
        );
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_new_file_is_written() {
        let d = tmp("new");
        let p = Pal::resolve(&Choice::parse("carl-larsson").unwrap());
        assert!(matches!(install(&d, &p).unwrap(), Outcome::Written(_)));
        assert!(is_ours(&d.join(FILE)));
        assert!(!d.join(BACKUP).exists());
        fs::remove_dir_all(&d).unwrap();
    }
}
