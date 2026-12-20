//! Deterministic acceptance tests for F011 (Quiet Dusk horizon sun redesign).

use ezeyes::config::Config;
use ezeyes::ui::hero::{ANIM_MS, anim_tone, hero_visual, sun_elevation};
use ezeyes::ui::horizon_presets::preset_items;
use ezeyes::ui::slider_track::{brightness_stops, warmth_stops};
use ezeyes::ui::view::WINDOW_SIZE;
use ezeyes::ui::{Msg, State, update};
use ezeyes_core::{Preset, Tone, kelvin_to_rgb};
use std::path::Path;

// AC1: Sun color matches core LUT; elevation rises/sinks with warmth & brightness; glow dims when paused.
#[test]
fn hero_visual_color_elevation_and_glow() {
    let day = hero_visual(Tone::DAY, true);
    let evening = hero_visual(Tone::EVENING, true);
    let late = hero_visual(Tone::LATE_NIGHT, true);
    let paused = hero_visual(Tone::EVENING, false);

    for (tone, vis) in [
        (Tone::DAY, day),
        (Tone::EVENING, evening),
        (Tone::LATE_NIGHT, late),
    ] {
        let exp = kelvin_to_rgb(tone.kelvin());
        for (got, want) in [vis.rgb[0], vis.rgb[1], vis.rgb[2]].into_iter().zip(exp) {
            assert!(
                (got - want).abs() <= 1e-3,
                "tone {}: {got} vs {want}",
                tone.kelvin()
            );
        }
        assert!((0.0..=1.0).contains(&vis.elevation));
        assert!((0.0..=1.0).contains(&vis.glow));
    }
    assert!(day.elevation > evening.elevation);
    assert!(evening.elevation > late.elevation);
    assert!(day.glow > evening.glow);
    assert!(evening.glow > late.glow);
    assert!(paused.glow < evening.glow);

    // Explicit horizon-setting progression driven purely by warmth.
    let e_day = sun_elevation(Tone::DAY.kelvin());
    let e_soft = sun_elevation(Tone::SOFT.kelvin());
    let e_eve = sun_elevation(Tone::EVENING.kelvin());
    let e_night = sun_elevation(Tone::NIGHT.kelvin());
    let e_late = sun_elevation(Tone::LATE_NIGHT.kelvin());
    assert!(e_day > e_soft && e_soft > e_eve && e_eve > e_night && e_night > e_late);
    assert!(e_day >= 0.95, "Day should sit fully above horizon");
    assert!(
        (0.35..=0.58).contains(&e_eve),
        "Evening should be roughly half-set: {e_eve}"
    );
    assert!(
        e_late > 0.0 && e_late <= 0.22,
        "Late night should be a low sliver: {e_late}"
    );
}

// AC2: Sun rise/set animation interpolates smoothly in mireds and respects reduced motion.
#[test]
fn hero_animation_interpolates_and_respects_reduced_motion() {
    assert_eq!(ANIM_MS, 250);
    assert_eq!(anim_tone(Tone::DAY, Tone::NIGHT, 0, ANIM_MS), Tone::DAY);
    let mid = anim_tone(Tone::DAY, Tone::NIGHT, ANIM_MS / 2, ANIM_MS);
    assert!(mid.kelvin() < Tone::DAY.kelvin() && mid.kelvin() > Tone::NIGHT.kelvin());
    assert!(
        mid.brightness() < Tone::DAY.brightness() && mid.brightness() > Tone::NIGHT.brightness()
    );
    assert_eq!(
        anim_tone(Tone::DAY, Tone::NIGHT, ANIM_MS, ANIM_MS),
        Tone::NIGHT
    );
    assert_eq!(
        anim_tone(Tone::DAY, Tone::NIGHT, ANIM_MS * 2, ANIM_MS),
        Tone::NIGHT
    );
    // Reduced motion collapses duration to 0 -> instant target.
    assert_eq!(anim_tone(Tone::DAY, Tone::NIGHT, 0, 0), Tone::NIGHT);
}

// AC3: Animation flag turns on only while transitioning and stops once settled (zero idle CPU).
#[test]
fn animation_subscription_stops_when_idle() {
    let mut state = State::new(Config::default());
    assert!(!state.is_animating());
    let _ = update(&mut state, Msg::SelectPreset(Preset::Night));
    assert!(state.is_animating());
    let _ = update(
        &mut state,
        Msg::AnimTick {
            elapsed_ms: ANIM_MS / 2,
        },
    );
    assert!(state.is_animating());
    let _ = update(
        &mut state,
        Msg::AnimTick {
            elapsed_ms: ANIM_MS,
        },
    );
    assert!(!state.is_animating());
}

// AC4: Five unboxed horizon preset items; at most one active for built-in tones, zero for custom.
#[test]
fn horizon_presets_highlight_only_active_item() {
    let all = preset_items(Some("Evening"));
    assert_eq!(all.len(), 5);
    let names: Vec<&str> = all.iter().map(|i| i.name).collect();
    assert_eq!(names, vec!["Day", "Soft", "Evening", "Night", "Late night"]);
    let active: Vec<&str> = all.iter().filter(|i| i.active).map(|i| i.name).collect();
    assert_eq!(active, vec!["Evening"]);

    let custom = preset_items(None);
    assert!(custom.iter().all(|i| !i.active));
}

// AC5: Warmth gradient runs 1000 K (left, warm) -> 6500 K (right, cool) per F11-01; Brightness dark -> light.
#[test]
fn gradient_tracks_match_lut_and_bounds() {
    let warmth = warmth_stops();
    assert!(warmth.len() >= 5);
    let first = warmth.first().copied();
    let last = warmth.last().copied();
    assert!(first.is_some() && last.is_some());
    if let (Some(left), Some(right)) = (first, last) {
        // 1000 K has far less blue than 6500 K.
        assert!(left.b < right.b);
    }
    for stop in &warmth {
        assert!((0.0..=1.0).contains(&stop.r));
        assert!((0.0..=1.0).contains(&stop.g));
        assert!((0.0..=1.0).contains(&stop.b));
    }

    let bright = brightness_stops(Tone::EVENING);
    assert!(bright.len() >= 2);
    if let (Some(dark), Some(light)) = (bright.first(), bright.last()) {
        assert!(dark.r < light.r);
    }
}

// AC6: Window dimensions 460x520, bundled OFL font subset header, and license file exist.
#[test]
fn layout_tokens_and_font_asset() {
    assert!((WINDOW_SIZE.width - 460.0).abs() <= f32::EPSILON);
    assert!((WINDOW_SIZE.height - 520.0).abs() <= f32::EPSILON);
    let font_bytes = ezeyes::ui::theme::DISPLAY_FONT_BYTES;
    assert!(
        font_bytes.len() > 1000,
        "bundled display font subset missing"
    );
    // Valid TrueType/SFNT signature (0x00010000).
    assert_eq!(font_bytes.get(..4), Some(&[0x00, 0x01, 0x00, 0x00][..]));
    let ofl_path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/OFL-CormorantGaramond.txt");
    assert!(
        ofl_path.exists(),
        "OFL license file must ship with font subset"
    );
}
