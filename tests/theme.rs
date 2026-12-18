//! Whole-theme tests: the fallback theme, the local layout from a
//! synthetic Reapertips-like theme, palette resolution and installing.
use nirux_reapertheme::colors;
use nirux_reapertheme::generate::{self, build_local, build_nirux, fallback_templates, Variant};
use nirux_reapertheme::install;
use nirux_reapertheme::local;
use nirux_reapertheme::palette::{Choice, Pal};
use nirux_reapertheme::template::{Frame, Mark};
use nirux_reapertheme::zip;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use tiny_skia::{Color, Pixmap};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("nxrt-it-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn noir() -> Pal {
    Pal::resolve(&Choice::Named("niru-noir".into()))
}

fn ini_value(ini: &str, key: &str) -> Option<String> {
    ini.lines()
        .find_map(|l| l.strip_prefix(&format!("{key}=")))
        .map(str::to_string)
}

#[test]
fn fallback_archive_structure() {
    let t = build_nirux(&noir());
    let files = zip::read(&t.zip()).unwrap();
    let ini = String::from_utf8(files["NIRUX (Noir).ReaperTheme"].clone()).unwrap();
    assert_eq!(ini_value(&ini, "ui_img").as_deref(), Some("NIRUX_noir"));
    assert!(files.contains_key("NIRUX_noir/rtconfig.txt"));
    // Everything else is in the image folder, and every picture decodes.
    for (k, v) in &files {
        if k.ends_with(".ReaperTheme") {
            assert!(!k.contains('/'));
            continue;
        }
        assert!(k.starts_with("NIRUX_noir/"), "{k}");
        if k.ends_with(".png") {
            Pixmap::decode_png(v).unwrap_or_else(|e| panic!("{k}: {e}"));
        }
    }
    assert_eq!(
        t.images,
        files.keys().filter(|k| k.ends_with(".png")).count()
    );
    // Every REAPER 7 colour key is set.
    for k in colors::keys() {
        assert!(ini_value(&ini, &k.name).is_some(), "missing {}", k.name);
    }
    for key in [
        "lb_font",
        "tl_font",
        "trans_font",
        "user_font1",
        "user_font15",
    ] {
        assert!(ini_value(&ini, key).is_some(), "missing {key}");
    }
}

#[test]
fn the_vintage_variant_is_its_own_theme_with_vu_meters() {
    let std_t = build_nirux(&noir());
    let vin = build_nirux(&Variant::Vintage.apply(&noir()));
    assert_eq!(vin.name, "NIRUX Vintage (Noir)");
    assert_eq!(vin.file_name(), "NIRUX Vintage (Noir).ReaperThemeZip");
    let a = zip::read(&std_t.zip()).unwrap();
    let b = zip::read(&vin.zip()).unwrap();
    let ini = String::from_utf8(b["NIRUX Vintage (Noir).ReaperTheme"].clone()).unwrap();
    assert_eq!(
        ini_value(&ini, "ui_img").as_deref(),
        Some("NIRUX_Vintage_noir")
    );
    let info = String::from_utf8(b["NIRUX_Vintage_noir/nirux-reapertheme.txt"].clone()).unwrap();
    assert!(info.contains("variant=vintage"));
    // The same pictures, and only the meters differ.
    assert_eq!(a.len(), b.len());
    let mut changed = Vec::new();
    for (k, v) in &a {
        let kb = k
            .replace("NIRUX_noir/", "NIRUX_Vintage_noir/")
            .replace("NIRUX (Noir)", "NIRUX Vintage (Noir)");
        if b[&kb] != *v {
            changed.push(k.clone());
        }
    }
    for k in &changed {
        assert!(
            k.contains("meter") || k.ends_with(".ReaperTheme") || k.ends_with(".txt"),
            "{k} changed"
        );
    }
    assert!(changed.iter().any(|k| k.contains("meter_strip_v")));
    // A cream face behind the level: the unlit part of the strip is light.
    let pm = Pixmap::decode_png(&b["NIRUX_Vintage_noir/meter_strip_v.png"]).unwrap();
    let unlit = pm.pixel(1, pm.height() / 2).unwrap();
    assert!(unlit.red() > 200 && unlit.green() > 170, "{unlit:?}");
}

#[test]
fn the_studio_variant_is_its_own_flat_theme() {
    let st = build_nirux(&Variant::Studio.apply(&noir()));
    assert_eq!(st.name, "NIRUX Studio (Noir)");
    assert_eq!(st.file_name(), "NIRUX Studio (Noir).ReaperThemeZip");
    let b = zip::read(&st.zip()).unwrap();
    let ini = String::from_utf8(b["NIRUX Studio (Noir).ReaperTheme"].clone()).unwrap();
    assert_eq!(
        ini_value(&ini, "ui_img").as_deref(),
        Some("NIRUX_Studio_noir")
    );
    for k in colors::keys() {
        assert!(ini_value(&ini, &k.name).is_some(), "missing {}", k.name);
    }
    // Solid meters: REAPER's gradient, not interlaced, green to red.
    assert_eq!(ini_value(&ini, "col_vudoint").as_deref(), Some("0"));
    let green = colors::bgr(nirux_reapertheme::palette::signal::GREEN).to_string();
    assert_eq!(ini_value(&ini, "col_vubot"), Some(green));
    // REAPER draws the meters: no segment pictures.
    assert!(!b.keys().any(|k| k.contains("meter_strip")));
    let info = String::from_utf8(b["NIRUX_Studio_noir/nirux-reapertheme.txt"].clone()).unwrap();
    assert!(info.contains("variant=studio"));
    let rt = String::from_utf8(b["NIRUX_Studio_noir/rtconfig.txt"].clone()).unwrap();
    assert!(rt.contains("\ntcp_vupeakwidth 1\n") && rt.contains("\nmcp_vupeakheight 1\n"));
    // Pictures differ from the standard theme's (it is a redraw); only
    // empty placeholders are the same.
    let a = zip::read(&build_nirux(&noir()).zip()).unwrap();
    let mut drawn = 0;
    let mut same = Vec::new();
    for (k, v) in a.iter().filter(|(k, _)| k.ends_with(".png")) {
        let pm = Pixmap::decode_png(v).unwrap();
        // Pictures with nothing inside their marker border are placeholders.
        let (w, h) = (pm.width(), pm.height());
        let inside = (1..h.saturating_sub(1))
            .flat_map(|y| (1..w.saturating_sub(1)).map(move |x| (x, y)))
            .any(|(x, y)| pm.pixel(x, y).unwrap().alpha() > 0);
        if !inside {
            continue;
        }
        drawn += 1;
        if b.get(&k.replace("NIRUX_noir/", "NIRUX_Studio_noir/")) == Some(v) {
            same.push(k.clone());
        }
    }
    assert!(same.len() * 20 < drawn, "{same:?}");
    // A light theme builds as well, every picture with its markers.
    let light = Variant::Studio.apply(&Pal::resolve(&Choice::Named("niru-carl-larsson".into())));
    let lt = build_nirux(&light);
    let files = zip::read(&lt.zip()).unwrap();
    for tpl in generate::fallback_templates_for(&light) {
        let key = format!("NIRUX_Studio_carl_larsson/{}.png", tpl.path);
        let pm =
            Pixmap::decode_png(files.get(&key).unwrap_or_else(|| panic!("{key} missing"))).unwrap();
        if let Some(f) = &tpl.frame {
            assert_eq!(Frame::from_pixmap(&pm).as_ref(), Some(f), "{key} markers");
        }
    }
}

#[test]
fn every_fallback_picture_has_its_size_and_markers() {
    let t = build_nirux(&noir());
    let files = zip::read(&t.zip()).unwrap();
    for tpl in fallback_templates() {
        let key = format!("NIRUX_noir/{}.png", tpl.path);
        let pm =
            Pixmap::decode_png(files.get(&key).unwrap_or_else(|| panic!("{key} missing"))).unwrap();
        assert_eq!((pm.width(), pm.height()), (tpl.w, tpl.h), "{key}");
        if let Some(f) = &tpl.frame {
            assert_eq!(Frame::from_pixmap(&pm).as_ref(), Some(f), "{key} markers");
        }
    }
}

/// The element sizes in the layout match the pictures drawn for them.
#[test]
fn layout_elements_fit_their_pictures() {
    let rt = generate::rtconfig(&noir());
    let size_of = |elem: &str| -> (u32, u32) {
        let line = rt
            .lines()
            .find(|l| l.trim_start().starts_with(&format!("set {elem} ")) && l.contains("nx_k"))
            .unwrap_or_else(|| panic!("{elem} not in the layout"));
        let after = &line[line.find("nx_k").unwrap()..];
        let list = &after[after.find('[').unwrap() + 1..after.find(']').unwrap()];
        let n: Vec<u32> = list
            .split_whitespace()
            .map(|v| v.parse().unwrap_or(0))
            .collect();
        (n[2], n[3])
    };
    let table = fallback_templates();
    let state = |name: &str| -> (u32, u32) {
        let t = table.iter().find(|t| t.path == name).unwrap();
        let (_, _, w, h) = t.content();
        let m = t.fixed();
        if name.ends_with("_ol") {
            (w / 3 - m.l - m.r, h - m.t - m.b)
        } else {
            (w / 3, h)
        }
    };
    for (elem, pic) in [
        ("tcp.mute", "track_mute_off_ol"),
        ("tcp.recarm", "track_recarm_off"),
        ("tcp.fx", "track_fx_norm"),
        ("tcp.fxbyp", "track_fxon_h"),
        ("tcp.env", "track_env"),
        ("tcp.recmon", "track_monitor_on_ol"),
        ("tcp.folder", "track_folder_on"),
        ("tcp.foldercomp", "track_fcomp_off"),
        ("mcp.mute", "mcp_mute_off"),
        ("mcp.phase", "mcp_phase_norm"),
        ("trans.play", "transport_play"),
        ("trans.rec", "transport_record"),
        ("trans.stop", "transport_stop"),
    ] {
        assert_eq!(size_of(elem), state(pic), "{elem} and {pic}");
    }
}

fn picture(w: u32, h: u32, frame: bool) -> Vec<u8> {
    let mut pm = Pixmap::new(w, h).unwrap();
    pm.fill(Color::from_rgba8(60, 60, 60, 255));
    if frame {
        let f = Frame {
            top: (0..w)
                .map(|x| if x < 3 { Mark::Pink } else { Mark::None })
                .collect(),
            left: (0..h)
                .map(|y| if y < 2 { Mark::Pink } else { Mark::None })
                .collect(),
            bottom: (0..w)
                .map(|x| if x + 2 >= w { Mark::Yellow } else { Mark::None })
                .collect(),
            right: (0..h)
                .map(|y| if y + 2 >= h { Mark::Pink } else { Mark::None })
                .collect(),
        };
        f.apply(&mut pm);
    }
    pm.encode_png().unwrap()
}

/// A theme shaped like Reapertips (zip, image folder, rtconfig, scaled
/// folders, an optional folder), made up for the test.
fn synthetic_theme(dir: &std::path::Path) -> PathBuf {
    let mut files: Vec<(String, Vec<u8>)> = vec![
        (
            "Tips (Linux).ReaperTheme".into(),
            b"[color theme]\ncol_arrangebg=4342338\ncol_main_resize=3289650\ncol_main_bg=-2144193998\n[REAPER]\nui_img=Tips_unpacked\nlb_font=F5FFFFFF00000000000000000000000090010000000000000302012243616C69627269000000000000000000000000000000000000000000000000005D\n"
                .to_vec(),
        ),
        (
            "Tips_imgs/rtconfig.txt".into(),
            b"version 6.0\nset tcp.label.color [200 200 200]\nset tcp.mute [0 0 21 20]\n".to_vec(),
        ),
        ("Tips_imgs/tcp_bg.png".into(), picture(48, 12, true)),
        ("Tips_imgs/track_mute_on.png".into(), picture(60, 20, false)),
        ("Tips_imgs/toolbar_custom_thing.png".into(), picture(90, 30, false)),
        ("Tips_imgs/tcp_vol_knob_stack.png".into(), picture(20, 939, false)),
        ("Tips_imgs/150/track_mute_on.png".into(), picture(90, 30, false)),
        ("Tips_imgs/!optional/x/tcp_bg.png".into(), picture(5, 5, false)),
    ];
    files.sort();
    let path = dir.join("Tips Theme.ReaperThemeZip");
    fs::write(&path, zip::write(&files)).unwrap();
    path
}

#[test]
fn local_layout_from_a_reapertips_like_theme() {
    let d = tmp("local");
    let ct = d.join("ColorThemes");
    fs::create_dir_all(&ct).unwrap();
    synthetic_theme(&ct);
    // Not named Reapertips: not found.
    assert!(local::find(&ct).is_none());
    fs::rename(
        ct.join("Tips Theme.ReaperThemeZip"),
        ct.join("Reapertips Theme.ReaperThemeZip"),
    )
    .unwrap();
    let found = local::find(&ct).unwrap();
    let src = local::read(&found).unwrap();
    // The image folder is the one with rtconfig.txt even when ui_img
    // names another; the optional folder is left out.
    let names: Vec<&str> = src.images.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "150/track_mute_on",
            "tcp_bg",
            "tcp_vol_knob_stack",
            "toolbar_custom_thing",
            "track_mute_on"
        ]
    );
    let p = Pal::resolve(&Choice::Named("niru-carl-larsson".into()));
    let t = build_local(&p, &src).unwrap();
    assert_eq!(t.layout, "reapertips");
    let files: BTreeMap<String, Vec<u8>> = zip::read(&t.zip()).unwrap();
    for (path, bytes) in &src.images {
        let srcpm = Pixmap::decode_png(bytes).unwrap();
        let out = Pixmap::decode_png(&files[&format!("NIRUX_carl_larsson/{path}.png")]).unwrap();
        assert_eq!(
            (out.width(), out.height()),
            (srcpm.width(), srcpm.height()),
            "{path}"
        );
        assert_eq!(
            Frame::from_pixmap(&out),
            Frame::from_pixmap(&srcpm),
            "{path} markers"
        );
    }
    let rt = String::from_utf8(files["NIRUX_carl_larsson/rtconfig.txt"].clone()).unwrap();
    assert!(rt.contains("set tcp.mute [0 0 21 20]"));
    assert!(
        !rt.contains("[200 200 200]"),
        "label colour follows the theme"
    );
    let ini = String::from_utf8(files["NIRUX (Carl Larsson).ReaperTheme"].clone()).unwrap();
    assert!(ini_value(&ini, "col_main_resize").is_some());
    assert_eq!(ini.matches("\ncol_main_bg=").count(), 1);
    assert_eq!(
        ini_value(&ini, "ui_img").as_deref(),
        Some("NIRUX_carl_larsson")
    );
    let font = ini_value(&ini, "lb_font").unwrap();
    assert_eq!(
        nirux_reapertheme::fonts::Font::decode(&font).unwrap().face,
        nirux_reapertheme::fonts::SANS
    );
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn install_and_apply() {
    let d = tmp("install");
    let ct = d.join("ColorThemes");
    fs::create_dir_all(&ct).unwrap();
    fs::write(ct.join("Default_7.0.ReaperThemeZip"), b"cockos").unwrap();
    fs::write(
        d.join("reaper.ini"),
        "[REAPER]\nlastthemefn5=/x/Default_7.0.ReaperThemeZip\n",
    )
    .unwrap();
    let t = build_nirux(&noir());
    let dst = install::install_theme(&d, &t.file_name(), &t.zip()).unwrap();
    let scripts = install::install_scripts(&d).unwrap();
    assert!(scripts[0].ends_with("Scripts/NIRUX/NIRUX - Load NIRUX theme.lua"));
    assert!(scripts[1].ends_with("Scripts/NIRUX/NIRUX - Load NIRUX Vintage theme.lua"));
    assert!(scripts[2].ends_with("Scripts/NIRUX/NIRUX - Load NIRUX Studio theme.lua"));
    assert!(scripts[3].ends_with("Scripts/NIRUX/NIRUX - Load NIRUX Studio Wood theme.lua"));
    let wood = fs::read_to_string(&scripts[3]).unwrap();
    assert!(wood.contains("\"NIRUX Studio Wood.ReaperThemeZip\""));
    let loader = fs::read_to_string(&scripts[1]).unwrap();
    assert!(loader.contains("\"NIRUX Vintage.ReaperThemeZip\""));
    let studio = fs::read_to_string(&scripts[2]).unwrap();
    assert!(studio.contains("\"NIRUX Studio.ReaperThemeZip\""));
    assert!(!loader.contains("{NAME}"));
    let vu = install::install_niruvu(&d, &noir()).unwrap();
    assert!(vu.ends_with("Effects/NIRUX/niruvu.jsfx"));
    for (name, _) in nirux_reapertheme::niruvu::SCRIPTS {
        let s = fs::read_to_string(d.join("Scripts/NIRUX").join(name)).unwrap();
        assert!(
            s.contains("function niruvu_add") && !s.contains("{COMMON}"),
            "{name}"
        );
    }
    assert_eq!(
        fs::read(ct.join("Default_7.0.ReaperThemeZip")).unwrap(),
        b"cockos"
    );
    // A REAPER that runs keeps its ini.
    assert!(install::apply(&d, &dst, true).is_err());
    assert_eq!(
        install::current_theme(&d).unwrap(),
        "/x/Default_7.0.ReaperThemeZip"
    );
    install::apply(&d, &dst, false).unwrap();
    assert_eq!(install::current_theme(&d).unwrap(), dst.to_string_lossy());
    assert!(d.join("reaper.ini.nirux-reapertheme.bak").is_file());
    fs::remove_dir_all(&d).unwrap();
}

/// The palette comes from NIRUX the way the plugins get it: the theme in
/// niruwm's config.toml with the appearance.toml overrides.
#[test]
fn current_palette_follows_nirux_and_appearance() {
    let d = tmp("palette");
    let cfg = d.join("config");
    fs::create_dir_all(cfg.join("niruwm")).unwrap();
    fs::write(cfg.join("niruwm/config.toml"), "theme = \"niru-nord\"\n").unwrap();
    // Only this test changes the environment in this test binary.
    std::env::set_var("HOME", &d);
    std::env::set_var("XDG_CONFIG_HOME", &cfg);
    std::env::set_var("XDG_CURRENT_DESKTOP", "niru");
    let p = Pal::resolve(&Choice::Current);
    assert_eq!(p.label, "Niru Nord");
    assert_eq!(p.slug, "current");
    assert_eq!(generate::names(&p).0, "NIRUX");
    fs::write(
        cfg.join("niruwm/appearance.toml"),
        "schema = 1\n[colors]\nfocus = \"#d08770\"\n",
    )
    .unwrap();
    let q = Pal::resolve(&Choice::Current);
    assert_eq!(q.theme.focus, niruaudio::gui::theme::Rgb(0xd0, 0x87, 0x70));
    assert_ne!(q.k.accent, p.k.accent);
    fs::remove_dir_all(&d).unwrap();
}

/// NIRUX Studio Wood is NIRUX Studio with wood in a few places: the same
/// pictures but the transport, the master strip's background and the
/// mixer name field, and the same layout but room for the cheeks.
#[test]
fn the_studio_wood_variant_is_studio_with_sparse_wood() {
    use niruaudio::gui::cheeks::Wood;
    let base = noir();
    let studio = zip::read(&build_nirux(&Variant::Studio.apply(&base)).zip()).unwrap();
    let build = |w: Option<Wood>| {
        let p = Variant::StudioWood.apply_wood(&base, Some(w));
        assert_eq!(Variant::of(&p), Variant::StudioWood);
        build_nirux(&p)
    };
    let walnut = build(Some(Wood::Walnut));
    assert_eq!(walnut.name, "NIRUX Studio Wood (Noir)");
    assert_eq!(walnut.folder, "NIRUX_Studio_Wood_noir");
    let wf = zip::read(&walnut.zip()).unwrap();
    let ef = zip::read(&build(Some(Wood::Ebony)).zip()).unwrap();
    let of = zip::read(&build(None).zip()).unwrap();
    let info = |f: &BTreeMap<String, Vec<u8>>| {
        String::from_utf8(f["NIRUX_Studio_Wood_noir/nirux-reapertheme.txt"].clone()).unwrap()
    };
    assert!(info(&wf).contains("variant=studio-wood\n"));
    assert!(info(&wf).contains("wood=walnut\n"));
    assert!(info(&ef).contains("wood=ebony\n"));
    assert!(info(&of).contains("wood=off\n"));
    let wooden = |k: &str| {
        let name = k.rsplit('/').next().unwrap().trim_end_matches(".png");
        matches!(
            name,
            "transport_bg" | "mcp_mainbg" | "mcp_mainbgsel" | "mcp_namebg"
        )
    };
    let rt = |f: &BTreeMap<String, Vec<u8>>, d: &str| {
        String::from_utf8(f[&format!("{d}/rtconfig.txt")].clone()).unwrap()
    };
    // Off: exactly Studio under another name.
    for (k, v) in studio.iter().filter(|(k, _)| k.ends_with(".png")) {
        let k2 = k.replace("NIRUX_Studio_noir/", "NIRUX_Studio_Wood_noir/");
        assert_eq!(of.get(&k2), Some(v), "off: {k2}");
    }
    assert_eq!(
        rt(&of, "NIRUX_Studio_Wood_noir"),
        rt(&studio, "NIRUX_Studio_noir")
    );
    // Walnut: every other picture is Studio's.
    for (k, v) in studio.iter().filter(|(k, _)| k.ends_with(".png")) {
        let k2 = k.replace("NIRUX_Studio_noir/", "NIRUX_Studio_Wood_noir/");
        if !wooden(&k2) {
            assert_eq!(wf.get(&k2), Some(v), "{k2}");
        }
    }
    // The wooden pictures at every scale, framed so REAPER stretches the
    // wood along its grain only, and different per wood.
    for dir in ["", "150/", "200/"] {
        for name in ["transport_bg", "mcp_mainbg", "mcp_namebg"] {
            let k = format!("NIRUX_Studio_Wood_noir/{dir}{name}.png");
            let pm = Pixmap::decode_png(wf.get(&k).unwrap_or_else(|| panic!("{k}"))).unwrap();
            let f = Frame::from_pixmap(&pm).unwrap_or_else(|| panic!("{k} has no frame"));
            let fx = f.fixed();
            if name == "mcp_namebg" {
                assert!(fx.b >= 4, "{k}");
            } else {
                assert!(fx.l >= 8 && fx.r >= 8, "{k}");
            }
            assert_ne!(wf[&k], ef[&k], "{k}: walnut and ebony");
        }
    }
    // A cheek: warm walnut, the same colour all the way down (straight
    // grain, no knot), in the fixed part only.
    let pm = Pixmap::decode_png(&wf["NIRUX_Studio_Wood_noir/transport_bg.png"]).unwrap();
    let at = |x: u32, y: u32| pm.pixel(x, y).unwrap().demultiply();
    let c = at(3, 1);
    assert!(c.red() as i32 > c.blue() as i32 + 15, "{c:?}");
    for y in 1..pm.height() - 1 {
        for x in 1..pm.width() - 1 {
            assert_eq!(at(x, y), at(x, 1), "grain at ({x}, {y})");
        }
    }
    // The name field's rail runs along: each of its rows is one colour.
    let pm = Pixmap::decode_png(&wf["NIRUX_Studio_Wood_noir/mcp_namebg.png"]).unwrap();
    let y = pm.height() - 2;
    let row: Vec<_> = (1..pm.width() - 1)
        .map(|x| pm.pixel(x, y).unwrap())
        .collect();
    assert!(row.iter().all(|p| *p == row[0] && p.alpha() == 255));
    // The layout: room for the cheeks on the transport and the master.
    let a = rt(&studio, "NIRUX_Studio_noir");
    let b = rt(&wf, "NIRUX_Studio_Wood_noir");
    assert!(b.contains("set master.mcp.size * nx_k [126 340 126 240]"));
    assert!(b.contains("set trans.rew * nx_k [18 5 29 29]"));
    assert!(b.contains("set trans.rate * nx_k [946 5 38 15 1 0 1 0]"));
    assert!(b.contains("set trans.status.margin * nx_k [10 0 10 0]"));
    let mut changed = 0;
    for (x, y) in a.lines().zip(b.lines()) {
        if x != y {
            changed += 1;
            assert!(
                y.contains("set trans.") || y.contains("set master.mcp."),
                "{y}"
            );
        }
    }
    assert!(changed > 20, "{changed}");
}

/// In a local layout Studio Wood keeps the layout's own geometry: framed
/// pictures stay as they are, plain ones get a frame for the wood.
#[test]
fn studio_wood_in_a_local_layout() {
    use niruaudio::gui::cheeks::Wood;
    let d = tmp("localwood");
    let mut files: Vec<(String, Vec<u8>)> = vec![
        (
            "Tips (Linux).ReaperTheme".into(),
            b"[color theme]\ncol_arrangebg=4342338\n[REAPER]\nui_img=Tips_imgs\n".to_vec(),
        ),
        ("Tips_imgs/rtconfig.txt".into(), b"version 6.0\n".to_vec()),
        ("Tips_imgs/transport_bg.png".into(), picture(200, 67, true)),
        ("Tips_imgs/mcp_mainbg.png".into(), picture(22, 9, false)),
        ("Tips_imgs/mcp_namebg.png".into(), picture(5, 7, true)),
        ("Tips_imgs/mcp_idxbg.png".into(), idx_picture()),
        ("Tips_imgs/mcp_idxbg_sel.png".into(), idx_picture()),
        (
            "Tips_imgs/150/track_mute_on.png".into(),
            picture(90, 30, false),
        ),
    ];
    files.sort();
    let path = d.join("Reapertips Theme.ReaperThemeZip");
    fs::write(&path, zip::write(&files)).unwrap();
    let src = local::read(&path).unwrap();
    let p = Variant::StudioWood.apply_wood(&noir(), Some(Some(Wood::Walnut)));
    let t = build_local(&p, &src).unwrap();
    let out = zip::read(&t.zip()).unwrap();
    let get = |k: &str| {
        Pixmap::decode_png(
            out.get(&format!("NIRUX_Studio_Wood_noir/{k}.png"))
                .unwrap_or_else(|| panic!("{k}")),
        )
        .unwrap()
    };
    // The layout's framed transport keeps its size and markers.
    let tb = get("transport_bg");
    assert_eq!((tb.width(), tb.height()), (200, 67));
    let srcpm = Pixmap::decode_png(&src.images["transport_bg"].clone()).unwrap();
    assert_eq!(Frame::from_pixmap(&tb), Frame::from_pixmap(&srcpm));
    // The plain master background gets a frame with room for one narrow
    // cheek on the right only (the layout's meter reaches its left edge),
    // and a scaled one beside the layout's own scaled folder.
    let mb = get("mcp_mainbg");
    let mf = Frame::from_pixmap(&mb).unwrap().fixed();
    assert!(mf.l <= 1 && mf.r == 5, "{mf:?}");
    let mat = |x: u32| mb.pixel(x, mb.height() / 2).unwrap().demultiply();
    let left = mat(1);
    let right = mat(mb.width() - 3);
    assert!(
        right.red() as i32 > right.blue() as i32 + 15,
        "walnut {right:?}"
    );
    assert!(
        left.red().abs_diff(left.blue()) < 12,
        "no wood on the left {left:?}"
    );
    assert_eq!(
        Frame::from_pixmap(&get("150/mcp_mainbg"))
            .unwrap()
            .fixed()
            .r,
        8
    );
    // The layout's name field is not touched: it keeps its own frame and
    // has no rail (Reapertips shows no mixer name field).
    let nb = get("mcp_namebg");
    let nsrc = Pixmap::decode_png(&src.images["mcp_namebg"].clone()).unwrap();
    assert_eq!(Frame::from_pixmap(&nb), Frame::from_pixmap(&nsrc));
    assert_eq!((nb.width(), nb.height()), (5, 7));
    // The rail goes on the track number field instead, at the top of its
    // fixed part (right under the name), the layout's markers kept.
    for k in ["mcp_idxbg", "mcp_idxbg_sel"] {
        let ib = get(k);
        let isrc = Pixmap::decode_png(&src.images[k].clone()).unwrap();
        assert_eq!(Frame::from_pixmap(&ib), Frame::from_pixmap(&isrc), "{k}");
        let px = |x: u32, y: u32| ib.pixel(x, y).unwrap().demultiply();
        // Element top: the 4 yellow rows above it, then the rail.
        let y0 = 1 + 4;
        let rail = px(3, y0);
        assert_eq!(rail.alpha(), 255, "{k}");
        assert!(
            rail.red() as i32 > rail.blue() as i32 + 10,
            "{k}: walnut {rail:?}"
        );
        // One colour along each row, and nothing below it is wood.
        for x in 1..ib.width() - 1 {
            assert_eq!(px(x, y0), rail, "{k} ({x})");
        }
        let below = px(3, y0 + 8);
        assert!(
            !(below.alpha() == 255 && below.red() as i32 > below.blue() as i32 + 10),
            "{k}"
        );
    }
    // Nothing for a scale the layout does not have.
    assert!(!out.contains_key("NIRUX_Studio_Wood_noir/200/mcp_mainbg.png"));
    // With ebony the same places, and "off" draws no wood at all.
    let off = Variant::StudioWood.apply_wood(&noir(), Some(None));
    let t = build_local(&off, &src).unwrap();
    let oz = zip::read(&t.zip()).unwrap();
    let studio = Variant::Studio.apply(&noir());
    let sz = zip::read(&build_local(&studio, &src).unwrap().zip()).unwrap();
    for (k, v) in &sz {
        if k.ends_with(".png") {
            let k2 = k.replace("NIRUX_Studio_noir/", "NIRUX_Studio_Wood_noir/");
            assert_eq!(oz.get(&k2), Some(v), "{k2}");
        }
    }
    fs::remove_dir_all(&d).unwrap();
}

/// A track number field framed like Reapertips': 4 rows reaching above
/// the element (yellow), the top 20 rows of it fixed (pink).
fn idx_picture() -> Vec<u8> {
    let (w, h) = (6u32, 46u32);
    let mut pm = Pixmap::new(w, h).unwrap();
    pm.fill(Color::from_rgba8(38, 38, 38, 255));
    let f = Frame {
        top: (0..w)
            .map(|x| match x {
                0 => Mark::Yellow,
                1 => Mark::Pink,
                _ => Mark::None,
            })
            .collect(),
        left: (0..h)
            .map(|y| {
                if y < 5 {
                    Mark::Yellow
                } else if y < 25 {
                    Mark::Pink
                } else {
                    Mark::None
                }
            })
            .collect(),
        bottom: vec![Mark::None; w as usize],
        right: vec![Mark::None; h as usize],
    };
    f.apply(&mut pm);
    pm.encode_png().unwrap()
}

/// Every file under `dir` with its bytes.
fn snapshot(dir: &std::path::Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.insert(p.clone(), fs::read(&p).unwrap());
            }
        }
    }
    out
}

/// `sync-wood` (the NIRUSETTINGS hook for the cheeks setting) builds the
/// installed NIRUX Studio Wood themes again in the new wood, with their
/// theme and layout, and writes nothing else.
#[test]
fn sync_wood_rebuilds_only_studio_wood() {
    use niruaudio::gui::cheeks::Wood;
    use nirux_reapertheme::sync::{self, Outcome};
    let d = tmp("syncwood");
    let ct = d.join("ColorThemes");
    fs::create_dir_all(&ct).unwrap();
    fs::write(
        d.join("reaper.ini"),
        "[REAPER]\nlastthemefn5=/x/NIRUX Studio Wood (Noir).ReaperThemeZip\n",
    )
    .unwrap();
    fs::create_dir_all(d.join("Scripts/NIRUX")).unwrap();
    fs::write(d.join("Scripts/NIRUX/mine.lua"), b"-- mine").unwrap();
    fs::write(d.join("libSwell-user.colortheme"), b"own").unwrap();
    fs::write(ct.join("Other.ReaperThemeZip"), b"other").unwrap();
    let noir = noir();
    let studio = build_nirux(&Variant::Studio.apply(&noir));
    install::install_theme(&d, &studio.file_name(), &studio.zip()).unwrap();
    let wood = build_nirux(&Variant::StudioWood.apply_wood(&noir, Some(Some(Wood::Walnut))));
    let file = install::install_theme(&d, &wood.file_name(), &wood.zip()).unwrap();
    assert_eq!(file, ct.join("NIRUX Studio Wood (Noir).ReaperThemeZip"));
    let info = |p: &std::path::Path| sync::read_info(p).unwrap();
    assert_eq!(info(&file)["wood"], "walnut");
    let before = snapshot(&d);

    // Ebony: only the Studio Wood file changes.
    let done = sync::sync_wood(std::slice::from_ref(&d), Some(Wood::Ebony));
    assert_eq!(
        done,
        vec![Outcome::Rebuilt {
            path: file.clone(),
            from: "walnut".into(),
            to: "ebony".into()
        }]
    );
    let after = snapshot(&d);
    assert_eq!(
        before.keys().collect::<Vec<_>>(),
        after.keys().collect::<Vec<_>>(),
        "no file added or removed"
    );
    for (k, v) in &before {
        if *k == file {
            assert_ne!(&after[k], v);
        } else {
            assert_eq!(&after[k], v, "{}", k.display());
        }
    }
    let i = info(&file);
    assert_eq!(i["wood"], "ebony");
    assert_eq!(i["layout"], "nirux");
    assert_eq!(i["variant"], "studio-wood");
    // Exactly what a build in ebony gives.
    let ebony = build_nirux(&Variant::StudioWood.apply_wood(&noir, Some(Some(Wood::Ebony))));
    assert_eq!(fs::read(&file).unwrap(), ebony.zip());

    // The same wood again: nothing is written.
    let mid = snapshot(&d);
    let done = sync::sync_wood(std::slice::from_ref(&d), Some(Wood::Ebony));
    assert!(matches!(&done[..], [Outcome::Unchanged { wood, .. }] if wood == "ebony"));
    assert_eq!(snapshot(&d), mid);

    // Off: Studio Wood looks exactly like Studio.
    sync::sync_wood(std::slice::from_ref(&d), None);
    assert_eq!(info(&file)["wood"], "off");

    // A file of that name not made by nirux-reapertheme is left alone.
    let foreign = ct.join("NIRUX Studio Wood (Nord).ReaperThemeZip");
    fs::write(&foreign, b"not a zip").unwrap();
    let done = sync::sync_wood(std::slice::from_ref(&d), Some(Wood::Walnut));
    assert!(done
        .iter()
        .any(|o| matches!(o, Outcome::Skipped { path, .. } if *path == foreign)));
    assert_eq!(fs::read(&foreign).unwrap(), b"not a zip");
    assert_eq!(info(&file)["wood"], "walnut");

    // No Studio Wood installed, no REAPER folder: nothing to do.
    let e = tmp("syncwood-empty");
    assert!(sync::sync_wood(std::slice::from_ref(&e), Some(Wood::Ebony)).is_empty());
    assert!(sync::sync_wood(&[], Some(Wood::Ebony)).is_empty());
    fs::remove_dir_all(&d).unwrap();
    fs::remove_dir_all(&e).unwrap();
}

/// A Studio Wood theme built from the local Reapertips layout is built
/// again from that layout; without the layout it is left as it is.
#[test]
fn sync_wood_keeps_the_local_layout() {
    use niruaudio::gui::cheeks::Wood;
    use nirux_reapertheme::sync::{self, Outcome};
    let d = tmp("syncwood-local");
    let ct = d.join("ColorThemes");
    fs::create_dir_all(&ct).unwrap();
    fs::write(d.join("reaper.ini"), "[REAPER]\n").unwrap();
    let tips = synthetic_theme(&ct);
    let tips2 = ct.join("Reapertips Theme.ReaperThemeZip");
    fs::rename(&tips, &tips2).unwrap();
    let src = local::read(&tips2).unwrap();
    let p =
        Variant::StudioWood.apply_wood(&Pal::resolve(&Choice::Current), Some(Some(Wood::Walnut)));
    let t = build_local(&p, &src).unwrap();
    let file = install::install_theme(&d, &t.file_name(), &t.zip()).unwrap();
    assert_eq!(file, ct.join("NIRUX Studio Wood.ReaperThemeZip"));
    let done = sync::sync_wood(std::slice::from_ref(&d), Some(Wood::Ebony));
    assert!(matches!(&done[..], [Outcome::Rebuilt { .. }]), "{done:?}");
    let i = sync::read_info(&file).unwrap();
    assert_eq!(i["layout"], "reapertips");
    assert_eq!(i["wood"], "ebony");
    // The layout is gone: the theme stays as it is.
    fs::remove_file(&tips2).unwrap();
    let before = fs::read(&file).unwrap();
    let done = sync::sync_wood(std::slice::from_ref(&d), Some(Wood::Walnut));
    assert!(matches!(&done[..], [Outcome::Skipped { .. }]), "{done:?}");
    assert_eq!(fs::read(&file).unwrap(), before);
    fs::remove_dir_all(&d).unwrap();
}

/// The command NIRUSETTINGS runs: quiet, exit 0 with nothing to do, and
/// only the Studio Wood file written.
#[test]
fn sync_wood_command() {
    use niruaudio::gui::cheeks::Wood;
    let bin = env!("CARGO_BIN_EXE_nirux-reapertheme");
    let d = tmp("syncwood-cli");
    // Another theme in use: never a notification from a test.
    fs::write(
        d.join("reaper.ini"),
        "[REAPER]\nlastthemefn5=/x/Other.ReaperThemeZip\n",
    )
    .unwrap();
    let run = |args: &[&str]| {
        std::process::Command::new(bin)
            .arg("sync-wood")
            .arg("--resource")
            .arg(&d)
            .args(args)
            .output()
            .unwrap()
    };
    let o = run(&["--wood", "ebony"]);
    assert!(o.status.success());
    assert!(String::from_utf8_lossy(&o.stdout).contains("nothing to do"));
    let t = build_nirux(&Variant::StudioWood.apply_wood(&noir(), Some(Some(Wood::Walnut))));
    let file = install::install_theme(&d, &t.file_name(), &t.zip()).unwrap();
    let o = run(&["--wood", "ebony", "--quiet"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(o.stdout.is_empty());
    assert_eq!(
        nirux_reapertheme::sync::read_info(&file).unwrap()["wood"],
        "ebony"
    );
    let o = run(&["--wood", "ebony"]);
    assert!(String::from_utf8_lossy(&o.stdout).contains("is already ebony"));
    assert!(!run(&["--wood", "oak"]).status.success());
    fs::remove_dir_all(&d).unwrap();
}
