# `ezeyes` Design System

A warm, low-blue, minimal visual system for the `ezeyes` settings window and system tray (`iced 0.14`, `tiny-skia` renderer, Windows first). Source of truth in code: [app/src/ui/theme.rs](../app/src/ui/theme.rs).

---

## 1. Principles

1. **Low-blue and eye-friendly.** A blue-light filter's own UI must never glare at night. Use warm neutrals (`R >= G >= B`), dark-first default with a warm-paper light variant, **no pure white (`#FFFFFF`)**, **no pure black (`#000000`)**, and **no saturated blue accents**.
2. **Quiet and focused.** One primary action per view. Calm hierarchy via spacing, weight, and luminance rather than heavy chrome or decorative gradients.
3. **Accessible by construction.**
   - Every body text pair meets **WCAG 2.1 AA >= 4.5:1**; large text, borders, focus rings, and interactive states meet **>= 3.0:1**. Verified deterministically in [app/tests/theme.rs](../app/tests/theme.rs).
   - Readable at **1.0x** and **1.5x** display scaling.
   - **Color is never the only signal** (for tritanopia, protanopia, deuteranopia): pair active/paused/selected states with border weight, luminance shift, shape, and explicit text labels (per [blue-light-science.md](research/blue-light-science.md) §7).
4. **Small footprint.** System font stack only (no bundled fonts unless a single tiny font is explicitly justified later). Zero raster or vector images beyond the tray icon.

---

## 2. Color Tokens

### Role Palette (Dark-first default & Light variant)

Every role token satisfies `R >= G >= B`, avoiding short-wavelength blue dominance and harsh pure extremes.

| Role | Dark (default) | Light (variant) | Usage |
| --- | :---: | :---: | --- |
| `surface` | `#1E1A16` | `#F4ECE1` | Window background; text on filled `accent` buttons |
| `surface_raised` | `#2A241E` | `#EAE0D2` | Cards, section panels, idle preset chips |
| `text` | `#E8DDD0` | `#282018` | Primary labels, headings, confirmed values |
| `text_muted` | `#B5A492` | `#635446` | Captions, hints, secondary metadata, disabled text |
| `accent` | `#D99A4E` | `#8C5013` | Primary action fill, active toggle/slider track, selected chip border |
| `accent_warm` | `#E5A95C` | `#78430E` | Hover/pressed emphasis, focus ring, dragged slider handle |
| `danger` | `#DF7A6A` | `#A1352A` | Error states, failed restore warnings |
| `border` | `#7D6E5E` | `#8A7967` | Card outlines, idle chip borders, inactive slider rail |

**Iced palette mapping (`iced::theme::Palette`):**
- `background` → `surface`
- `text` → `text`
- `primary` → `accent`
- `success` → `accent`
- `warning` → `accent_warm`
- `danger` → `danger`

### Verified Contrast Targets (WCAG 2.1)

| Pair | Requirement | Dark | Light |
| --- | :---: | :---: | :---: |
| `text` / `surface` | >= 4.5:1 | ~12.8:1 (AAA) | ~13.6:1 (AAA) |
| `text` / `surface_raised` | >= 4.5:1 | ~11.3:1 (AAA) | ~12.3:1 (AAA) |
| `text_muted` / `surface` | >= 4.5:1 | ~6.9:1 (AA) | ~6.2:1 (AA) |
| `text_muted` / `surface_raised` | >= 4.5:1 | ~6.1:1 (AA) | ~5.6:1 (AA) |
| `danger` / `surface` | >= 4.5:1 | ~5.4:1 (AA) | ~5.7:1 (AA) |
| `danger` / `surface_raised` | >= 4.5:1 | ~4.8:1 (AA) | ~5.2:1 (AA) |
| `accent` / `surface` | >= 4.5:1 | ~6.8:1 (AA) | ~5.3:1 (AA) |
| `surface` / `accent` | >= 4.5:1 | ~6.8:1 (AA) | ~5.3:1 (AA) |
| `surface` / `accent_warm` | >= 4.5:1 | ~8.1:1 (AA) | ~6.7:1 (AA) |
| `border` / `surface` | >= 3.0:1 | ~3.5:1 (UI) | ~3.6:1 (UI) |
| `border` / `surface_raised` | >= 3.0:1 | ~3.1:1 (UI) | ~3.2:1 (UI) |

Exact ratios are asserted on every test run by `app/tests/theme.rs`.

---

## 3. Tone Swatch Ramp (Core LUT)

Preset chips and preview bars display a small **tone swatch** derived directly from the CIE 1931 / Ingo Thies (Redshift) lookup table in `ezeyes_core::kelvin_to_rgb(tone.kelvin())` via `theme::tone_swatch_color(tone)`. Do **not** hardcode swatch hex values in UI code.

| Preset | Kelvin | Target brightness | Linear RGB (`kelvin_to_rgb`) | Notes |
| --- | :---: | :---: | :---: | --- |
| **Day** | `6500 K` | `100%` | `(1.000, 1.000, 1.000)` | Exact D65 reference point (no filter; swatch only, not a UI role token) |
| **Soft** | `5800 K` | `100%` | `(1.000, 0.959, 0.919)` | Gentle daytime warmth; accepted directly on stock Windows |
| **Evening** | `3500 K` | `65%` | `(1.000, 0.780, 0.546)` | Gentle warm shift for late afternoon |
| **Night** | `2700 K` | `40%` | `(1.000, 0.676, 0.348)` | Below AMA 3000 K evening threshold |
| **Late night** | `1900 K` | `20%` | `(1.000, 0.519, 0.000)` | `B = 0.0`; deepest warm preset |

Give every tone swatch a `1 px` `border` outline so light swatches remain legible on `surface_raised` in both dark and light modes.

---

## 4. Spacing, Radius, and Elevation

**Spacing scale (4 px base unit `BASE_UNIT = 4.0`):**

| Token | Value | Typical use |
| --- | :---: | --- |
| `SPACE_XS` | `4 px` | Inline icon-to-label gap |
| `SPACE_SM` | `8 px` | Control group inner gap, chip padding |
| `SPACE_MD` | `12 px` | Section header to control gap |
| `SPACE_LG` | `16 px` | Card padding, window outer margin |
| `SPACE_XL` | `24 px` | Gap between major sections |

**Radius scale:**

| Token | Value | Typical use |
| --- | :---: | --- |
| `RADIUS_SM` | `4 px` | Focus outline, small indicators |
| `RADIUS_MD` | `8 px` | Preset chips, inputs, buttons |
| `RADIUS_LG` | `12 px` | Section cards |
| `RADIUS_PILL` | `999 px` | Toggle track and circular handles |

**Elevation:** Minimal and flat. Separate hierarchy using `surface` vs `surface_raised` and a crisp `1 px` `border`. Avoid drop shadows (`Shadow::default()`) to keep `tiny-skia` rendering fast and calm.

---

## 5. Typography Scale

Use the **OS system UI font stack** (no bundled font files):
- Windows: `Segoe UI` (system default)
- Linux: system sans-serif via `fontconfig`
- macOS: `San Francisco` (system default)

| Token | Size at 1.0x | Size at 1.5x | Weight | Use |
| --- | :---: | :---: | :---: | --- |
| `caption` | `12 px` | `18 px` | Regular | Status hints, units, timestamps |
| `body` | `14 px` | `21 px` | Regular | Labels, descriptions, menu text |
| `label` | `14 px` | `21 px` | Medium / SemiBold | Preset names, numeric readouts, buttons |
| `heading` | `18 px` | `27 px` | SemiBold | Window title, section titles |

Format dynamic numeric readouts (`3500 K`, `65%`) with fixed width or aligned right so sliders never jitter horizontally while dragging.

---

## 6. Motion

Keep motion calm, functional, and brief. No decorative bounce, pulse, or idle loops.

- `MOTION_FAST_MS = 120` — hover, focus, chip selection feedback
- `MOTION_NORMAL_MS = 200` — panel or state transitions
- Easing: smooth ease-out / smoothstep (`3t^2 - 2t^3`)
- **Reduced motion:** Always query `effective_motion_ms(base_ms, reduced_motion)`. When the OS reduced-motion setting is enabled, transitions collapse to `0 ms`.

---

## 7. Component Specifications

### Preset button / chip (`preset_chip_style`)
- Contains: small tone swatch (`12 × 12 px` circle with `1 px` border) + concise label (`Day`, `Soft`, `Evening`, `Night`, `Late night`).
- **Idle:** `surface_raised` fill, `1 px` `border`, `text` label.
- **Selected (active):** `accent` fill, `2 px` `accent_warm` border, `surface` label (both **border weight** and **luminance** change for CVD clarity).
- **Hovered:** `surface_raised` fill, `2 px` `accent_warm` border, `text` label.
- **Disabled:** `surface` fill, `1 px` `border`, `text_muted` label.
- Radius: `RADIUS_MD` (`8 px`). Minimum height: `36 px` at `1.0x`.

### Slider with value label (`slider_style`)
- Header row: parameter name on the left (`body`, `text`) + confirmed numeric readout on the right (`label`, `text`, e.g., `2700 K` or `40%`).
- Rail height: `4 px`, rounded (`RADIUS_PILL`). Filled track uses `accent`; unfilled track uses `border`.
- Handle: `14 px` diameter circle (`RADIUS_PILL`), `surface` fill with `2 px` `accent` border (switches to `accent_warm` fill when hovered or dragged).
- Range guardrails: Kelvin `1000..=6500 K`, brightness `15..=100%`.

### Toggle (`toggle_style`)
- Used for the single global filter switch (`Filter on` / `Filter paused`) and schedule enablement.
- Always paired with an explicit text label reflecting the current state (never color alone).
- **Off:** `surface` track with `1 px` `border`, `text_muted` knob.
- **On:** `accent` track with `2 px` `accent_warm` border, `surface` knob.

### Section header & card (`section_card_style`)
- Card: `surface_raised` fill, `1 px` `border`, `RADIUS_LG` (`12 px`), `SPACE_LG` (`16 px`) padding.
- Header: short sentence-case noun (`Presets`, `Adjust`, `Schedule`), `label` or `heading` weight, `text` color, optional muted subtitle (`caption`, `text_muted`).

### Tray menu wording
Short, plain, verb-first. Keep status read-only and explicit:
- Status line (disabled/non-clickable): `ezeyes — Evening (3500 K, 65%)` or `ezeyes — Paused`
- Toggle action: `Pause filter` / `Resume filter`
- Quick presets submenu: `Day (6500 K)`, `Soft (5800 K)`, `Evening (3500 K)`, `Night (2700 K)`, `Late night (1900 K)`
- Window action: `Open settings`
- Exit action: `Quit (restore screen)`

---

## 8. Copy & Voice Guidelines

- **Short and plain.** Prefer concrete words (`Paused`, `Warmth`, `Brightness`, `Restore screen`) over jargon.
- **No medical or sleep-cure claims.** Do not claim `ezeyes` cures insomnia, prevents disease, or fixes eye strain (per [blue-light-science.md](research/blue-light-science.md) §3). Describe it honestly as visual comfort and reduced nighttime blue-light exposure.
- **No CVD-correction claims.** A warm filter does not replace OS color-accessibility filters.
- **Honest status.** Reflect confirmed state only (`Applied`, `Restored`, `Failed to restore`), never optimistic guesses.
- **One primary action per view.** Keep secondary controls quiet.

---

## 9. App & Tray Icon Specification

Source of truth: [assets/icon.svg](../assets/icon.svg) (active) and [assets/icon-paused.svg](../assets/icon-paused.svg) (paused). Generated deterministically into PNGs (`16, 20, 24, 32, 48, 64, 256` px), multi-size [assets/icon.ico](../assets/icon.ico), and embedded `32×32` raw RGBA buffers by [scripts/gen_icon.py](../scripts/gen_icon.py).

- **Motif justification — Setting Sun in a Soft Eye:** Combines `ezeyes`'s two core concepts in one calm geometric silhouette: an **almond eye** enclosing a **warm amber sun** setting behind a horizontal horizon line. Compared to a plain circle, it is immediately distinctive in Alt-Tab, Explorer, and the system tray while remaining bold and legible at `16 px`.
- **Light & dark taskbar contrast:** A rounded-square warm-charcoal badge (`#1E1A16`, matching dark `surface`) separates cleanly from light taskbars; a crisp muted-taupe rim (`#B5A492`) and bright amber sun (`#D99A4E` with `#E5A95C` upper dome highlight) separate cleanly from dark taskbars. Zero pure white, zero pure black, zero saturated blue.
- **Small-size legibility:** Bold flat strokes (no fine details or hairlines), ~78% eye width inside safe padding, crisp 4×4 supersampled anti-aliasing across `16, 20, 24, 32, 48, 64, 256 px`.
- **State variants (CVD- & grayscale-safe):**
  - **`On` state:** Filled `#1E1A16` rounded badge, warm amber sun (`#D99A4E` / `#E5A95C` crown) nestled inside a warm-cream (`#E8DDD0`) eye aperture above a calm horizon cut.
  - **`Paused` state:** Outlined `#1E1A16` backing with thick `#B5A492` hollow ring/eye silhouette and a **45° diagonal slash** (`#B5A492` with charcoal halo) — zero amber fill, unmistakable by **shape and fill alone**.
- **Tooltip text:** Matches tray status line (`ezeyes: On — 2700 K, 40%` or `ezeyes: Paused`).

---

## 10. Quiet Dusk Redesign (F011)

- **Mood:** quiet dusk — a sun setting over a warm horizon with Japanese-minimal restraint (*ma*). **Only the sun glows**; all controls recede into the warm-dark earth family with one amber/ember accent.
- **Display typography:** embeds one tiny OFL display-serif subset (`assets/cormorant-garamond-subset.ttf`, `29.8 KB`, license at `assets/OFL-CormorantGaramond.txt`) for the large Kelvin numeral (`46 px`). Small UI labels keep the OS system sans.
- **Horizon sun hero (`app/src/ui/hero.rs`):** `iced::widget::canvas` (`tiny-skia`) renders the tone-tinted dusk sky, subtle static cached grain (no drop shadows), crisp `1 px` horizon line, and rising/setting sun disc filled with the real core LUT RGB. Animates smoothly over `250 ms` via `iced::window::frames()` **only** while transitioning (zero CPU when idle; `0 ms` under reduced motion).
- **Horizon preset row (`app/src/ui/horizon_presets.rs`):** five unboxed items (`Day`, `Soft`, `Evening`, `Night`, `Late night`) resting along the horizon with LUT swatch dot, name, and Kelvin. Only the active item uses the amber accent underline + `✓` non-color cue.
- **Gradient-track sliders (`app/src/ui/slider_track.rs`):** Warmth runs `1000 K` (left, warm) → `6500 K` (right, cool) via `kelvin_to_rgb`; Brightness runs dark → light tinted by the current tone. Crisp un-glowing circular handle.
