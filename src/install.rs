//! Where REAPER keeps its themes, and putting a theme there. Only the
//! theme's own files are ever written: other themes are never touched, and
//! `reaper.ini` is changed (with a backup) only while REAPER is closed.
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| "/".into())
}

fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home().join(".config"))
}

/// REAPER resource folders with a `reaper.ini`: the normal one and the
/// portable install NIRUX uses.
pub fn resource_paths() -> Vec<PathBuf> {
    [
        config_home().join("REAPER"),
        home().join(".local/opt/reaper"),
    ]
    .into_iter()
    .filter(|p| p.join("reaper.ini").is_file())
    .collect()
}

/// True while a REAPER of this user runs.
pub fn reaper_running() -> bool {
    let uid = unsafe { libc_getuid() };
    let Ok(dir) = fs::read_dir("/proc") else {
        return false;
    };
    for e in dir.flatten() {
        let name = e.file_name();
        let Some(pid) = name
            .to_str()
            .filter(|s| s.bytes().all(|b| b.is_ascii_digit()))
        else {
            continue;
        };
        let base = Path::new("/proc").join(pid);
        let Ok(comm) = fs::read_to_string(base.join("comm")) else {
            continue;
        };
        if comm.trim() != "reaper" {
            continue;
        }
        let owner = fs::read_to_string(base.join("status")).ok().and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse::<u32>().ok())
        });
        if owner == Some(uid) {
            return true;
        }
    }
    false
}

extern "C" {
    #[link_name = "getuid"]
    fn libc_getuid() -> u32;
}

/// Write a file atomically (a temporary name, then a rename).
pub fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(
        ".{}.nirux-{}",
        path.file_name().unwrap_or_default().to_string_lossy(),
        std::process::id()
    ));
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(data)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)
}

/// Put a theme file into a resource folder's ColorThemes. Only a file of
/// that name is replaced.
pub fn install_theme(resource: &Path, file_name: &str, data: &[u8]) -> std::io::Result<PathBuf> {
    if !file_name.starts_with("NIRUX") || file_name.contains('/') {
        return Err(std::io::Error::other("not a NIRUX theme name"));
    }
    let dst = resource.join("ColorThemes").join(file_name);
    write_atomic(&dst, data)?;
    Ok(dst)
}

static LOAD_SCRIPT: &str = include_str!("../assets/nirux_load_theme.lua");

/// The loader scripts by theme name ("NIRUX", "NIRUX Vintage",
/// "NIRUX Studio", "NIRUX Studio Wood").
pub const LOADERS: &[&str] = &[
    "NIRUX",
    "NIRUX Vintage",
    "NIRUX Studio",
    "NIRUX Studio Wood",
];

/// The path of the loader script for a theme name.
pub fn loader_path(resource: &Path, name: &str) -> PathBuf {
    resource.join(format!("Scripts/NIRUX/NIRUX - Load {name} theme.lua"))
}

/// The ReaScripts that load the NIRUX themes without a restart.
pub fn install_scripts(resource: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for name in LOADERS {
        let dst = loader_path(resource, name);
        write_atomic(&dst, LOAD_SCRIPT.replace("{NAME}", name).as_bytes())?;
        out.push(dst);
    }
    Ok(out)
}

/// NIRUVU (the needle VU meter) in Effects/NIRUX and its scripts in
/// Scripts/NIRUX.
pub fn install_niruvu(resource: &Path, p: &crate::palette::Pal) -> std::io::Result<PathBuf> {
    use crate::niruvu;
    let dst = resource.join(niruvu::JSFX_PATH);
    write_atomic(&dst, niruvu::jsfx(p).as_bytes())?;
    for (name, template) in niruvu::SCRIPTS {
        let s = resource.join("Scripts/NIRUX").join(name);
        write_atomic(&s, niruvu::script(template).as_bytes())?;
    }
    Ok(dst)
}

/// The theme REAPER loads at start (`lastthemefn5`).
pub fn current_theme(resource: &Path) -> Option<String> {
    let text = fs::read_to_string(resource.join("reaper.ini")).ok()?;
    let mut in_reaper = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_reaper = t.eq_ignore_ascii_case("[reaper]");
            continue;
        }
        if in_reaper {
            if let Some(v) = t.strip_prefix("lastthemefn5=") {
                return Some(v.to_string());
            }
        }
    }
    None
}

/// Set `lastthemefn5` in reaper.ini. Refuses while REAPER runs (REAPER
/// writes the file when it quits); keeps a backup next to the file.
pub fn apply(resource: &Path, theme: &Path, running: bool) -> Result<PathBuf, String> {
    if running {
        return Err(
            "REAPER is running: close it first, or load the theme in REAPER with Options > Themes \
             (or the action \"Script: NIRUX - Load NIRUX theme.lua\")"
                .into(),
        );
    }
    let ini = resource.join("reaper.ini");
    let text = fs::read_to_string(&ini).map_err(|e| format!("{}: {e}", ini.display()))?;
    let backup = resource.join("reaper.ini.nirux-reapertheme.bak");
    fs::write(&backup, &text).map_err(|e| format!("{}: {e}", backup.display()))?;
    let value = theme.to_string_lossy();
    let mut out = String::with_capacity(text.len() + 100);
    let mut in_reaper = false;
    let mut done = false;
    let mut seen_reaper = false;
    for line in text.split_inclusive('\n') {
        let t = line.trim();
        if t.starts_with('[') {
            if in_reaper && !done {
                out.push_str(&format!("lastthemefn5={value}\n"));
                done = true;
            }
            in_reaper = t.eq_ignore_ascii_case("[reaper]");
            seen_reaper |= in_reaper;
            out.push_str(line);
            continue;
        }
        if in_reaper && t.starts_with("lastthemefn5=") {
            out.push_str(&format!("lastthemefn5={value}\n"));
            done = true;
            continue;
        }
        out.push_str(line);
    }
    if !done {
        if !seen_reaper {
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            out.push_str("[REAPER]\n");
        } else if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&format!("lastthemefn5={value}\n"));
    }
    write_atomic(&ini, out.as_bytes()).map_err(|e| format!("{}: {e}", ini.display()))?;
    Ok(backup)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("nxrt-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn apply_changes_only_the_key_and_backs_up() {
        let d = tmp("apply");
        let ini = "[audio]\nx=1\n[REAPER]\nfoo=bar\nlastthemefn5=/old.ReaperThemeZip\nzap=1\n[other]\nlastthemefn5=keep\n";
        fs::write(d.join("reaper.ini"), ini).unwrap();
        let theme = d.join("ColorThemes/NIRUX.ReaperThemeZip");
        let backup = apply(&d, &theme, false).unwrap();
        assert_eq!(fs::read_to_string(backup).unwrap(), ini);
        let out = fs::read_to_string(d.join("reaper.ini")).unwrap();
        assert_eq!(
            out,
            ini.replace(
                "lastthemefn5=/old.ReaperThemeZip",
                &format!("lastthemefn5={}", theme.display())
            )
        );
        assert_eq!(current_theme(&d).unwrap(), theme.to_string_lossy());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn apply_refuses_while_reaper_runs() {
        let d = tmp("running");
        fs::write(d.join("reaper.ini"), "[REAPER]\n").unwrap();
        assert!(apply(&d, Path::new("/x"), true).is_err());
        assert_eq!(
            fs::read_to_string(d.join("reaper.ini")).unwrap(),
            "[REAPER]\n"
        );
        assert!(!d.join("reaper.ini.nirux-reapertheme.bak").exists());
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn apply_adds_a_missing_key() {
        let d = tmp("missing");
        fs::write(d.join("reaper.ini"), "[REAPER]\na=1\n[x]\nb=2").unwrap();
        apply(&d, Path::new("/t"), false).unwrap();
        let out = fs::read_to_string(d.join("reaper.ini")).unwrap();
        assert_eq!(out, "[REAPER]\na=1\nlastthemefn5=/t\n[x]\nb=2");
        fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn install_touches_only_its_file() {
        let d = tmp("install");
        let ct = d.join("ColorThemes");
        fs::create_dir_all(&ct).unwrap();
        fs::write(ct.join("Other.ReaperThemeZip"), b"other").unwrap();
        fs::write(ct.join("NIRUX (Noir).ReaperThemeZip"), b"old").unwrap();
        install_theme(&d, "NIRUX (Noir).ReaperThemeZip", b"new").unwrap();
        assert_eq!(fs::read(ct.join("Other.ReaperThemeZip")).unwrap(), b"other");
        assert_eq!(
            fs::read(ct.join("NIRUX (Noir).ReaperThemeZip")).unwrap(),
            b"new"
        );
        assert_eq!(fs::read_dir(&ct).unwrap().count(), 2);
        assert!(install_theme(&d, "Other.ReaperThemeZip", b"x").is_err());
        fs::remove_dir_all(&d).unwrap();
    }
}
