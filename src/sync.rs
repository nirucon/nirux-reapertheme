//! Keeping NIRUX Studio Wood in step with the NIRUX AUDIO plugins' wood:
//! when the `cheeks` setting changes (NIRUSETTINGS runs `nirux-reapertheme
//! sync-wood`), every installed NIRUX Studio Wood theme whose wood differs
//! is built again with the same theme and layout and the new wood. Only
//! those theme files are written: no other theme, script, effect, menu
//! colour file or `reaper.ini`, and REAPER itself is never touched.
use crate::generate::{self, names, Variant};
use crate::install;
use crate::local;
use crate::palette::{Choice, Pal};
use niruaudio::gui::cheeks::Wood;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What happened to one installed NIRUX Studio Wood theme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Built again: the wood before ("?" when unknown) and now.
    Rebuilt {
        path: PathBuf,
        from: String,
        to: String,
    },
    /// Already in this wood.
    Unchanged { path: PathBuf, wood: String },
    /// Left as it is, and why.
    Skipped { path: PathBuf, why: String },
}

impl Outcome {
    pub fn path(&self) -> &Path {
        match self {
            Outcome::Rebuilt { path, .. }
            | Outcome::Unchanged { path, .. }
            | Outcome::Skipped { path, .. } => path,
        }
    }
}

/// The note nirux-reapertheme keeps in a theme archive
/// (`nirux-reapertheme.txt`) as key=value pairs; None when the file is not
/// a theme made by nirux-reapertheme.
pub fn read_info(path: &Path) -> Option<BTreeMap<String, String>> {
    let data = std::fs::read(path).ok()?;
    let files = crate::zip::read(&data).ok()?;
    let text = files
        .iter()
        .find(|(k, _)| k.ends_with("/nirux-reapertheme.txt"))
        .map(|(_, v)| String::from_utf8_lossy(v).into_owned())?;
    if !text.starts_with("made by nirux-reapertheme") {
        return None;
    }
    Some(
        text.lines()
            .filter_map(|l| l.split_once('='))
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    )
}

/// The theme a NIRUX Studio Wood file name stands for: "NIRUX Studio
/// Wood" is the current NIRUX theme, "NIRUX Studio Wood (Noir)" a named
/// one. None for any other name.
pub fn choice_of(file_name: &str) -> Option<Choice> {
    let stem = file_name.strip_suffix(".ReaperThemeZip")?;
    let base = Variant::StudioWood.theme_name();
    if stem == base {
        return Some(Choice::Current);
    }
    let label = stem
        .strip_prefix(base)?
        .strip_prefix(" (")?
        .strip_suffix(')')?;
    Choice::parse(&label.to_ascii_lowercase().replace(' ', "-")).ok()
}

/// The NIRUX Studio Wood themes in a REAPER resource folder's ColorThemes,
/// sorted by name.
pub fn installed(resource: &Path) -> Vec<PathBuf> {
    let base = Variant::StudioWood.theme_name();
    let mut out: Vec<PathBuf> = std::fs::read_dir(resource.join("ColorThemes"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with(base) && n.ends_with(".ReaperThemeZip")
        })
        .map(|e| e.path())
        .collect();
    out.sort();
    out
}

/// Build every NIRUX Studio Wood theme in `resources` again whose wood is
/// not `want` (None is "off"), with the theme and layout it was built
/// with. Nothing else is written.
pub fn sync_wood(resources: &[PathBuf], want: Option<Wood>) -> Vec<Outcome> {
    let to = crate::draw::wood::word(want).to_string();
    let mut out = Vec::new();
    for r in resources {
        for path in installed(r) {
            out.push(sync_one(r, &path, want, &to));
        }
    }
    out
}

fn sync_one(resource: &Path, path: &Path, want: Option<Wood>, to: &str) -> Outcome {
    let skip = |why: &str| Outcome::Skipped {
        path: path.to_path_buf(),
        why: why.to_string(),
    };
    let file = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let Some(info) = read_info(path) else {
        return skip("not made by nirux-reapertheme");
    };
    if info.get("variant").map(String::as_str) != Some("studio-wood") {
        return skip("not NIRUX Studio Wood");
    }
    let from = info.get("wood").cloned().unwrap_or_else(|| "?".into());
    if from == to {
        return Outcome::Unchanged {
            path: path.to_path_buf(),
            wood: from,
        };
    }
    let Some(choice) = choice_of(&file) else {
        return skip("unknown NIRUX theme in its name");
    };
    let p = Variant::StudioWood.apply_wood(&Pal::resolve(&choice), Some(want));
    let built = match info.get("layout").map(String::as_str) {
        Some("reapertips") => {
            let Some(tips) = local::find(&resource.join("ColorThemes")) else {
                return skip(
                    "its Reapertips layout is no longer installed (run nirux-reapertheme install)",
                );
            };
            match local::read(&tips).and_then(|src| generate::build_local(&p, &src)) {
                Ok(t) => t,
                Err(e) => return skip(&e),
            }
        }
        _ => generate::build_nirux(&p),
    };
    // The same file name as before, or nothing is written.
    if built.file_name() != file || names(&p).0 != built.name {
        return skip("its name does not match the theme it was built with");
    }
    match install::install_theme(resource, &file, &built.zip()) {
        Ok(_) => Outcome::Rebuilt {
            path: path.to_path_buf(),
            from,
            to: to.to_string(),
        },
        Err(e) => skip(&e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_to_themes() {
        assert_eq!(
            choice_of("NIRUX Studio Wood.ReaperThemeZip"),
            Some(Choice::Current)
        );
        assert_eq!(
            choice_of("NIRUX Studio Wood (Noir).ReaperThemeZip"),
            Some(Choice::Named("niru-noir".into()))
        );
        assert_eq!(
            choice_of("NIRUX Studio Wood (Carl Larsson).ReaperThemeZip"),
            Some(Choice::Named("niru-carl-larsson".into()))
        );
        assert_eq!(choice_of("NIRUX Studio.ReaperThemeZip"), None);
        assert_eq!(choice_of("NIRUX Studio Wood (Nope).ReaperThemeZip"), None);
        assert_eq!(choice_of("NIRUX Studio Wood"), None);
    }
}
