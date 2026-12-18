//! The colours of the theme. They come from the NIRUX theme the same way
//! the NIRUX AUDIO plugins get theirs: the kit resolves the theme (NIRUX
//! theme with the appearance.toml overrides, Omarchy outside NIRUX, Niru
//! Noir as the fallback) and derives the deck palette; this module adds
//! the colours REAPER needs on top of it.
use niruaudio::gui::cheeks::Wood;
use niruaudio::gui::theme::{self, Palette, Rgb, ThemeColors, BUILTINS};

/// A theme choice on the command line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Whatever the machine's NIRUX theme resolves to.
    Current,
    /// A NIRUX theme by short name ("noir") or full name ("niru-noir").
    Named(String),
}

impl Choice {
    pub fn parse(s: &str) -> Result<Choice, String> {
        let s = s.trim().to_ascii_lowercase();
        if s == "current" || s == "auto" {
            return Ok(Choice::Current);
        }
        let full = if s.starts_with("niru-") {
            s.clone()
        } else {
            format!("niru-{s}")
        };
        if theme::builtin(&full).is_some() {
            Ok(Choice::Named(full))
        } else {
            let names: Vec<&str> = BUILTINS
                .iter()
                .map(|b| b.name.trim_start_matches("niru-"))
                .collect();
            Err(format!(
                "unknown theme {s:?}; use current or one of: {}",
                names.join(", ")
            ))
        }
    }
}

/// Everything the drawing and the colour file need.
#[derive(Clone, Debug)]
pub struct Pal {
    /// The deck palette of the plugins.
    pub k: Palette,
    pub theme: ThemeColors,
    /// "Niru Noir"
    pub label: String,
    /// "noir", or "current" for the machine's theme.
    pub slug: String,
    /// Where the colours came from ("NIRUX", "Omarchy", "default", "builtin").
    pub source: String,
    pub light: bool,
    /// Arrange view and track lanes.
    pub arrange: Rgb,
    pub lane_a: Rgb,
    pub lane_b: Rgb,
    pub lane_sel: Rgb,
    pub grid: Rgb,
    pub grid_bar: Rgb,
    /// Track and mixer panels.
    pub tcp: Rgb,
    pub tcp_sel: Rgb,
    pub mcp: Rgb,
    pub mcp_sel: Rgb,
    /// Window chrome.
    pub window: Rgb,
    pub window_text: Rgb,
    pub edit_bg: Rgb,
    /// Items.
    pub item: Rgb,
    pub item_sel: Rgb,
    pub peaks: Rgb,
    pub peaks_sel: Rgb,
    /// Record red, mute red, solo amber.
    pub rec: Rgb,
    pub solo: Rgb,
    pub mute: Rgb,
    /// A second, cool hint colour for envelopes and the play cursor.
    pub cool: Rgb,
    /// The Vintage variant: track and mixer meters as backlit VU faces.
    pub vintage: bool,
    /// The Studio variant: flat, matte and modern (see `studio`).
    pub studio: bool,
    /// NIRUX Studio Wood: Studio with sparse wood (see `studio_wood`).
    pub studio_wood: bool,
    /// The wood of Studio Wood, None for no wood ("off").
    pub wood: Option<Wood>,
    /// Built from a local (Reapertips) layout: Studio Wood keeps its wood
    /// out of the places that layout fills (see `draw::wood`).
    pub local_layout: bool,
}

/// The fixed signal colours of NIRUX Studio: the meter gradient from
/// green through yellow to red, and the mute, solo and play states. They
/// are the same in every NIRUX theme, so a level or a state always reads
/// the same; the theme's accent is everything else.
pub mod signal {
    use niruaudio::gui::theme::Rgb;
    pub const GREEN: Rgb = Rgb(84, 194, 124);
    pub const YELLOW: Rgb = Rgb(236, 198, 74);
    pub const ORANGE: Rgb = Rgb(238, 140, 62);
    pub const RED: Rgb = Rgb(232, 76, 64);
}

fn lift(c: Rgb, light: bool, t: f32) -> Rgb {
    if light {
        c.mix(Rgb::BLACK, t)
    } else {
        c.mix(Rgb::WHITE, t)
    }
}

impl Pal {
    pub fn from_theme(theme: ThemeColors, label: &str, slug: &str, source: &str) -> Pal {
        let k = Palette::from_theme(&theme);
        let light = k.light;
        // The arrange view is a little darker than the chassis in a dark
        // theme (like the plugins' insets) and a little lighter in a light one.
        let arrange = if light {
            theme.background.mix(Rgb::WHITE, 0.15)
        } else {
            k.chassis.mix(Rgb::BLACK, 0.38)
        };
        let lane_a = arrange;
        let lane_b = lift(arrange, light, 0.035);
        let lane_sel = lane_a.mix(k.accent, if light { 0.10 } else { 0.07 });
        let grid = lift(arrange, light, 0.10);
        let grid_bar = lift(arrange, light, 0.20);
        let tcp = if light {
            k.chassis
        } else {
            k.chassis.mix(Rgb::BLACK, 0.06)
        };
        let tcp_sel = tcp.mix(k.accent, if light { 0.18 } else { 0.12 });
        let mcp = tcp;
        let mcp_sel = tcp_sel;
        let window = if light {
            k.chassis_lo
        } else {
            k.chassis.mix(Rgb::BLACK, 0.25)
        };
        // Items stand clearly off the lanes: a raised panel in a dark
        // theme, a darker card on a light one, with bright (or dark) peaks.
        let item = if light {
            arrange.mix(k.chassis_lo, 0.55).mix(Rgb::BLACK, 0.06)
        } else {
            k.chassis.mix(Rgb::WHITE, 0.13)
        };
        let item_sel = item.mix(k.accent, if light { 0.26 } else { 0.22 });
        let peaks = if light {
            k.text.mix(Rgb::BLACK, 0.2)
        } else {
            k.text.mix(Rgb::WHITE, 0.25)
        };
        let peaks_sel = if light {
            k.accent.mix(Rgb::BLACK, 0.3)
        } else {
            k.accent.mix(Rgb::WHITE, 0.15)
        };
        let cool = {
            // Nord's frost and other cool accents are kept; warm themes get
            // a muted steel blue that does not fight the amber.
            let f = theme.focus;
            if f.2 as i32 > f.0 as i32 + 20 && f.saturation() > 0.2 {
                f
            } else if light {
                Rgb(70, 110, 140)
            } else {
                Rgb(120, 160, 190)
            }
        };
        Pal {
            k,
            theme,
            label: label.to_string(),
            slug: slug.to_string(),
            source: source.to_string(),
            light,
            arrange,
            lane_a,
            lane_b,
            lane_sel,
            grid,
            grid_bar,
            tcp,
            tcp_sel,
            mcp,
            mcp_sel,
            window,
            window_text: k.text,
            edit_bg: k.inset,
            item,
            item_sel,
            peaks,
            peaks_sel,
            rec: Rgb(226, 64, 52),
            solo: k.accent.mix(Rgb(250, 210, 90), 0.35),
            mute: k.warn,
            cool,
            vintage: false,
            studio: false,
            studio_wood: false,
            wood: None,
            local_layout: false,
        }
    }

    /// The same palette for the Vintage variant.
    pub fn vintage(mut self) -> Pal {
        self.vintage = true;
        self
    }

    /// The same theme for NIRUX Studio: flat tonal layers instead of the
    /// brushed chassis. The window is the deepest layer around the views,
    /// the track and mixer panels one step up, the arrange view a calm
    /// field between them; text, accent and every derived colour follow
    /// the NIRUX theme as in the other variants.
    pub fn studio(mut self) -> Pal {
        use signal::*;
        let k = self.k;
        let bg = self.theme.background;
        let light = self.light;
        self.studio = true;
        if light {
            self.window = bg.mix(Rgb::BLACK, 0.06);
            self.tcp = bg.mix(Rgb::WHITE, 0.30);
            self.arrange = bg.mix(Rgb::WHITE, 0.62);
            self.lane_b = self.arrange.mix(Rgb::BLACK, 0.022);
            self.item = bg.mix(Rgb::BLACK, 0.10);
            self.edit_bg = bg.mix(Rgb::WHITE, 0.75);
        } else {
            self.window = k.chassis.mix(Rgb::BLACK, 0.30);
            self.tcp = k.chassis.mix(Rgb::WHITE, 0.035);
            self.arrange = k.chassis.mix(Rgb::BLACK, 0.40);
            self.lane_b = self.arrange.mix(Rgb::WHITE, 0.018);
            self.item = k.chassis.mix(Rgb::WHITE, 0.11);
            self.edit_bg = k.chassis.mix(Rgb::BLACK, 0.45);
        }
        self.lane_a = self.arrange;
        self.lane_sel = self.lane_a.mix(k.accent, if light { 0.09 } else { 0.06 });
        self.grid = lift(self.arrange, light, if light { 0.11 } else { 0.10 });
        self.grid_bar = lift(self.arrange, light, if light { 0.24 } else { 0.22 });
        self.tcp_sel = self.tcp.mix(k.accent, if light { 0.09 } else { 0.06 });
        self.mcp = self.tcp;
        self.mcp_sel = self.tcp_sel;
        self.item_sel = self.item.mix(k.accent, if light { 0.24 } else { 0.20 });
        self.rec = RED;
        self.solo = YELLOW;
        self.mute = ORANGE;
        self
    }

    /// NIRUX Studio Wood: NIRUX Studio with narrow wood cheeks at the ends
    /// of the transport and the master strip and a thin wood rail under
    /// each mixer strip's name, in the wood of the NIRUX AUDIO plugins'
    /// cheeks. With `None` ("off") it is drawn exactly like Studio.
    pub fn studio_wood(self, wood: Option<Wood>) -> Pal {
        let mut p = self.studio();
        p.studio_wood = true;
        p.wood = wood;
        p
    }

    /// The palette for a choice.
    pub fn resolve(choice: &Choice) -> Pal {
        match choice {
            Choice::Current => {
                let r = theme::resolve("auto");
                Pal::from_theme(r.colors, &r.label, "current", r.source)
            }
            Choice::Named(name) => {
                let b = theme::builtin(name).unwrap_or(&BUILTINS[0]);
                Pal::from_theme(
                    b.theme(),
                    b.label,
                    name.trim_start_matches("niru-"),
                    "builtin",
                )
            }
        }
    }
}

/// The NIRUX themes the generator offers by name, and their file labels.
pub const THEMES: &[(&str, &str)] = &[
    ("noir", "Noir"),
    ("nord", "Nord"),
    ("satie", "Satie"),
    ("carl-larsson", "Carl Larsson"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices() {
        assert_eq!(Choice::parse("current").unwrap(), Choice::Current);
        assert_eq!(
            Choice::parse("Noir").unwrap(),
            Choice::Named("niru-noir".into())
        );
        assert_eq!(
            Choice::parse("niru-carl-larsson").unwrap(),
            Choice::Named("niru-carl-larsson".into())
        );
        assert!(Choice::parse("solarized").is_err());
    }

    #[test]
    fn noir_is_dark_with_amber_and_carl_larsson_is_light() {
        let n = Pal::resolve(&Choice::Named("niru-noir".into()));
        assert!(!n.light);
        assert_eq!(n.k.accent, Rgb(232, 168, 72));
        assert!(n.arrange.luma() < 0.12);
        let c = Pal::resolve(&Choice::Named("niru-carl-larsson".into()));
        assert!(c.light);
        assert!(c.arrange.luma() > 0.7);
        for (slug, _) in THEMES {
            let p = Pal::resolve(&Choice::parse(slug).unwrap());
            let contrast = (p.window_text.luma() - p.window.luma()).abs();
            assert!(contrast > 0.4, "{slug}: text on window {contrast}");
            let peaks = (p.peaks.luma() - p.item.luma()).abs();
            assert!(peaks > 0.45, "{slug}: peaks on items {peaks}");
            // Items must stand off the empty lanes.
            let item = (p.item.luma() - p.lane_a.luma()).abs();
            assert!(item > 0.09, "{slug}: items on lanes {item}");
        }
    }
}
