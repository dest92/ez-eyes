# F011: Quiet Dusk — Horizon Sun UI Redesign

Feature: [F011](../features.json) · Status: draft

## Mood, inspiration & what makes it unique

- **Mood:** quiet dusk — a sun setting over a warm horizon with Japanese-minimal restraint (*ma*, generous empty space, calm hierarchy).
- **One bold moment:** the sun itself is the only glowing element. Everything else recedes into a warm-dark earth family with a single sharp amber/ember accent.
- **What makes it unique:** no generic centered hero + boxed card grid, no glassmorphism, no blue/purple gradients, no drop shadows, and no scattered micro-animations. A single crisp **horizon line** splits the window:
  - **Sky (above):** warm-dark sky subtly tinted by the active tone, with the sun **rising** at Day/bright tones and **setting** behind the horizon at Night/Late night. Subtle horizon haze and ultra-light static grain give depth without shadows.
  - **Horizon line:** a quiet horizontal row of 5 unboxed swatch + label items (Day, Soft 5800 K, Evening, Night, Late night) resting cleanly along the horizon — not chunky cards.
  - **Ground (below):** deep warm charcoal holding the display-serif Kelvin numeral (`3500 K`), small brightness readout (`65%`), status (`Evening · limited`), custom gradient-track sliders, and a quiet one-line footer.

## User stories

- **US1.** As a desktop user, I want a warm-dark **horizon scene** where a single glowing sun sits on the horizon line, colored by my real target tone RGB and rising/setting with warmth and brightness, paired with an editorial serif Kelvin numeral (`3500 K`), `65%`, and status (`Evening · limited`), so that the app feels calm, intentional, and unmistakable.
- **US2.** As a desktop user, I want **one orchestrated motion** — the sun rising/setting smoothly over ~250 ms when the tone changes — with zero CPU usage when idle and instant transitions under reduced motion, so that switching presets feels poetic without wasting battery or distracting with micro-animations.
- **US3.** As a desktop user, I want 5 unboxed preset items resting along the horizon (Day, Soft 5800 K, Evening, Night, Late night), each with a tiny LUT swatch dot, concise name, and Kelvin, with only the active item highlighted by the amber accent and a check mark (`✓`), so that the row stays light and CVD-safe.
- **US4.** As a desktop user, I want Warmth and Brightness sliders with quiet gradient tracks (cool→warm Kelvin ramp from the core LUT; dark→light for Brightness) and a custom circular handle, with zero glow on controls.
- **US5.** As a desktop user, I want a distinctive display-serif numeral bundled as one tiny OFL-licensed Latin+digits font subset alongside the system sans for small UI labels, and a quiet ~460×560 window with the on/off toggle top-right and a minimal bottom footer for schedule status and optional Windows full-range unlock.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US1 | A valid `Tone` (`DAY`, `EVENING`, `NIGHT`, `LATE_NIGHT`) and `enabled` flag | Computing `hero_visual(tone, enabled)` | Disc RGB matches `ezeyes_core::kelvin_to_rgb(tone.kelvin())` within `1e-3`; `elevation` in `[0.0, 1.0]` rises with Kelvin/brightness and sinks onto the horizon for warmer/dimmer tones; `glow` scales with brightness when enabled and collapses when paused | `ezeyes::ui_redesign::hero_visual_color_elevation_and_glow` |
| AC2 | US2 | Two tones `from` and `to`, elapsed time `elapsed_ms`, and `ANIM_MS = 250` | Calling pure `anim_tone(from, to, elapsed_ms, duration_ms)` | Returns exact `from` at `0 ms`, smoothstep-eased mired intermediate at `0 < t < 1`, exact `to` at `elapsed_ms >= duration_ms`, and instant `to` when `duration_ms == 0` (reduced motion) | `ezeyes::ui_redesign::hero_animation_interpolates_and_respects_reduced_motion` |
| AC3 | US2 | A `State` with an active animation vs idle state | Checking `state.is_animating()` | Active only during the ~250 ms sun rise/set; returns `false` once settled so the Iced time subscription stops (zero idle CPU) | `ezeyes::ui_redesign::animation_subscription_stops_when_idle` |
| AC4 | US3 | Horizon preset items built from `preset_items(active_chip)` | Inspecting the item view models | Structured for 5 presets (name, Kelvin, LUT swatch color, `active` bool); at most one item is `active` for matching built-in tones, zero for custom tones; only the active item uses the amber accent + `✓` non-color cue (unboxed, no heavy card borders) | `ezeyes::ui_redesign::horizon_presets_highlight_only_active_item` |
| AC5 | US4 | Warmth (`1000..=6500 K`) and Brightness (`15..=100%`) gradient stop builders | Computing track stops for any current `Tone` | Warmth shifts cool (`6500 K`) → warm (`1000 K`) using `kelvin_to_rgb` (≥ 5 stops, no rainbow/blue-purple); Brightness shifts dark → light for the current hue; all channels finite in `[0.0, 1.0]` | `ezeyes::ui_redesign::gradient_tracks_match_lut_and_bounds` |
| AC6 | US5 | Pure layout constants and bundled display font asset | Checking window size, strings, styling, and license | Window is `460.0 × 560.0`, toggle sits top-right in the sky header, all text comes from `app/src/messages.rs`, all styling from `app/src/ui/theme.rs`, OFL font subset + its `OFL.txt` license exist in `app/assets/` | `ezeyes::ui_redesign::layout_tokens_and_font_asset` |
| AC7 | US5 | Updated `docs/design-system.md` | Reviewing component documentation | Documents Quiet Dusk mood, horizon sun hero, display serif typography, unboxed horizon preset row, and gradient sliders | Manual review of `docs/design-system.md` |

## Out of scope

- Adding the `Soft` (`5800 K`) preset variant to `ezeyes-core` (lands on a parallel branch; horizon row is designed for 5 items).
- Changing `Engine`, `WindowsGamma`, tray behavior, config schema, or schedule math.
- GPU `wgpu` shaders, glassmorphism, drop shadows, neon control glows, or animated grain loops.
- Pixel-level screenshot tests.

## Notes

- **Dependency impact:** enable only the existing `"canvas"` feature on `iced = "0.14.0"` (`canvas = ["iced_widget/canvas"]`) — zero new Rust crates, pure `tiny-skia` software rendering.
- **Display font:** bundle ONE tiny OFL display serif subset (Latin + digits + `K`/`%`, e.g., **Cormorant Garamond** or **Fraunces** Medium/Regular) under `app/assets/` alongside its `OFL.txt` license. System sans stays the font for all small UI text. Measure and report the exact release binary size delta.
- **Minimal module layout under `app/src/ui/` (each ≤ 300 lines, ~50 lines/fn):**
  - `hero.rs` — pure `HeroVisual`, `anim_tone`, `hero_visual` (color, `elevation`, `glow`), and `iced::widget::canvas` dusk sky gradient + subtle cached grain + horizon line + rising/setting glowing sun.
  - `horizon_presets.rs` — pure `PresetItem`, `preset_items`, and the unboxed 5-slot-ready horizon row (swatch dot, name, Kelvin, active amber underline/text + `✓`).
  - `slider_track.rs` — pure gradient stop generators (`warmth_stops`, `brightness_stops`) and canvas-backed gradient track sliders with a crisp un-glowing circular handle.
  - `view.rs` — composes sky header (quiet title left + toggle top-right), `hero`, `horizon_presets`, ground with serif Kelvin numeral (`3500 K`), `65%`, status line, `slider_track`, and quiet bottom footer (schedule line + limited/unlock notice).
  - `theme.rs` — warm-dark ground + single amber/ember accent tokens preserving WCAG AA contrast tests (`app/tests/theme.rs`).
- **Animation:** `ANIM_MS = 250`, smoothstep easing (`3t² - 2t³`), mired interpolation via `Tone::interpolate`, driven by `iced::time::every` **only** while animating (zero idle CPU); collapses via `theme::effective_motion_ms(ANIM_MS, reduced_motion)`.
- **Performance:** measure and report `target/release/ezeyes.exe` binary size (and delta from the font subset + `canvas`).
- **Links:** [design-system.md](../design-system.md), [f008-ui-tray.md](f008-ui-tray.md), [f009-design-system.md](f009-design-system.md).
