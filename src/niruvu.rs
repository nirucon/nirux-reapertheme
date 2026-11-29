//! NIRUVU: a needle VU meter as a JSFX, drawn like the VU of the NIRUX
//! AUDIO plugins, with an embedded UI for the mixer and the track panel,
//! and the ReaScripts that put it on tracks.
use crate::palette::Pal;
use niruaudio::gui::theme::Rgb;

static JSFX: &str = include_str!("../assets/niruvu.jsfx");

/// The scripts in `Scripts/NIRUX`, by file name.
pub const SCRIPTS: &[(&str, &str)] = &[
    (
        "NIRUX - Toggle NIRUVU on selected tracks.lua",
        include_str!("../assets/niruvu_toggle.lua"),
    ),
    (
        "NIRUX - Add NIRUVU to all tracks.lua",
        include_str!("../assets/niruvu_add_all.lua"),
    ),
    (
        "NIRUX - Remove NIRUVU from all tracks.lua",
        include_str!("../assets/niruvu_remove_all.lua"),
    ),
];

static COMMON: &str = include_str!("../assets/niruvu_common.lua");

/// A script's text, with the shared functions in it.
pub fn script(template: &str) -> String {
    template.replace("{COMMON}\n", COMMON)
}

/// Where the effect goes in a resource folder.
pub const JSFX_PATH: &str = "Effects/NIRUX/niruvu.jsfx";

fn rgb(c: Rgb) -> String {
    format!("{}, {}, {}", c.0, c.1, c.2)
}

/// The 8x8 letters of the kit for the characters the meter writes.
fn font() -> String {
    let mut out = String::new();
    for ch in ' '..='Z' {
        let g = niruaudio::gui::retro::glyph(ch);
        if g.iter().all(|&b| b == 0) {
            continue;
        }
        let base = ch as u32 * 8;
        let rows: Vec<String> = g
            .iter()
            .enumerate()
            .filter(|(_, &b)| b != 0)
            .map(|(i, b)| format!("FONT[{}]={b};", base + i as u32))
            .collect();
        out.push_str(&rows.join(" "));
        out.push('\n');
    }
    out
}

/// The JSFX text with the theme's colours.
pub fn jsfx(p: &Pal) -> String {
    let k = &p.k;
    let panel = if p.light {
        k.chassis.mix(Rgb::BLACK, 0.55)
    } else {
        k.chassis.mix(Rgb::BLACK, 0.2)
    };
    let text = if p.light { Rgb(236, 232, 224) } else { k.text };
    let label = if p.light { Rgb(206, 200, 190) } else { k.label };
    JSFX.replace("{VERSION}", env!("CARGO_PKG_VERSION"))
        .replace("{FONT}\n", &font())
        .replace("{VU_TOP}", &rgb(k.vu_top))
        .replace("{VU_BOT_R}", &k.vu_bottom.0.to_string())
        .replace("{VU_BOT_G}", &k.vu_bottom.1.to_string())
        .replace("{VU_BOT_B}", &k.vu_bottom.2.to_string())
        .replace("{INK}", &rgb(k.ink))
        .replace("{RED}", &rgb(k.needle_red))
        .replace("{PANEL}", &rgb(panel))
        .replace("{TEXT}", &rgb(text))
        .replace("{LABEL}", &rgb(label))
        .replace("{ACCENT}", &rgb(k.accent))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::Choice;

    #[test]
    fn jsfx_has_no_tokens_and_keeps_its_sliders() {
        for t in ["noir", "carl-larsson"] {
            let s = jsfx(&Pal::resolve(&Choice::parse(t).unwrap()));
            assert!(!s.contains('{') || !s.contains("{VU"), "token left");
            for tok in ["{INK}", "{RED}", "{PANEL}", "{FONT}", "{ACCENT}"] {
                assert!(!s.contains(tok), "{tok}");
            }
            assert!(s.starts_with("desc:NIRUVU"));
            // Projects store slider values by position: these must not move.
            assert!(s.contains("slider1:ref_db=-18<"));
            assert!(s.contains("slider2:needles=0<"));
            assert!(s.contains("slider3:lamp_db=-1<"));
            assert!(s.contains("FONT[632]")); // 'O' row 0
        }
    }
}
