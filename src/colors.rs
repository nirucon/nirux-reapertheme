//! The `.ReaperTheme` file: every colour key of REAPER 7 set from the
//! palette, and the fonts. Colours are written as REAPER stores them,
//! 0x00BBGGRR; draw modes are 0x20000 + alpha * 256 + blend mode.
use crate::palette::Pal;
use niruaudio::gui::theme::Rgb;

static KEYS: &str = include_str!("../assets/keys.txt");

/// A key of the colour section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    pub name: String,
    /// A draw mode or switch with REAPER's value.
    pub value: Option<i64>,
    /// A high byte REAPER keeps on a colour.
    pub flag: Option<u8>,
}

/// The colour keys of REAPER 7 in REAPER's order.
pub fn keys() -> Vec<Key> {
    KEYS.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            if let Some((k, f)) = l.split_once(" flag=") {
                Key {
                    name: k.trim().to_string(),
                    value: None,
                    flag: u8::from_str_radix(f.trim(), 16).ok(),
                }
            } else if let Some((k, v)) = l.split_once('=') {
                Key {
                    name: k.trim().to_string(),
                    value: v.trim().parse().ok(),
                    flag: None,
                }
            } else {
                Key {
                    name: l.to_string(),
                    value: None,
                    flag: None,
                }
            }
        })
        .collect()
}

pub fn bgr(c: Rgb) -> i64 {
    c.0 as i64 | (c.1 as i64) << 8 | (c.2 as i64) << 16
}

/// A draw mode: blend mode (0 normal, 1 add, ...) and opacity 0..1.
pub fn mode(blend: i64, alpha: f32) -> i64 {
    0x20000 + ((alpha.clamp(0.0, 1.0) * 256.0).round() as i64) * 256 + blend
}

fn hue(i: usize, n: usize, sat: f32, val: f32) -> Rgb {
    let h = (i as f32 / n.max(1) as f32) * 360.0;
    let c = val * sat;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = val - c;
    let (r, g, b) = match (h / 60.0) as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let f = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Rgb(f(r), f(g), f(b))
}

/// NIRUX Studio's own colours where it differs from the other variants:
/// flat chrome, the smooth green to red meters, the track colour stripe.
fn studio_color(key: &str, p: &Pal) -> Option<Rgb> {
    use crate::draw::studio::{meter_bg, tones};
    use crate::palette::signal::*;
    let k = &p.k;
    let t = tones(p);
    let darker = |c: Rgb, a: f32| c.mix(Rgb::BLACK, a);
    let ruler = if p.light {
        p.window.mix(Rgb::WHITE, 0.25)
    } else {
        p.window.mix(Rgb::WHITE, 0.02)
    };
    Some(match key {
        // Meters: REAPER's own smooth gradient, solid (not interlaced).
        "col_vudoint" => Rgb::BLACK,
        "col_vubot" => GREEN,
        "col_vumid" => YELLOW,
        "col_vutop" => RED,
        "col_vuclip" => RED,
        "col_vuintcol" => meter_bg(p),
        "col_vuind1" => k.label,
        "col_vuind2" => GREEN,
        "col_vuind3" => YELLOW,
        "col_vuind4" => RED,
        "vu_gr_bgcol" => meter_bg(p),
        "vu_gr_fgcol" => k.accent,
        // Under the opaque panels only the stripe shows: the accent for a
        // selected track without a colour, a quiet tone otherwise.
        "col_seltrack" => k.accent,
        "col_seltrack2" => t.panel.mix(t.text, if p.light { 0.22 } else { 0.16 }),
        // Flat chrome.
        "col_main_3dhl" | "io_3dhl" => p.window.mix(Rgb::WHITE, if p.light { 0.2 } else { 0.04 }),
        "col_main_3dsh" | "io_3dsh" => darker(p.window, if p.light { 0.12 } else { 0.3 }),
        "col_main_editbk" | "col_transport_editbk" => p.edit_bg,
        "col_trans_bg" => p.window,
        "col_trans_fg" => k.text,
        "col_buttonbg" => t.raised,
        "col_toolbar_text" => k.label.mix(k.text, 0.4),
        "col_toolbar_text_on" => k.accent,
        "col_toolbar_frame" => p.window,
        "col_tracklistbg" => p.window,
        "col_tl_bg" => ruler,
        "col_tl_bgsel" => k.accent,
        "marker_lane_bg" | "region_lane_bg" | "ts_lane_bg" => ruler,
        "docker_bg" => p.window,
        "docker_unselface" => p.window,
        "docker_selface" => t.raised,
        "docker_shadow" => darker(p.window, 0.3),
        // Mixer lists.
        "mcp_sends_muted" | "mcp_fx_bypassed" | "mcp_fxparm_bypassed" => k.label.mix(RED, 0.35),
        "mcp_fx_offlined" | "mcp_fxparm_offlined" => RED,
        // The MIDI editor: the same piano as the pictures.
        "midi_pkey1" => Rgb(238, 236, 232).mix(p.theme.foreground, 0.04),
        "midi_pkey2" => Rgb(38, 39, 42).mix(p.theme.background, 0.2),
        "midi_pkey3" => k.accent,
        "midi_rulerbg" | "midi_leftbg" => ruler,
        "midi_ccbut" => t.raised,
        "midi_endpt" => RED,
        "wiring_recbg" => RED.mix(k.chassis, 0.6),
        "wiring_recitem" | "wiring_recinputwire" | "wiring_recinput" => RED,
        "wiring_pin_disconnected" | "linkedlane_unsynced" | "pinned_track_gap_unreachable" => RED,
        _ => return None,
    })
}

/// The colour of a key from the palette, or None for a key the palette
/// does not decide (the caller keeps or maps the old value).
pub fn color_of(key: &str, p: &Pal) -> Option<Rgb> {
    if p.studio {
        if let Some(c) = studio_color(key, p) {
            return Some(c);
        }
    }
    let k = &p.k;
    let darker = |c: Rgb, t: f32| c.mix(Rgb::BLACK, t);
    let toward_text = |c: Rgb, t: f32| c.mix(k.text, t);
    let env_colors = [
        k.accent,                       // volume
        k.accent.mix(Rgb::WHITE, 0.25), // volume pre-FX
        p.cool,                         // pan
        p.cool.mix(Rgb::WHITE, 0.2),    // pan pre-FX
        Rgb(132, 176, 120),             // width
        Rgb(150, 190, 140),             // width pre-FX
        k.text,                         // tempo
        Rgb(190, 140, 200),             // send volume
        Rgb(150, 130, 200),             // send pan
        Rgb(200, 120, 160),             // send volume 2
        Rgb(130, 170, 200),             // send pan 2
        Rgb(210, 150, 100),             // hardware send volume
        Rgb(170, 150, 110),             // hardware send pan
        Rgb(110, 190, 180),             // FX parameter 1
        Rgb(200, 180, 90),              // FX parameter 2
        Rgb(180, 120, 110),             // FX parameter 3
    ];
    let c = match key {
        // Window chrome.
        "col_main_bg2" | "col_main_bg" | "windowtab_bg" | "col_mixerbg" => p.window,
        "col_main_text2" | "col_main_text" | "io_text" => p.window_text,
        "col_main_textshadow" => {
            if p.light {
                Rgb::WHITE.mix(p.window, 0.3)
            } else {
                darker(p.window, 0.6)
            }
        }
        "col_main_3dhl" | "io_3dhl" => p.window.mix(Rgb::WHITE, if p.light { 0.4 } else { 0.10 }),
        "col_main_3dsh" | "io_3dsh" => darker(p.window, if p.light { 0.25 } else { 0.45 }),
        "col_main_resize2" | "col_main_resize" => darker(p.window, 0.3),
        "col_main_editbk" => p.edit_bg,
        "col_transport_editbk" => k.lcd_bg,
        "col_toolbar_text" => k.label.mix(k.text, 0.4),
        "col_toolbar_text_on" => p.solo,
        "col_toolbar_frame" => darker(p.window, 0.35),
        "toolbararmed_color" => p.rec,
        "col_buttonbg" => k.chassis,
        // Lists.
        "genlist_bg" | "midieditorlist_bg" | "midieditorlist_bg2" => p.edit_bg,
        "genlist_fg" | "midieditorlist_fg" | "midieditorlist_fg2" => k.text,
        "genlist_grid" | "midieditorlist_grid" => p.edit_bg.mix(k.label, 0.18),
        "genlist_selbg" | "midieditorlist_selbg" | "midieditorlist_selbg2" => {
            p.edit_bg.mix(k.accent, 0.45)
        }
        "genlist_selfg" | "midieditorlist_selfg" | "midieditorlist_selfg2" => {
            if p.light {
                Rgb::BLACK
            } else {
                Rgb::WHITE
            }
        }
        "genlist_seliabg" | "midieditorlist_seliabg" => p.edit_bg.mix(k.label, 0.25),
        "genlist_seliafg" | "midieditorlist_seliafg" => k.text,
        "genlist_hilite" => k.accent,
        "genlist_hilite_sel" => k.accent.mix(Rgb::WHITE, 0.4),
        // Track panels and the mixer.
        "col_tcp_text" | "col_tcp_textsel" => k.text,
        // Under the half transparent panel pictures.
        "col_seltrack" => p.tcp.mix(k.accent, if p.light { 0.30 } else { 0.24 }),
        "col_seltrack2" => p.tcp_sel,
        "tcplocked_color" => k.label,
        "col_tracklistbg" => darker(p.window, 0.15),
        "col_arrangebg" => p.arrange,
        "arrange_vgrid" => p.grid,
        "col_fadearm" => k.accent,
        "col_fadearm2" => darker(k.accent, 0.5),
        "col_fadearm3" => k.accent.mix(Rgb::WHITE, 0.4),
        // Timeline and transport.
        "col_tl_fg" => k.text,
        "col_tl_fg2" => k.label,
        "col_tl_bg" => darker(p.window, if p.light { 0.05 } else { 0.2 }),
        "col_tl_bgsel" => k.accent,
        "col_tl_bgsel2" => p.cool,
        "col_trans_bg" => k.chassis,
        "col_trans_fg" => k.lcd_on,
        "playrate_edited" => k.accent,
        "selitem_dot" | "selitem_tag" | "activetake_tag" => k.accent,
        // Items.
        "col_mi_label" | "col_mi_label_float" => k.text.mix(p.item, 0.1),
        "col_mi_label_sel" | "col_mi_label_float_sel" => {
            if p.light {
                Rgb::BLACK
            } else {
                Rgb::WHITE
            }
        }
        "col_mi_bg" => p.item,
        "col_mi_bg2" => p.item.mix(Rgb::BLACK, 0.06),
        "col_tr1_itembgsel" | "col_tr2_itembgsel" => p.item_sel,
        "col_tr1_peaks" | "col_tr2_peaks" => p.peaks,
        "col_tr1_ps2" | "col_tr2_ps2" => p.peaks_sel,
        "col_peaksedge" | "col_peaksedge2" => p.peaks.mix(p.item, 0.5),
        "col_peaksedgesel" | "col_peaksedgesel2" => p.peaks_sel.mix(Rgb::WHITE, 0.3),
        "col_peaksfade" | "col_peaksfade1" => k.accent,
        "col_peaksfade2" => p.cool,
        "col_mi_fades" => k.text,
        "fadezone_color" => darker(k.accent, 0.3),
        "fadearea_color" => k.accent,
        "col_mi_fade2" => p.cool,
        "item_grouphl" => p.cool,
        "col_offlinetext" => p.rec,
        "col_stretchmarker" => k.label,
        "col_stretchmarker_h0" => k.text,
        "col_stretchmarker_h1" => k.accent,
        "col_stretchmarker_h2" => p.cool,
        "col_stretchmarker_b" => Rgb::BLACK,
        "col_stretchmarkerm" => k.accent,
        "col_stretchmarker_text" => k.text,
        "col_stretchmarker_tm" => p.cool,
        "take_marker" => k.accent,
        "take_marker_sel" => k.accent.mix(Rgb::WHITE, 0.4),
        "auto_item_unsel" => p.cool.mix(p.arrange, 0.4),
        // Lanes.
        "col_tr1_bg" => p.lane_a,
        "col_tr2_bg" => p.lane_b,
        "selcol_tr1_bg" | "selcol_tr2_bg" => p.lane_sel,
        "track_lane_tabcol" => k.label,
        "track_lanesolo_tabcol" => p.solo,
        "track_lanesolo_text" => k.text,
        "track_lane_gutter" => darker(p.arrange, 0.2),
        "col_tr1_divline" | "col_tr2_divline" => {
            if p.light {
                darker(p.arrange, 0.18)
            } else {
                darker(p.arrange, 0.6)
            }
        }
        "col_envlane1_divline" | "col_envlane2_divline" => {
            if p.light {
                darker(p.arrange, 0.12)
            } else {
                darker(p.arrange, 0.45)
            }
        }
        "mute_overlay_col" | "inactive_take_overlay_col" => {
            if p.light {
                Rgb(200, 196, 188)
            } else {
                Rgb(8, 8, 9)
            }
        }
        "locked_overlay_col" => k.label,
        "marquee_fill" | "marquee_outline" => k.text,
        "marqueezoom_fill" | "marqueezoom_outline" => k.accent,
        "areasel_fill" | "areasel_outline" => p.cool,
        "linkedlane_fill" | "linkedlane_outline" => p.cool,
        "linkedlane_unsynced" => p.rec,
        "mouseitem_color" => k.text,
        "pinned_track_gap" => darker(p.window, 0.3),
        "pinned_track_gap_unreachable" => p.rec,
        // Cursors and grid.
        "col_cursor" | "col_cursor2" => k.accent,
        "playcursor_color" => {
            if p.light {
                Rgb(30, 28, 26)
            } else {
                Rgb(236, 232, 224)
            }
        }
        // REAPER: gridlines2 starts a measure, gridlines3 a beat, and
        // gridlines is in between beats.
        "col_gridlines2" => p.grid_bar,
        "col_gridlines3" => p.grid,
        "col_gridlines" => p.grid.mix(p.arrange, 0.5),
        "guideline_color" => p.cool,
        // Markers and regions.
        "marker" => k.accent,
        "region" => p.cool,
        "marker_lane_bg" | "region_lane_bg" | "ts_lane_bg" => {
            darker(p.window, if p.light { 0.03 } else { 0.12 })
        }
        "marker_lane_text" | "region_lane_text" | "ts_lane_text" => k.text,
        "marker_edge" => k.accent,
        "marker_edge_sel" => k.accent.mix(Rgb::WHITE, 0.4),
        "region_edge" => p.cool,
        "region_edge_sel" => p.cool.mix(Rgb::WHITE, 0.4),
        "col_tsigmark" => k.label,
        "timesig_sel_bg" => k.accent,
        // Routing.
        "col_routinghl1" => k.text,
        "col_routinghl2" => k.accent,
        "col_routingact" => p.cool,
        // Meters: amber like the plugins' LEDs (interlaced like LED
        // segments; any value but 0 turns that on), red at the top. The
        // Vintage meters are a solid backlit face.
        "col_vudoint" => {
            if p.vintage {
                Rgb::BLACK
            } else {
                darker(k.lcd_bg, 0.3)
            }
        }
        "col_vuclip" => p.rec,
        "col_vutop" if p.vintage => k.needle_red,
        "col_vumid" if p.vintage => Rgb(112, 58, 30),
        "col_vubot" if p.vintage => k.ink,
        "col_vuintcol" if p.vintage => k.vu_top.mix(k.vu_bottom, 0.3),
        "col_vutop" => Rgb(240, 110, 60),
        "col_vumid" => k.accent,
        "col_vubot" => darker(k.accent, 0.25),
        "col_vuintcol" => k.lcd_bg,
        "col_vumidi" => p.cool,
        "col_vuind1" => k.label,
        "col_vuind2" => darker(k.accent, 0.5),
        "col_vuind3" => k.accent,
        "col_vuind4" => p.rec,
        "vu_gr_bgcol" => k.lcd_bg,
        "vu_gr_fgcol" => k.accent,
        "mcp_sends_normal" | "mcp_fx_normal" | "mcp_fxparm_normal" => k.text,
        "mcp_sends_muted" | "mcp_fx_bypassed" | "mcp_fxparm_bypassed" => k.label.mix(p.rec, 0.4),
        "mcp_send_midihw" => p.cool,
        "mcp_sends_levels" => darker(k.accent, 0.35),
        "mcp_fx_offlined" | "mcp_fxparm_offlined" => p.rec,
        "tcp_list_scrollbar" | "mcp_list_scrollbar" => k.label,
        "tcp_list_scrollbar_mouseover" | "mcp_list_scrollbar_mouseover" => k.text,
        // The MIDI editor.
        "midi_rulerbg" | "midi_leftbg" => darker(p.window, if p.light { 0.04 } else { 0.15 }),
        "midi_rulerfg" => k.text,
        // The same order in the MIDI editor: 2 measure, 3 beat, 1 between.
        "midi_grid2" => p.grid_bar,
        "midi_grid3" => p.grid,
        "midi_grid1" => p.grid.mix(p.arrange, 0.4),
        "midi_trackbg1" => p.arrange,
        "midi_trackbg2" => p.lane_b.mix(Rgb::BLACK, if p.light { 0.05 } else { 0.12 }),
        "midi_trackbg_outer1" => darker(p.arrange, 0.2),
        "midi_trackbg_outer2" => darker(p.arrange, 0.28),
        "midi_selpitch1" | "midi_selpitch2" => p.lane_sel,
        "midi_selbg" => p.cool,
        "midi_gridhc" => p.grid_bar,
        "midi_gridh" => p.grid,
        "midi_ccbut" => k.chassis,
        "midi_ccbut_text" => k.text,
        "midi_ccbut_arrow" => k.label,
        "midioct" | "midioct_inline" => p.grid_bar,
        "midi_inline_trackbg1" => p.lane_a,
        "midi_inline_trackbg2" => p.lane_b,
        "midi_endpt" => p.rec,
        "midi_notebg" => darker(p.arrange, 0.5),
        "midi_notefg" => k.accent,
        "midi_notemute" => k.label.mix(p.arrange, 0.5),
        "midi_notemute_sel" => k.label,
        "midi_itemctl" => k.label,
        "midi_ofsn" => k.label,
        "midi_ofsnsel" => k.accent,
        "midi_editcurs" => k.accent,
        "midi_pkey1" => Rgb(226, 222, 212).mix(k.vu_top, 0.3),
        "midi_pkey2" => Rgb(26, 26, 28),
        "midi_pkey3" => k.accent,
        "midi_noteon_flash" => k.accent.mix(Rgb::WHITE, 0.3),
        "midifont_col_light_unsel" | "midifont_col_light" => Rgb(240, 236, 228),
        "midifont_col_dark_unsel" | "midifont_col_dark" => Rgb(20, 18, 16),
        "score_bg" => Rgb(242, 238, 228),
        "score_fg" => Rgb(28, 26, 24),
        "score_sel" => k.accent,
        "score_timesel" => p.cool,
        "score_loop" => p.cool,
        // Media explorer.
        "col_explorer_sel" | "col_explorer_seledge" => k.accent,
        "explorer_grid" => p.grid,
        "explorer_pitchtext" => k.text,
        // Docker.
        "docker_shadow" => darker(p.window, 0.5),
        "docker_selface" => k.chassis_hi,
        "docker_unselface" => darker(p.window, 0.1),
        "docker_text" => k.label,
        "docker_text_sel" => k.text,
        "docker_bg" => p.window,
        // Routing view.
        "wiring_grid2" => p.grid,
        "wiring_grid" => p.grid_bar,
        "wiring_border" => k.label,
        "wiring_tbg" => k.chassis,
        "wiring_ticon" => k.text,
        "wiring_recbg" => p.rec.mix(k.chassis, 0.6),
        "wiring_recitem" => p.rec,
        "wiring_media" => p.cool,
        "wiring_recv" | "wiring_send" => k.accent,
        "wiring_fader" => k.text,
        "wiring_parent" | "wiring_parentwire_border" => k.label,
        "wiring_parentwire_master" => k.accent,
        "wiring_parentwire_folder" => p.cool,
        "wiring_pin_normal" => k.label,
        "wiring_pin_connected" => k.accent,
        "wiring_pin_disconnected" => p.rec,
        "wiring_horz_col" => k.label,
        "wiring_sendwire" => k.accent,
        "wiring_hwoutwire" => p.cool,
        "wiring_recinputwire" => p.rec,
        "wiring_hwout" => p.cool,
        "wiring_recinput" => p.rec,
        "wiring_activity" => k.accent.mix(Rgb::WHITE, 0.3),
        "autogroup" => k.text,
        // Envelopes.
        "env_trim_vol" => toward_text(k.accent, 0.4),
        "env_track_mute" => p.rec.mix(k.label, 0.3),
        "env_sends_mute" => Rgb(170, 120, 150),
        "env_item_vol" => k.accent,
        "env_item_pan" => p.cool,
        "env_item_mute" => p.rec.mix(k.label, 0.3),
        "env_item_pitch" => Rgb(132, 176, 120),
        _ => {
            if let Some(n) = key
                .strip_prefix("col_env")
                .and_then(|n| n.parse::<usize>().ok())
            {
                let c = env_colors[(n.max(1) - 1) % env_colors.len()];
                return Some(if p.light { c.mix(Rgb::BLACK, 0.25) } else { c });
            }
            if let Some(n) = key
                .strip_prefix("group_")
                .and_then(|n| n.parse::<usize>().ok())
            {
                // Muted hues around the wheel, starting at the amber.
                let i = (n * 7 + 1) % 64;
                return Some(hue(i, 64, 0.45, if p.light { 0.62 } else { 0.82 }));
            }
            return None;
        }
    };
    Some(c)
}

/// The draw mode of a key, when the theme changes REAPER's.
pub fn mode_of(key: &str, p: &Pal) -> Option<i64> {
    Some(match key {
        "col_gridlines2dm" => mode(0, if p.light { 0.55 } else { 0.70 }),
        "col_gridlines3dm" => mode(0, if p.light { 0.45 } else { 0.55 }),
        "col_gridlines1dm" => mode(0, 0.3),
        "playcursor_drawmode" => mode(0, 0.8),
        "areasel_drawmode" => mode(1, 0.12),
        "marquee_drawmode" => mode(0, 0.25),
        "timesel_drawmode" => mode(0, if p.light { 0.16 } else { 0.11 }),
        "midi_griddm2" => mode(0, 0.55),
        "midi_griddm3" => mode(0, 0.4),
        "midi_griddm1" => mode(0, 0.22),
        _ => return None,
    })
}

/// The colour section text for a palette. `extra` lists keys from a
/// source theme that REAPER 7 does not define, with values already mapped.
pub fn color_section(p: &Pal, extra: &[(String, i64)]) -> String {
    let mut out = String::from("[color theme]\n");
    for k in keys() {
        let v = if let Some(v) = k.value {
            mode_of(&k.name, p).unwrap_or(v)
        } else {
            let c = color_of(&k.name, p).unwrap_or(p.k.label);
            let mut v = bgr(c);
            if let Some(f) = k.flag {
                if f == 0x80 {
                    v |= 0x8000_0000;
                    v -= 1 << 32;
                }
            }
            v
        };
        out.push_str(&format!("{}={}\n", k.name, v));
    }
    for (k, v) in extra {
        out.push_str(&format!("{k}={v}\n"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::{Choice, Pal};

    #[test]
    fn every_reaper7_key_has_a_value() {
        let p = Pal::resolve(&Choice::Named("niru-noir".into()));
        let ks = keys();
        assert!(ks.len() > 370, "{}", ks.len());
        for k in &ks {
            if k.value.is_none() {
                assert!(color_of(&k.name, &p).is_some(), "no colour for {}", k.name);
            }
        }
        let text = color_section(&p, &[]);
        for k in &ks {
            assert!(text.contains(&format!("\n{}=", k.name)), "{}", k.name);
        }
    }

    #[test]
    fn encodings() {
        assert_eq!(bgr(Rgb(0x46, 0xb9, 0xfe)), 0xfeb946);
        assert_eq!(mode(0, 0.75), 0x2c000);
        assert_eq!(mode(1, 0.0), 0x20001);
    }
}

#[cfg(test)]
mod grid_order {
    // REAPER's key order (from its own colour table): gridlines2 starts a
    // measure, gridlines3 a beat, gridlines is in between. The measure must
    // be the strongest line, so the start of a bar is clear.
    #[test]
    fn measure_lines_are_strongest() {
        use crate::generate::Variant;
        for (name, _) in crate::palette::THEMES {
            for v in Variant::ALL {
                let base =
                    crate::palette::Pal::resolve(&crate::palette::Choice::parse(name).unwrap());
                let p = v.apply(&base);
                let a = |k: &str| (super::mode_of(k, &p).unwrap() >> 8) & 0xFFFF;
                assert!(a("col_gridlines2dm") > a("col_gridlines3dm"));
                assert!(a("col_gridlines3dm") > a("col_gridlines1dm"));
                assert!(a("midi_griddm2") > a("midi_griddm3"));
                assert!(a("midi_griddm3") > a("midi_griddm1"));
                // And the colours: the measure line stands out most.
                let d = |k: &str| {
                    let c = super::color_of(k, &p).unwrap();
                    (c.luma() - p.arrange.luma()).abs()
                };
                assert!(d("col_gridlines2") > d("col_gridlines3"));
                assert!(d("col_gridlines3") > d("col_gridlines"));
                assert!(d("midi_grid2") > d("midi_grid3"));
                assert!(d("midi_grid3") > d("midi_grid1"));
            }
        }
    }

    #[test]
    fn studio_has_every_colour_in_dark_and_light() {
        use crate::generate::Variant;
        for (name, _) in crate::palette::THEMES {
            let base = crate::palette::Pal::resolve(&crate::palette::Choice::parse(name).unwrap());
            let p = Variant::Studio.apply(&base);
            for k in super::keys() {
                if k.value.is_none() {
                    assert!(super::color_of(&k.name, &p).is_some(), "{name}: {}", k.name);
                }
            }
            assert_eq!(
                super::color_of("col_vudoint", &p),
                Some(niruaudio::gui::theme::Rgb::BLACK)
            );
            assert_eq!(super::color_of("col_seltrack", &p), Some(p.k.accent));
        }
    }
}
