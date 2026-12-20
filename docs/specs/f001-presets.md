# F001: Presets, color math, and validated gamma ramps

Feature: [F001](../features.json) · Status: approved

## User stories

- **US1.** As a desktop user, I want built-in Day, Soft, Evening, Night, and Late night presets plus a Custom tone, so that I can quickly pick scientifically grounded warmth and brightness levels or set my own.
- **US5.** As a desktop user on stock Windows (without the `GdiIccGammaRange` unlock), I want a gentle daytime Soft preset (`5800 K`, `100%`) that is visibly warmer than neutral Day yet accepted directly without degradation, and I want the status line to state honestly when Day applies no filter (`Day · no filter`).
- **US2.** As a desktop user, I want invalid color temperatures and brightness values rejected before reaching the display, so that my screen never becomes unreadable or receives invalid input.
- **US3.** As a desktop user, I want accurate Kelvin-to-RGB conversion that is completely neutral at 6500 K / 100% and smooth mired transitions between tones, so that the filter looks natural and leaves colors untouched when off.
- **US4.** As a caller building or passing gamma ramps, I want `Ramp` construction to reject mismatched channel lengths and lengths below 2, so that ragged or degenerate ramps cannot exist as valid domain values (deferred QA finding R04).

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US1 | The five built-in presets (`Day`, `Soft`, `Evening`, `Night`, `LateNight`) in order | Calling `Preset::tone()` for each | `Day` = `(6500 K, 1.00)`, `Soft` = `(5800 K, 1.00)`, `Evening` = `(3500 K, 0.65)`, `Night` = `(2700 K, 0.40)`, `LateNight` = `(1900 K, 0.20)` | `ezeyes_core::preset_default_values` |
| AC2 | US1 | A valid custom `Tone` with Kelvin in `1000..=6500` and finite brightness in `0.15..=1.00` | Wrapping it in `Preset::Custom(tone)` and calling `tone()` | Returns the exact `Tone` values unchanged | `ezeyes_core::custom_preset_preserves_tone` |
| AC3 | US2 | Kelvin `< 1000` or `> 6500` (e.g., `0`, `999`, `6501`, `10000`) | Calling `Tone::new(kelvin, 1.0)` | Returns `Err(ToneError::KelvinOutOfRange)` | `ezeyes_core::tone_rejects_invalid_kelvin` |
| AC4 | US2 | Brightness `< 0.15`, `> 1.00`, `NaN`, `+inf`, or `-inf` | Calling `Tone::new(6500, brightness)` | Returns `Err(ToneError::BrightnessOutOfRange)` | `ezeyes_core::tone_rejects_invalid_brightness` |
| AC5 | US3 | Any LUT reference temperature (`1000`, `1900`, `2700`, `3500`, `4500`, `5000`, `6500` K) | Calling `kelvin_to_rgb(k)` | Matches the CIE/Redshift (Ingo Thies) values from `docs/research/blue-light-science.md` §6.2 within `1e-4`; `6500 K` returns exact `[1.0, 1.0, 1.0]` | `ezeyes_core::kelvin_lut_matches_reference_values` |
| AC6 | US3 | Kelvin values between 100 K LUT knots (e.g., `2750`, `3000`, `4050`) and out-of-range inputs (`500`, `9000`) | Calling `kelvin_to_rgb(k)` | Intermediate values linearly interpolate adjacent knots; out-of-range inputs clamp to `1000 K` / `6500 K`; all channels stay finite and in `[0.0, 1.0]` | `ezeyes_core::kelvin_interpolation_and_clamping` |
| AC7 | US3 | Any `Tone(kelvin, brightness)` | Calling `tone.rgb_multipliers()` | Equals `kelvin_to_rgb(kelvin)` multiplied by `brightness`, all channels finite and in `[0.0, 1.0]`, and `Tone::DAY` (`6500 K`, `1.0`) returns exact `[1.0, 1.0, 1.0]` | `ezeyes_core::rgb_multipliers_apply_brightness` |
| AC8 | US3 | Two tones `from` and `to` and progress `t` in `[0.0, 1.0]` (including `t < 0.0` / `t > 1.0` and `from == to`) | Calling `Tone::interpolate(from, to, t)` | Uses mired interpolation (`M = 1e6 / T`) for Kelvin with smoothstep easing (`3t^2 - 2t^3`) and linear eased brightness; exact endpoints at `t <= 0.0` and `t >= 1.0`; intermediate Kelvin and brightness inclusively bounded in `[min(a, b), max(a, b)]` in both warming and cooling directions | `ezeyes_core::mired_interpolation_bounds_and_endpoints` |
| AC9 | US3 | `Tone(6500, 1.0)` and any valid ramp length `len >= 2` | Calling `Ramp::from_tone(tone, len)` | Returns `Ok(ramp)` strictly equal (`==`) to `Ramp::identity(len)` | `ezeyes_core::ramp_from_day_tone_is_exact_identity` |
| AC10 | US3 | Any valid `Tone` and ramp length `len` (`len >= 2` and `len < 2`) | Calling `Ramp::from_tone(tone, len)` | Returns `Err(Error::BadRamp)` for `len < 2` (while existing `Ramp::identity` keeps clamping `len < 2` to `2`); for `len >= 2`, all three channels have length `len`, start at `0`, are monotonically non-decreasing, and end at `(mult_c * u16::MAX)` rounded to nearest integer (within `1` LSB) | `ezeyes_core::ramp_from_tone_properties` |
| AC11 | US4 | Ragged channels (`r.len() != g.len()` or `g.len() != b.len()`) or lengths `< 2` (`0`, `1`) | Calling `Ramp::new(r, g, b)` | Returns `Err(Error::BadRamp)` | `ezeyes_core::q0004_ramp_rejects_ragged_channels` |
| AC12 | US3 | Preset tones (`Day`, `Soft`, `Evening`, `Night`, `LateNight`) at representative ramp lengths (`2`, `5`, `256`) | Comparing against checked-in `insta` snapshot | Quantized ramp values remain stable across changes | `ezeyes_core::preset_ramp_snapshot` |
| AC13 | US5 | `Preset::Soft` (`5800 K`, `1.00`) | Applying `Soft` against a stock-Windows fake backend with `max_dev = 23_000` (per `q0016`) and comparing against identity | `Soft` tone multipliers and ramp differ visibly from identity, and all channel endpoints stay within `max_dev` so the writer applies `Soft` with `limited = false` | `regressions::q0023_soft_preset_is_visible_and_accepted` |
| AC14 | US5 | `Tone::DAY` (`6500 K`, `1.00`) and `Tone::SOFT` (`5800 K`, `1.00`) | Formatting status label via `preset_label(tone, follow_schedule)` | `Day` displays `Day · no filter` (or `Day · no filter · scheduled` when scheduled); `Soft` displays `Soft` (or `Soft · scheduled`) | `regressions::q0013_preset_label_matches_tone` |
| AC15 | US5 | A config containing `preset = "soft"` and a legacy config containing only `day`/`evening`/`night`/`late_night` | Saving and loading via `config::save` / `config::load` | `soft` round-trips cleanly; legacy configs continue to load unchanged; default schedule remains unchanged (`07:00 Day`, `18:00 Evening`, `21:00 Night`, `23:00 LateNight`) | `config::config_roundtrips_toml` |

## Out of scope

- Optional *Reading / Rest* (`3000 K`) preset (can be added later if requested).
- Solar scheduling, wall-clock or `Clock` integration, and transition durations (F007).
- Config persistence / TOML serialization (F007).
- Gamma writer, single-writer coordination, and `Gamma` backend changes (F002–F006).
- GUI controls, accessibility/CVD floor mode, and quick-pause shortcut (F008).
- Backlight/DDC dimming.

## Notes

- **Sources:** Preset defaults, brightness guardrail (`[0.15, 1.00]`), LUT choice (Ingo Thies / Redshift CIE 1931 `1000..=6500 K` in `100 K` steps, 56 `[f32; 3]` entries), exact D65 identity, and mired/smoothstep interpolation come directly from [blue-light-science.md](../research/blue-light-science.md).
- **Brightness defaults (approved in [review-0004](../qa/review-0004-f001-spec.md)):** `Day = 1.00`, `Evening = 0.65`, `Night = 0.40`, `LateNight = 0.20`.
- **Module layout (in `crates/ezeyes-core/src/` only):**
  - `preset.rs` — `Tone`, `ToneError`, `Preset`, validation, mired interpolation.
  - `color.rs` — Ingo Thies CIE 1931 LUT, `kelvin_to_rgb`.
  - `gamma.rs` — encapsulated `Ramp` (`r`, `g`, `b` private) with `Ramp::new`, `Ramp::from_tone`, `Ramp::identity`, and `r()/g()/b()` slice accessors. `Ramp::identity` keeps its existing clamp of `len < 2` to `2`; `Ramp::new` and `Ramp::from_tone` strictly return `Err(Error::BadRamp)` for `len < 2`.
  - No new dependencies, no traits, no `unwrap`/`expect`/`panic`, max 300 lines/file and ~50 lines/function.
- **R04 encapsulation (approved in [review-0004](../qa/review-0004-f001-spec.md)):** `Ramp` fields are private. Inside `crates/ezeyes-core`, `testing::contract` uses a `pub(crate)` constructor to test that backends reject ragged ramps. `tests/regressions/q0003_contract_rejects_mismatched_channels.rs` and `tests/regressions/t0000_restore_after_failed_apply.rs` are updated in the same commit to use the new API / a `testing` helper (`Ramp::from_raw_for_test` behind `#[cfg(feature = "testing")]`).
- **Regression eval:** `q0004_ramp_rejects_ragged_channels` lives in `crates/ezeyes-core/tests/q0004_ramp_rejects_ragged_channels.rs` (pure-logic rule per `tests/regressions/README.md`) and is referenced in `docs/progress.md`.
