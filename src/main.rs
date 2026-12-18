//! nirux-reapertheme: build, install and select the NIRUX theme for REAPER.
use niruaudio::gui::cheeks::Wood;
use nirux_reapertheme::draw::wood;
use nirux_reapertheme::generate::{self, Layout, Theme, Variant};
use nirux_reapertheme::install;
use nirux_reapertheme::local;
use nirux_reapertheme::niruvu;
use nirux_reapertheme::palette::{Choice, Pal, THEMES};
use nirux_reapertheme::swell;
use nirux_reapertheme::sync;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const HELP: &str = "nirux-reapertheme: the NIRUX theme for REAPER

Usage:
  nirux-reapertheme build   [--theme T] [--variant V] [--wood W] [--layout L] [--out DIR] [--from PATH]
  nirux-reapertheme install [--theme T] [--variant V] [--wood W] [--layout L] [--resource DIR] [--apply] [--quiet]
  nirux-reapertheme apply   [--theme T] [--variant V] [--resource DIR]
  nirux-reapertheme sync-wood [--wood W] [--resource DIR] [--quiet]
  nirux-reapertheme status  [--json]

Options:
  --theme T      current (the NIRUX theme of this computer, the default),
                 noir, nord, satie, carl-larsson (or another NIRUX theme);
                 build also takes all
  --variant V    standard (the plugins' look and amber meters), vintage
                 (the track and mixer meters as backlit VU faces), studio
                 (flat, matte and modern), studio-wood (studio with narrow
                 wood cheeks like the NIRUX AUDIO plugins) or all (the
                 default for build and install; apply takes standard by
                 default)
  --wood W       the wood of studio-wood: setting (the default: the NIRUX
                 AUDIO plugins' cheeks setting), walnut, ebony or off (off
                 draws it like studio)
  --layout L     auto (the default): the layout of an installed Reapertips
                 theme when there is one, else the NIRUX layout;
                 reapertips; nirux
  --out DIR      where build writes the .ReaperThemeZip (default: dist)
  --from PATH    a Reapertips theme to take the layout from (build)
  --resource DIR a REAPER resource folder (default: ~/.config/REAPER and
                 ~/.local/opt/reaper, each that has a reaper.ini)
  --apply        also make it REAPER's theme (only while REAPER is closed)
  --quiet        print only errors

install puts NIRUX.ReaperThemeZip, NIRUX Vintage.ReaperThemeZip,
NIRUX Studio.ReaperThemeZip and NIRUX Studio Wood.ReaperThemeZip
(--theme current; NIRUX (Noir).ReaperThemeZip
and so on for a named theme)
into ColorThemes, the NIRUVU needle VU meter into Effects/NIRUX, the NIRUX
scripts into Scripts/NIRUX and the colours of menus and dialogs into
libSwell-user.colortheme (a file of your own is backed up first). Other
themes are never changed. A theme built from a Reapertips layout is for
your own use: it stays on this computer.

sync-wood builds the installed NIRUX Studio Wood themes again whose wood
is not the NIRUX AUDIO plugins' cheeks setting (or --wood), each with the
theme and layout it was built with. It writes only those theme files and
never touches REAPER: a running REAPER shows the new wood when the theme
is loaded again (Options > Themes) or after a restart, and a notification
says so. NIRUSETTINGS runs it when you change the cheeks setting.";

struct Args {
    cmd: String,
    theme: String,
    layout: Layout,
    variant: Option<String>,
    /// Some(wood) from --wood, None for the shared setting.
    wood: Option<Option<Wood>>,
    out: PathBuf,
    from: Option<PathBuf>,
    resource: Option<PathBuf>,
    apply: bool,
    quiet: bool,
    json: bool,
}

fn parse() -> Result<Args, String> {
    let mut it = std::env::args().skip(1);
    let mut a = Args {
        cmd: String::new(),
        theme: "current".into(),
        layout: Layout::Auto,
        variant: None,
        wood: None,
        out: PathBuf::from("dist"),
        from: None,
        resource: None,
        apply: false,
        quiet: false,
        json: false,
    };
    while let Some(arg) = it.next() {
        let mut val = |name: &str| it.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--theme" => a.theme = val("--theme")?,
            "--layout" => a.layout = Layout::parse(&val("--layout")?)?,
            "--variant" => {
                let v = val("--variant")?;
                Variant::parse(&v)?;
                a.variant = Some(v);
            }
            "--wood" => a.wood = wood::parse(&val("--wood")?)?,
            "--out" => a.out = PathBuf::from(val("--out")?),
            "--from" => a.from = Some(PathBuf::from(val("--from")?)),
            "--resource" => a.resource = Some(PathBuf::from(val("--resource")?)),
            "--apply" => a.apply = true,
            "--quiet" | "-q" => a.quiet = true,
            "--json" => a.json = true,
            "-h" | "--help" | "help" => a.cmd = "help".into(),
            "-V" | "--version" | "version" => a.cmd = "version".into(),
            s if !s.starts_with('-') && a.cmd.is_empty() => a.cmd = s.to_string(),
            s => return Err(format!("unknown argument {s:?} (try --help)")),
        }
    }
    if let Some(t) = a.theme.split_once('=') {
        a.theme = t.1.to_string();
    }
    Ok(a)
}

fn resources(a: &Args) -> Vec<PathBuf> {
    match &a.resource {
        Some(r) => vec![r.clone()],
        None => install::resource_paths(),
    }
}

/// Build one theme. `color_themes` is where to look for Reapertips.
fn build_one(p: &Pal, layout: Layout, reapertips: Option<&Path>) -> Result<Theme, String> {
    match (layout, reapertips) {
        (Layout::Nirux, _) | (Layout::Auto, None) => Ok(generate::build_nirux(p)),
        (Layout::Reapertips, None) => Err(
            "no Reapertips theme found (put it in REAPER's ColorThemes, or use --from PATH)".into(),
        ),
        (_, Some(path)) => {
            let src = local::read(path)?;
            generate::build_local(p, &src)
        }
    }
}

fn find_reapertips(a: &Args, resource: Option<&Path>) -> Option<PathBuf> {
    if let Some(f) = &a.from {
        return Some(f.clone());
    }
    if a.layout == Layout::Nirux {
        return None;
    }
    let dirs: Vec<PathBuf> = match resource {
        Some(r) => vec![r.to_path_buf()],
        None => resources(a),
    };
    dirs.iter()
        .find_map(|r| local::find(&r.join("ColorThemes")))
}

fn choices(theme: &str, allow_all: bool) -> Result<Vec<Choice>, String> {
    if allow_all && theme == "all" {
        return THEMES.iter().map(|(s, _)| Choice::parse(s)).collect();
    }
    Ok(vec![Choice::parse(theme)?])
}

/// The variants a command works on: --variant, else `default`.
fn variants(a: &Args, default: &str) -> Vec<Variant> {
    Variant::parse(a.variant.as_deref().unwrap_or(default)).unwrap_or_default()
}

fn cmd_build(a: &Args) -> Result<(), String> {
    let src = find_reapertips(a, None);
    std::fs::create_dir_all(&a.out).map_err(|e| format!("{}: {e}", a.out.display()))?;
    for choice in choices(&a.theme, true)? {
        let base = Pal::resolve(&choice);
        for v in variants(a, "all") {
            let p = v.apply_wood(&base, a.wood);
            let t = build_one(&p, a.layout, src.as_deref())?;
            let dst = a.out.join(t.file_name());
            std::fs::write(&dst, t.zip()).map_err(|e| format!("{}: {e}", dst.display()))?;
            if !a.quiet {
                println!(
                    "{} ({} layout, {} pictures, {})",
                    dst.display(),
                    t.layout,
                    t.images,
                    p.label
                );
                if t.layout == "reapertips" {
                    println!(
                        "  built from your Reapertips layout: for your own use, do not share it"
                    );
                }
            }
        }
    }
    Ok(())
}

fn cmd_install(a: &Args) -> Result<(), String> {
    let dirs = resources(a);
    if dirs.is_empty() {
        return Err(
            "no REAPER found (no reaper.ini in ~/.config/REAPER or ~/.local/opt/reaper); \
                    start REAPER once, or use build --out"
                .into(),
        );
    }
    let running = install::reaper_running();
    let choice = Choice::parse(&a.theme)?;
    let base = Pal::resolve(&choice);
    let vs = variants(a, "all");
    for r in &dirs {
        let src = find_reapertips(a, Some(r));
        let err = |e: std::io::Error| format!("{}: {e}", r.display());
        let mut first: Option<(PathBuf, String)> = None;
        for v in &vs {
            let p = v.apply_wood(&base, a.wood);
            let t = build_one(&p, a.layout, src.as_deref())?;
            let dst = install::install_theme(r, &t.file_name(), &t.zip()).map_err(err)?;
            if !a.quiet {
                println!(
                    "✓ {} ({} layout, {}, {} pictures)",
                    dst.display(),
                    t.layout,
                    p.label,
                    t.images
                );
            }
            if first.is_none() {
                first = Some((dst, t.name.clone()));
            }
        }
        let scripts = install::install_scripts(r).map_err(err)?;
        let vu = install::install_niruvu(r, &base).map_err(err)?;
        let sw = swell::install(r, &base).map_err(err)?;
        if !a.quiet {
            println!(
                "  loader scripts: {}",
                scripts
                    .iter()
                    .map(|p| p
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            println!(
                "  NIRUVU meter: {} (and its scripts in Scripts/NIRUX)",
                vu.display()
            );
            match &sw {
                swell::Outcome::Written(p) => {
                    println!("  menus and dialogs: {} (at REAPER's next start)", p.display())
                }
                swell::Outcome::BackedUp(p, b) => println!(
                    "  menus and dialogs: {} (your own file was kept as {})",
                    p.display(),
                    b.display()
                ),
                swell::Outcome::LeftAlone(p) => println!(
                    "  menus and dialogs: left your own {} as it is (a backup of an older one exists)",
                    p.display()
                ),
            }
        }
        let Some((dst, name)) = first else { continue };
        if a.apply {
            match install::apply(r, &dst, running) {
                Ok(_) => {
                    if !a.quiet {
                        println!("  REAPER starts with {name} (reaper.ini backed up)");
                    }
                }
                Err(e) => {
                    if !a.quiet {
                        println!("  not applied: {e}");
                    }
                }
            }
        } else if !a.quiet {
            println!(
                "  select it in REAPER: Options > Themes > {name}, or run nirux-reapertheme apply"
            );
        }
    }
    Ok(())
}

fn cmd_apply(a: &Args) -> Result<(), String> {
    let v = variants(a, "standard");
    if v.len() != 1 {
        return Err("apply takes one variant: standard, vintage, studio or studio-wood".into());
    }
    let p = v[0].apply(&Pal::resolve(&Choice::parse(&a.theme)?));
    let (name, _) = generate::names(&p);
    let running = install::reaper_running();
    let mut any = false;
    for r in resources(a) {
        let theme = r.join("ColorThemes").join(format!("{name}.ReaperThemeZip"));
        if !theme.is_file() {
            continue;
        }
        any = true;
        install::apply(&r, &theme, running)?;
        if !a.quiet {
            println!("✓ {}: REAPER starts with {}", r.display(), theme.display());
        }
    }
    if !any {
        return Err(format!(
            "{name} is not installed; run nirux-reapertheme install first"
        ));
    }
    Ok(())
}

/// Rebuild the installed NIRUX Studio Wood themes whose wood is not the
/// setting (see `sync`). Never touches REAPER or any other file.
fn cmd_sync_wood(a: &Args) -> Result<(), String> {
    let want = a.wood.unwrap_or_else(wood::setting);
    let dirs = resources(a);
    let done = sync::sync_wood(&dirs, want);
    let rebuilt: Vec<&Path> = done
        .iter()
        .filter(|o| matches!(o, sync::Outcome::Rebuilt { .. }))
        .map(|o| o.path())
        .collect();
    if !a.quiet {
        if done.is_empty() {
            println!("No NIRUX Studio Wood theme installed: nothing to do.");
        }
        for o in &done {
            match o {
                sync::Outcome::Rebuilt { path, from, to } => {
                    println!("✓ {} ({from} -> {to})", path.display())
                }
                sync::Outcome::Unchanged { path, wood } => {
                    println!("  {} is already {wood}", path.display())
                }
                sync::Outcome::Skipped { path, why } => {
                    println!("  {} left as it is: {why}", path.display())
                }
            }
        }
    }
    if rebuilt.is_empty() || !install::reaper_running() {
        return Ok(());
    }
    // REAPER keeps the theme it loaded: say when it shows the new wood.
    // Only when the theme REAPER uses is one of them (or unknown).
    let in_use = dirs.iter().any(|r| match install::current_theme(r) {
        None => true,
        Some(t) if t.is_empty() => true,
        Some(t) => rebuilt.iter().any(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            Path::new(&t) == *p || t.ends_with(&format!("/{name}")) || t == name
        }),
    });
    let what = match want {
        Some(w) => format!("{} wood", wood::word(Some(w))),
        None => "no wood".to_string(),
    };
    let body = "REAPER shows the new wood the next time the theme is loaded (Options > Themes, or the action NIRUX - Load NIRUX Studio Wood theme) or after a restart.";
    if !a.quiet {
        println!("REAPER is running. {body}");
    }
    if in_use {
        notify(&format!("NIRUX Studio Wood: {what}"), body);
    }
    Ok(())
}

/// A desktop notification through notify-send, when there is one. Not
/// waited for: a missing notification service must not hold this up.
fn notify(summary: &str, body: &str) {
    let _ = std::process::Command::new("notify-send")
        .args(["--app-name=NIRUX REAPER theme", summary, body])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Facts about one installed NIRUX theme, read from its archive:
/// layout, theme and variant.
fn theme_info(path: &Path) -> (String, String, String) {
    let unknown = || ("?".to_string(), "?".to_string(), "?".to_string());
    let Ok(data) = std::fs::read(path) else {
        return unknown();
    };
    let Ok(files) = nirux_reapertheme::zip::read(&data) else {
        return unknown();
    };
    let info = files
        .iter()
        .find(|(k, _)| k.ends_with("/nirux-reapertheme.txt"))
        .map(|(_, v)| String::from_utf8_lossy(v).into_owned())
        .unwrap_or_default();
    let get = |key: &str| {
        info.lines()
            .find_map(|l| l.strip_prefix(&format!("{key}=")))
            .unwrap_or("?")
            .to_string()
    };
    let variant = match get("variant").as_str() {
        // 0.1.0 themes have no variant line.
        "?" => "standard".to_string(),
        v => v.to_string(),
    };
    (get("layout"), get("theme"), variant)
}

/// What `status` knows about one REAPER resource folder.
struct Row {
    path: PathBuf,
    /// (file, layout, theme, variant)
    themes: Vec<(String, String, String, String)>,
    tips: Option<PathBuf>,
    selected: String,
    script: bool,
    niruvu: bool,
    /// "nirux", "own" or "none"
    swell: &'static str,
    swell_backup: bool,
}

fn cmd_status(a: &Args) -> Result<(), String> {
    let current = Pal::resolve(&Choice::Current);
    let running = install::reaper_running();
    let dirs = resources(a);
    let mut rows = Vec::new();
    for r in &dirs {
        let ct = r.join("ColorThemes");
        let mut themes = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&ct) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                if n.starts_with("NIRUX") && n.ends_with(".ReaperThemeZip") {
                    let (layout, theme, variant) = theme_info(&e.path());
                    themes.push((n, layout, theme, variant));
                }
            }
        }
        themes.sort();
        let sw = r.join(swell::FILE);
        rows.push(Row {
            path: r.clone(),
            themes,
            tips: local::find(&ct),
            selected: install::current_theme(r).unwrap_or_default(),
            script: install::loader_path(r, "NIRUX").is_file(),
            niruvu: r.join(niruvu::JSFX_PATH).is_file(),
            swell: if !sw.exists() {
                "none"
            } else if swell::is_ours(&sw) {
                "nirux"
            } else {
                "own"
            },
            swell_backup: r.join(swell::BACKUP).exists(),
        });
    }
    if a.json {
        let mut o = String::from("{");
        o.push_str(&format!("\"version\":{},", json_str(VERSION)));
        o.push_str(&format!(
            "\"nirux_theme\":{{\"label\":{},\"source\":{}}},",
            json_str(&current.label),
            json_str(&current.source)
        ));
        o.push_str(&format!("\"reaper_running\":{running},\"resources\":["));
        for (i, r) in rows.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            o.push_str(&format!(
                "{{\"path\":{},",
                json_str(&r.path.to_string_lossy())
            ));
            o.push_str(&format!(
                "\"reapertips\":{},",
                r.tips
                    .as_ref()
                    .map(|t| json_str(&t.to_string_lossy()))
                    .unwrap_or_else(|| "null".into())
            ));
            o.push_str(&format!("\"selected\":{},", json_str(&r.selected)));
            o.push_str(&format!(
                "\"selected_is_nirux\":{},",
                r.selected.contains("/NIRUX")
            ));
            o.push_str(&format!(
                "\"loader_script\":{},\"niruvu\":{},\"swell\":{},\"swell_backup\":{},\"themes\":[",
                r.script,
                r.niruvu,
                json_str(r.swell),
                r.swell_backup
            ));
            for (j, (n, layout, theme, variant)) in r.themes.iter().enumerate() {
                if j > 0 {
                    o.push(',');
                }
                o.push_str(&format!(
                    "{{\"file\":{},\"layout\":{},\"theme\":{},\"variant\":{}}}",
                    json_str(n),
                    json_str(layout),
                    json_str(theme),
                    json_str(variant)
                ));
            }
            o.push_str("]}");
        }
        o.push_str("]}");
        println!("{o}");
        return Ok(());
    }
    println!("nirux-reapertheme {VERSION}");
    println!("NIRUX theme now: {} ({})", current.label, current.source);
    println!("REAPER running: {}", if running { "yes" } else { "no" });
    if rows.is_empty() {
        println!("No REAPER resource folder found (no reaper.ini).");
    }
    for r in rows {
        println!("\n{}", r.path.display());
        println!(
            "  Reapertips layout: {}",
            r.tips
                .map(|t| t.display().to_string())
                .unwrap_or_else(|| "not installed (NIRUX layout is used)".into())
        );
        if r.themes.is_empty() {
            println!("  NIRUX themes: none (run nirux-reapertheme install)");
        }
        for (n, layout, theme, variant) in &r.themes {
            println!("  {n}: {theme}, {variant}, {layout} layout");
        }
        println!(
            "  selected: {}",
            if r.selected.is_empty() {
                "-"
            } else {
                &r.selected
            }
        );
        println!(
            "  loader scripts: {}",
            if r.script {
                "installed"
            } else {
                "not installed"
            }
        );
        println!(
            "  NIRUVU meter: {}",
            if r.niruvu {
                "installed (Effects/NIRUX/niruvu.jsfx)"
            } else {
                "not installed"
            }
        );
        println!(
            "  menus and dialogs ({}): {}{}",
            swell::FILE,
            match r.swell {
                "nirux" => "NIRUX colours",
                "own" => "your own file (not changed)",
                _ => "not there",
            },
            if r.swell_backup {
                ", your earlier file is backed up"
            } else {
                ""
            }
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    let a = match parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("nirux-reapertheme: {e}");
            return ExitCode::from(2);
        }
    };
    let r = match a.cmd.as_str() {
        "build" => cmd_build(&a),
        "install" => cmd_install(&a),
        "apply" => cmd_apply(&a),
        "sync-wood" => cmd_sync_wood(&a),
        "status" => cmd_status(&a),
        "version" => {
            println!("nirux-reapertheme {VERSION}");
            Ok(())
        }
        "" | "help" => {
            println!("{HELP}");
            Ok(())
        }
        other => Err(format!("unknown command {other:?} (try --help)")),
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("nirux-reapertheme: {e}");
            ExitCode::FAILURE
        }
    }
}
