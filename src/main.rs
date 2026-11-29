//! nirux-reapertheme: build, install and select the NIRUX theme for REAPER.
use nirux_reapertheme::generate::{self, Layout, Theme};
use nirux_reapertheme::install;
use nirux_reapertheme::local;
use nirux_reapertheme::palette::{Choice, Pal, THEMES};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const HELP: &str = "nirux-reapertheme: the NIRUX theme for REAPER

Usage:
  nirux-reapertheme build   [--theme T] [--layout L] [--out DIR] [--from PATH]
  nirux-reapertheme install [--theme T] [--layout L] [--resource DIR] [--apply] [--quiet]
  nirux-reapertheme apply   [--theme T] [--resource DIR]
  nirux-reapertheme status  [--json]

Options:
  --theme T      current (the NIRUX theme of this computer, the default),
                 noir, nord, satie, carl-larsson (or another NIRUX theme);
                 build also takes all
  --layout L     auto (the default): the layout of an installed Reapertips
                 theme when there is one, else the NIRUX layout;
                 reapertips; nirux
  --out DIR      where build writes the .ReaperThemeZip (default: dist)
  --from PATH    a Reapertips theme to take the layout from (build)
  --resource DIR a REAPER resource folder (default: ~/.config/REAPER and
                 ~/.local/opt/reaper, each that has a reaper.ini)
  --apply        also make it REAPER's theme (only while REAPER is closed)
  --quiet        print only errors

The theme goes into ColorThemes as NIRUX.ReaperThemeZip (--theme current)
or NIRUX (Noir).ReaperThemeZip and so on. Other themes are never changed.
A theme built from a Reapertips layout is for your own use: it stays on this
computer.";

struct Args {
    cmd: String,
    theme: String,
    layout: Layout,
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

fn cmd_build(a: &Args) -> Result<(), String> {
    let src = find_reapertips(a, None);
    std::fs::create_dir_all(&a.out).map_err(|e| format!("{}: {e}", a.out.display()))?;
    for choice in choices(&a.theme, true)? {
        let p = Pal::resolve(&choice);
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
                println!("  built from your Reapertips layout: for your own use, do not share it");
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
    let p = Pal::resolve(&choice);
    for r in &dirs {
        let src = find_reapertips(a, Some(r));
        let t = build_one(&p, a.layout, src.as_deref())?;
        let dst = install::install_theme(r, &t.file_name(), &t.zip())
            .map_err(|e| format!("{}: {e}", r.display()))?;
        let script = install::install_script(r).map_err(|e| format!("{}: {e}", r.display()))?;
        if !a.quiet {
            println!(
                "✓ {} ({} layout, {}, {} pictures)",
                dst.display(),
                t.layout,
                p.label,
                t.images
            );
            println!("  loader script: {}", script.display());
        }
        if a.apply {
            match install::apply(r, &dst, running) {
                Ok(_) => {
                    if !a.quiet {
                        println!("  REAPER starts with it (reaper.ini backed up)");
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
                "  select it in REAPER: Options > Themes > {}, or run nirux-reapertheme apply",
                t.name
            );
        }
    }
    Ok(())
}

fn cmd_apply(a: &Args) -> Result<(), String> {
    let p = Pal::resolve(&Choice::parse(&a.theme)?);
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

/// Facts about one installed NIRUX theme, read from its archive.
fn theme_info(path: &Path) -> (String, String) {
    let Ok(data) = std::fs::read(path) else {
        return ("?".into(), "?".into());
    };
    let Ok(files) = nirux_reapertheme::zip::read(&data) else {
        return ("?".into(), "?".into());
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
    (get("layout"), get("theme"))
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
                    let (layout, theme) = theme_info(&e.path());
                    themes.push((n, layout, theme));
                }
            }
        }
        themes.sort();
        let tips = local::find(&ct);
        let selected = install::current_theme(r).unwrap_or_default();
        let script = r
            .join("Scripts/NIRUX/NIRUX - Load NIRUX theme.lua")
            .is_file();
        rows.push((r.clone(), themes, tips, selected, script));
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
        for (i, (r, themes, tips, selected, script)) in rows.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            o.push_str(&format!("{{\"path\":{},", json_str(&r.to_string_lossy())));
            o.push_str(&format!(
                "\"reapertips\":{},",
                tips.as_ref()
                    .map(|t| json_str(&t.to_string_lossy()))
                    .unwrap_or_else(|| "null".into())
            ));
            o.push_str(&format!("\"selected\":{},", json_str(selected)));
            o.push_str(&format!(
                "\"selected_is_nirux\":{},",
                selected.contains("/NIRUX")
            ));
            o.push_str(&format!("\"loader_script\":{script},\"themes\":["));
            for (j, (n, layout, theme)) in themes.iter().enumerate() {
                if j > 0 {
                    o.push(',');
                }
                o.push_str(&format!(
                    "{{\"file\":{},\"layout\":{},\"theme\":{}}}",
                    json_str(n),
                    json_str(layout),
                    json_str(theme)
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
    for (r, themes, tips, selected, script) in rows {
        println!("\n{}", r.display());
        println!(
            "  Reapertips layout: {}",
            tips.map(|t| t.display().to_string())
                .unwrap_or_else(|| "not installed (NIRUX layout is used)".into())
        );
        if themes.is_empty() {
            println!("  NIRUX themes: none (run nirux-reapertheme install)");
        }
        for (n, layout, theme) in themes {
            println!("  {n}: {theme}, {layout} layout");
        }
        println!(
            "  selected: {}",
            if selected.is_empty() { "-" } else { &selected }
        );
        println!(
            "  loader script: {}",
            if script { "installed" } else { "not installed" }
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
