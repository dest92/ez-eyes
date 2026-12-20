# F009: Design system and Iced theme

Feature: F009 (supporting [F008](../features.json)) · Status: approved ([review-0019](../qa/review-0019-f009-spec.md))

## User stories

- **US1.** As a user sensitive to blue light, I want the settings window to use a warm, dark-first palette (with a light variant) free of pure white, pure black, and saturated blue accents, so that opening the app at night never causes glare or disrupts visual comfort.
- **US2.** As a user with low vision or a color vision deficiency (tritanopia, protanopia, deuteranopia), I want verified WCAG AA contrast, readable scaling at 1x and 1.5x, and non-color state cues, so that I can use every control reliably regardless of display tint or vision profile.
- **US3.** As a user running a lightweight desktop utility, I want a single cohesive design system using system fonts, minimal motion honoring reduced-motion settings, and no bundled image assets beyond a crisp multi-size tray icon, so that the app stays calm, fast, and small.
- **US4.** As a UI engineer implementing F008 in parallel, I want documented tokens, component specs, honest copy guidelines, and a pure `app::ui::theme` module exporting token constants, `iced::Theme` palettes, and component style functions, so that views stay consistent without duplicating styling or mixing in business logic.

## Acceptance criteria

| ID | Story | Given | When | Then | Test |
| --- | --- | --- | --- | --- | --- |
| AC1 | US1 | The dark and light UI role token palettes in `app::ui::theme` (excluding dynamic tone swatches from `ezeyes_core`) | Inspecting every color role token | Neither palette contains pure white (`#FFFFFF` / `rgb(255,255,255)`) or pure black (`#000000` / `rgb(0,0,0)`) | `ezeyes::theme_forbids_pure_black_and_white` |
| AC2 | US1 | Every neutral surface, border, text, and accent token in dark and light palettes | Comparing RGB channel values | Neutrals and accents are low-blue and warm-biased (`blue <= red` and no saturated blue accent; HSL saturation for any token where `blue > red` is `0.0` or no such token exists) | `ezeyes::theme_colors_are_warm_and_low_blue` |
| AC3 | US2 | Every documented foreground/background pair for body text (`text`, `text_muted` on `surface` and `surface_raised`; `danger` text and button label pairs on dark and light surfaces) | Computing WCAG 2.1 relative luminance contrast ratio | Every body text pair achieves contrast `>= 4.5:1` | `ezeyes::theme_body_text_meets_wcag_aa` |
| AC4 | US2 | Every large-text, control border, focus ring, slider rail/handle, toggle track/handle, and active accent UI pair in dark and light palettes | Computing WCAG 2.1 relative luminance contrast ratio | Every UI/non-text and large-text pair achieves contrast `>= 3.0:1` | `ezeyes::theme_ui_elements_meet_wcag_aa_large` |
| AC5 | US2 | Built-in presets (`Tone::DAY`, `Tone::EVENING`, `Tone::NIGHT`, `Tone::LATE_NIGHT`) | Generating the tone swatch ramp from `theme::tone_swatch_color` | Each swatch's linear RGB matches `ezeyes_core::kelvin_to_rgb(tone.kelvin())` within `1e-3` per channel and stays clamped to `[0.0, 1.0]`, with `DAY` mapping to neutral D65 | `ezeyes::theme_tone_swatches_match_core_lut` |
| AC6 | US2 | The typography scale and 4 px spacing tokens | Evaluating layout metrics at `1.0x` and `1.5x` scale factors | Base body text is `>= 12.0 px` at `1.0x` and scales linearly without rounding collapse at `1.5x`; every spacing step is a positive multiple of `4.0 px` (`BASE_UNIT`) and strictly ascending; radii are non-negative and ascending | `ezeyes::theme_scales_are_consistent_at_1x_and_1_5x` |
| AC7 | US3 | Motion duration tokens (`FAST_MS`, `NORMAL_MS`) and the `reduced_motion` helper | Computing effective transition duration with `reduced_motion = false` vs `true` | Normal transitions are short (`<= 300 ms`, eased) and `reduced_motion = true` returns `0 ms` | `ezeyes::theme_motion_respects_reduced_motion` |
| AC8 | US4 | Both `Variant::Dark` (default) and `Variant::Light` | Calling `theme::palette(variant)` and `theme::iced_theme(variant)` | Returns valid `iced::Theme::Custom` instances whose `background`, `text`, `primary`, `success`, `warning`, and `danger` colors match the corresponding `const` role tokens exactly | `ezeyes::theme_iced_palette_matches_tokens` |
| AC9 | US4 | Component style helpers (`preset_chip`, `slider`, `toggle`, `section_card`) and `docs/design-system.md` | Reviewing the module API and invoking each style helper across idle/hovered/active/disabled states | Every style helper produces deterministic `iced` style structs using only theme tokens (no hardcoded hex, no business logic, no `unwrap`/`expect`/`panic`); `preset_chip` distinguishes active vs inactive by border weight/luminance as well as color (CVD-safe) | `ezeyes::theme_component_styles_use_tokens_and_luminance` |
| AC10 | US3 | `docs/design-system.md` | Checking completeness against the design system checklist | Documents principles, dark + light hex tokens with role names (`surface`, `surface_raised`, `text`, `text_muted`, `accent`, `accent_warm`, `danger`, `border`), tone swatch ramp, 4 px spacing, radius, system typography stack (no bundled fonts), minimal elevation, motion + reduced motion, component specs (preset chip, slider with value label, toggle, section header, tray menu wording), copy/voice guidelines (short, plain, no medical claims), and tray icon spec (`16/20/24/32 px`, `on`/`paused` states) | Manual / review checklist |

## Out of scope

- Interactive Iced `Application` loop, Elm `Message`/`update`/`view`, window creation, and system tray integration (owned by F008 in parallel).
- Bundled font files or raster/vector image assets beyond the tray icon specification.
- Native gamma backends (F003–F006) or persistence of theme preference in `config.toml` (can be wired in F008/follow-up).
- Medical claims, sleep-cure promises, or CVD-correction claims (per [blue-light-science.md](../research/blue-light-science.md) §3 and §7).
- Speculative widget abstractions or themes beyond dark-first + light variants.

## Notes

- **Parallel F008 coordination:** `docs/specs/f008-ui-tray.md` is not present in this branch. This feature introduces only `docs/design-system.md`, `app/src/ui/mod.rs`, `app/src/ui/theme.rs`, `pub mod ui;` in `app/src/lib.rs`, and deterministic tests in `app/tests/theme.rs`. It leaves `app/src/main.rs`, `app/src/config.rs`, and `docs/features.json` untouched to minimize merge conflicts. When merging with F008 (which plans `app/src/ui.rs`), align on `app/src/ui/mod.rs` + `app/src/ui/theme.rs` since `ui.rs` and `ui/mod.rs` cannot coexist in Rust.
- **Dependency:** `app/Cargo.toml` currently has no `iced` dependency. Implementation adds `iced = { version = "0.14", default-features = false, features = ["tiny-skia"] }` (confirm exact minimal widget/style features required for `button`/`slider`/`toggler`/`container` with `cargo check` and `cargo deny`; no bundled fonts or extra renderers).
- **Crate boundaries & limits:** `app::ui::theme` depends only on `iced` and `ezeyes-core` (`Tone`, `kelvin_to_rgb`), contains zero business logic, stays under 300 lines (splitting if needed), and obeys all workspace lints (`no unwrap/expect/panic/indexing_slicing`).
- **Color science & accessibility references:** Presets (`6500 K`, `3500 K`, `2700 K`, `1900 K`), CIE 1931 / Redshift LUT, mired transitions, and CVD guidance follow [blue-light-science.md](../research/blue-light-science.md) §4, §5.2, §6, and §7.
- **Deterministic testing:** All tests in `app/tests/theme.rs` are pure CPU math (no window, GPU, display, threads, or sleeps) and run under `cargo test --locked -p ezeyes --test theme`.
