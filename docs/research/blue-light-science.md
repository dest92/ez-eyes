# Blue Light Filtering Science for `ezeyes`

**Date:** December 20, 2026  
**Team:** Scientific Research — `ezeyes` (Rust / Iced, cross-platform)  
**Scope:** Review of peer-reviewed literature, international standards (CIE S 026:2018), clinical/public health guidance (AMA, Harvard Health), and evaluation of Kelvin → gamma ramp RGB multiplier conversion algorithms.

---

## 1. Executive Summary

Software-based blue light filtering is a useful tool for **visual hygiene and nighttime comfort**, but current scientific evidence requires being honest about its actual scope:

1. **Solid biology, modest clinical effect.** Under controlled laboratory conditions, short-wavelength light in the blue-cyan band activates **melanopsin** photoreceptors in intrinsically photosensitive retinal ganglion cells (**ipRGCs**), whose intrinsic peak is around **~479–480 nm** and whose standardized peak accounting for lens/cornea transmission is **490 nm** ([CIE S 026:2018](https://doi.org/10.25039/S026.2018)). This stimulation suppresses melatonin and delays circadian phase (Chang et al., 2015). However, recent randomized controlled trials (RCTs) of software filters such as **Apple Night Shift** (Duraccio et al., 2021) and the **2023 Cochrane systematic review** of blue-light filtering lenses (Singh et al., 2023) find **mixed or null evidence** on real-world sleep quality when **total brightness** and **cognitive stimulation** from the device are not reduced at the same time.
2. **Brightness matters as much as (or more than) Kelvin.** According to the international expert consensus by **Brown et al. (2022)** in *PLOS Biology*, the right metric is not correlated color temperature (CCT) alone, but **melanopic Equivalent Daylight Illuminance (melanopic EDI / mEDI)** measured in lux at eye level:
   - **Daytime:** $\ge 250\text{ lux mEDI}$
   - **Evening (starting ~3 h before bedtime):** $\le 10\text{ lux mEDI}$
   - **Sleep environment (deep night/late night):** $\le 1\text{ lux mEDI}$ ($\le 10\text{ lux}$ if unavoidable nighttime activity is required)
   
   A display at 2700 K running at 100% brightness still emits enough melanopic flux to suppress melatonin. Therefore, `ezeyes` must combine **spectral attenuation (Kelvin) + brightness reduction**.
3. **Smooth transition curves.** Abrupt transitions disrupt retinal chromatic adaptation and feel jarring. Visual adaptation literature and established practice in tools like *f.lux* support gradual transitions of **30 to 60 minutes** at sunset/sunrise (with a fast ~20–30 s option only for manual preset changes) using a smooth curve (*cosine easing* or *smoothstep*).
4. **Recommended algorithm: CIE Blackbody lookup table/interpolation (Redshift / Ingo Thies style).** Tanner Helland's heuristic is simple but does not reproduce the exact D65 white point at 6500 K (`(1.0000, 0.9965, 0.9806)` vs. `(1.0000, 1.0000, 1.0000)`) and exhibits noticeable deviations below 3000 K. For `ezeyes` (where the table takes less than 1 KB of memory and CPU cost is negligible), the optimal solution is a **lookup table (LUT) based on the Planckian locus / CIE daylight (Ingo Thies, Redshift's `colorramp.c`)** with linear interpolation at 100 K steps and floating-point multipliers normalized to `[0.0, 1.0]`.
5. **Accessibility.** Strong warm filters compress the blue band and shift relative luminance contrast, which can harm users with **tritanopia** (S-cone deficiency) or affect interfaces that rely solely on color for **protanopia/deuteranopia**. `ezeyes` should offer an optional accessibility/color-vision-deficiency mode, avoid encoding information by color alone, and allow pausing the filter quickly with a shortcut.

---

## 2. Biological and Metrological Foundations

### 2.1 Melanopsin and ipRGCs (~480 nm vs. 490 nm)
In addition to rods and cones (L, M, S) responsible for image-forming vision, the human retina contains a subset of ganglion cells that express the photopigment **melanopsin**: **ipRGCs** (*intrinsically photosensitive retinal ganglion cells*). These cells project directly to the suprachiasmatic nucleus (SCN), the master circadian clock, and drive non-image-forming (NIF) responses: melatonin suppression, circadian phase shifting, acute alertness, and the pupillary light reflex.

- **Intrinsic peak (~479–480 nm):** In cellular assays, human melanopsin exhibits peak sensitivity near **480 nm** (the blue-cyan region), not in the violet or deep 450 nm blue commonly emphasized in commercial marketing.
- **Standardized CIE S 026 peak (490 nm):** The international standard **CIE S 026/E:2018** places the peak of the melanopic action spectrum at **490 nm**. That ~10 nm shift relative to 480 nm reflects **prereceptoral filtering** by the crystalline lens and cornea, which absorb proportionally more short-wavelength photons before they reach the retina.

### 2.2 From Lucas et al. (2014) to CIE S 026:2018 and Brown et al. (2022)
- **Lucas et al. (2014)** (*Trends in Neurosciences*) showed that traditional photometry in photopic lux (based on the $V(\lambda)$ curve, peaking at 555 nm) cannot quantify light's biological impact. They proposed measuring the five $\alpha$-opic channels separately: cyanopic (S-cones), chloropic (M-cones), erythropic (L-cones), rhodopic (rods), and **melanopic** (melanopsin).
- **CIE S 026/E:2018** formalized these functions internationally and introduced two key metrics:
  - **mDER** (*melanopic Daylight Efficacy Ratio*): the ratio of a source's melanopic efficacy to that of standard D65 daylight.
  - **mEDI** (*melanopic Equivalent Daylight Illuminance*, expressed in lux):
    $$\text{mEDI} = E_v \times \text{mDER}$$
    where $E_v$ is the vertical photopic illuminance at eye level.
- **Brown et al. (2022)** (*PLOS Biology*) consolidated the expert consensus on healthy indoor light exposure in adults:
  - **Daytime:** minimum **250 lux mEDI** (vertical at ~1.2 m), prioritizing daylight or short-wavelength-enriched white light to support alertness, mood, and circadian entrainment.
  - **Evening (starting at least 3 h before bedtime):** maximum **10 lux mEDI** at eye level, using dimmed sources depleted in short wavelengths.
  - **Nighttime / sleep environment:** as dark as possible (**$\le 1\text{ lux mEDI}$**); if nighttime activities are unavoidable, do not exceed **10 lux mEDI**.

### 2.3 Key Implication for an RGB Display
Standard LCD/OLED monitors do not emit a continuous blackbody spectrum: they combine three narrow primaries (R, G, B). The typical blue primary peaks around **450–465 nm**, while the spectral tail of the green primary also partially overlaps melanopic sensitivity (**480–520 nm**). Therefore:
- Reducing only the blue channel (e.g., to ~3400 K) lowers energy around 450 nm but **leaves part of the melanopic band from the green primary active**.
- During critical hours (deep night and late night), the **green channel** must also be lowered (temperatures $\le 2300\text{ K}$, reaching `B = 0.0` around 1900 K) **along with global brightness**.

---

## 3. Sleep Evidence and Real-World Limitations

| Source | Type of Evidence | Main Finding | Limitation / Nuance for `ezeyes` |
| --- | --- | --- | --- |
| **Chang et al. (2015)**, *PNAS* | Inpatient crossover RCT ($n = 12$) | Reading on an iPad for 4 h before bedtime suppressed melatonin by **~55%**, delayed DLMO by **> 1.5 h**, increased sleep latency, and reduced next-morning alertness compared to a printed book. | Small sample; compares an emitting screen at reading brightness vs. unfiltered paper. Demonstrates the physiological mechanism under controlled conditions. |
| **Nagare et al. (2019)**, *Lighting Res. Technol.* | Laboratory experimental study | Evaluated the iPad **Night Shift** mode against unfiltered settings. Shifting color alone had an insufficient effect if brightness remained high. | Shows that **lowering Kelvin without lowering brightness** does not reliably eliminate melatonin suppression. |
| **Duraccio et al. (2021)**, *Sleep Health* | Real-world RCT ($n = 167$, ages 18–24, 7 nights) | Compared pre-bedtime iPhone use with Night Shift, without Night Shift, and no phone. **Found no significant differences** in sleep duration, latency, efficiency, or wake after sleep onset. | In real-world settings, cognitive arousal and bedtime displacement often outweigh the screen's warm tint. |
| **Singh et al. (2023)**, *Cochrane Review* | Systematic review of 17 RCTs | Blue-light filtering spectacle lenses **probably make little or no difference** to short-term sleep quality or eye strain compared to non-filtered lenses (low-certainty evidence). | Confirms the app must not promise that the filter alone "cures insomnia." |
| **Harvard Health** (*Blue light has a dark side*) | Evidence-based medical guidance | Warns about the effects of artificial light at night on melatonin suppression and circadian disruption; recommends dim warm light and avoiding screens before bed. | Emphasizes holistic habits (daytime sunlight exposure + reduced nighttime screen use), not just software. |
| **AMA (2016)** (Outdoor LED guidance) | Public health policy | Warned against cool **4000–5000 K** LEDs due to their blue spike, glare, and melatonin suppression; recommended a maximum of **$\le 3000\text{ K}$** for nighttime street lighting. | Refers to urban outdoor lighting rather than display calibration, but provides a sensible evening transition threshold. |

**Product communication conclusion:** `ezeyes` should be positioned as a tool for **visual comfort and reduced nighttime blue-light exposure** aligned with circadian recommendations, avoiding exaggerated medical claims. Honest user guidance should pair the filter with **low brightness** and **pre-sleep screen breaks/wind-down**.

---

## 4. Recommended Presets for `ezeyes`

The concrete values below combine colorimetric physics (CIE Blackbody / Redshift table), the practical 3000 K threshold (AMA, 2016), and the mEDI guidelines from Brown et al. (2022). RGB multipliers are normalized to `[0.0, 1.0]` for gamma ramp application.

| Preset | Suggested Time Window | Kelvin (K) | Target Brightness (% of max) | Approx. RGB Multipliers (CIE/Redshift) | Cited Justification |
| --- | --- | :---: | :---: | :---: | :--- |
| **Day (Neutral)** | Sunrise + 1 h → ~2 h before sunset | **6500 K** | **80–100%** (per ambient light) | `(1.000, 1.000, 1.000)` | Standard D65 white point with no chromatic shift; compatible with the daytime alertness and circadian entrainment target ($\ge 250\text{ lux mEDI}$, Brown et al., 2022). |
| **Soft (Gentle daytime)** | Daytime (optional comfort preset) | **5800 K** | **100%** | `(1.000, 0.959, 0.919)` | Gentle daytime warmth for visual comfort without dimming, visibly distinct from neutral D65 yet mild enough to be accepted by stock Windows gamma limits without unlock. |
| **Evening / Sunset** | Sunset → ~3 h before bedtime | **3500 K** | **55–70%** | `(1.000, 0.780, 0.546)` | Gradual short-wavelength reduction that initiates visual adaptation without excessive color distortion. Preserves good legibility for extended work. |
| **Night (Pre-sleep)** | 3 h before bedtime → bedtime | **2700 K** | **30–45%** | `(1.000, 0.676, 0.348)` | Below the 3000 K threshold recommended by AMA (2016) to cut glare and blue load. Brightness reduction is essential to move toward the evening target ($\le 10\text{ lux mEDI}$, Brown et al., 2022; Nagare et al., 2019). |
| **Late Night (Ultra warm)** | Bedtime → sunrise | **1900 K** | **15–25%** | `(1.000, 0.519, 0.000)` | Completely eliminates the blue channel (`B = 0.0`) and nearly halves the green channel, minimizing stimulation around ~480–490 nm (CIE S 026:2018) during peak circadian sensitivity. |
| **Reading / Rest (optional)** | Any time in dim interiors | **3000 K** | **40–60%** | *(interpolated ~`1.000, 0.718, 0.436`)* | Comfortable compromise for long-form text reading without extreme orange shift, staying within the 3000 K threshold (AMA, 2016). |

> **Note on brightness on cross-platform desktops:** On LCD-backlit monitors, a gamma ramp **reduces light output in software** but does not lower the physical *backlight*. Where supported by the OS (DDC/CI or native APIs), combining the RGB tint with real *backlight* dimming is recommended to preserve black/white contrast and save power.

---

## 5. Brightness and Transition Curves

### 5.1 Brightness × Color Temperature Relationship
- Melatonin suppression depends on **total melanopic irradiance** at the retina (weighted spectral flux × area × duration), not just the relative shape of the spectrum (Brown et al., 2022; Nagare et al., 2019).
- Therefore, each preset should pair **two coupled parameters**: color temperature (Kelvin) and relative brightness (`brightness ∈ [0.15, 1.00]`). Users should always be able to adjust them independently if working in a very bright or very dark room.
- As a safety/usability guardrail, **never** automatically set software brightness below **10–15%**, to avoid unreadable screens.

### 5.2 Transition Duration and Easing
- **Automatic transition (solar/scheduled):** **45 to 60 minutes** at sunset and sunrise (in line with *f.lux*'s 60-minute slow mode). This lets the cones' chromatic adaptation mechanism (**von Kries adaptation**, independent gain scaling of L, M, S cones) gradually readjust the perceived white point so the screen continues to "look white" without jarring jumps.
- **Manual transition (preset switch / toggle):** **300–600 ms** for perceived instant responsiveness, or an optional smooth **20-second** mode (analogous to *f.lux*'s fast mode).
- **Interpolation curve (*easing*):** Prefer **cosine easing** or **smoothstep** over pure linear Kelvin interpolation:
  $$\alpha_{\text{smooth}}(t) = 3t^2 - 2t^3 \quad \text{or} \quad \alpha_{\text{cos}}(t) = \frac{1 - \cos(\pi t)}{2}, \quad t \in [0, 1]$$
  Additionally, interpolating in **mireds** ($M = 10^6 / T$) produces far more perceptually uniform steps than linear Kelvin interpolation, because the human eye is much more sensitive to a 500 K shift between 2000–2500 K than between 6000–6500 K.

---

## 6. Recommended Algorithm: Kelvin → Gamma RGB Multipliers

### 6.1 Comparison: Tanner Helland vs. CIE Blackbody (Redshift / Ingo Thies)

- **Tanner Helland (log/power heuristic):** Designed for fast graphics in integer sRGB (0–255). It divides `T / 100` and applies piecewise empirical fits (`<= 66` and `> 66`) using natural logs and powers. **Issues for a display filter:**
  1. Implicitly bakes in an undocumented non-linear sRGB gamma curve.
  2. **Does not return neutral white `(1.0, 1.0, 1.0)` at D65 (6500 K)**, returning `(1.0000, 0.9965, 0.9806)` instead and introducing a slight yellow cast when the filter should be "off."
  3. Between 1000 K and 2700 K it overestimates the green channel relative to the Planckian locus, reducing the depth of warm nighttime filtering.
- **CIE Blackbody + Daylight (Ingo Thies / `jonls/redshift` `src/colorramp.c`):** Precomputed by integrating Planck's radiation law (< 5000 K) and the CIE daylight standard ($\ge 5000\text{ K}$) against the CIE 1931 colorimetric observer. **Advantages:**
  1. Exact white point `(1.0000, 1.0000, 1.0000)` at **6500 K**.
  2. Faithful to color physics and battle-tested for over a decade in production on Linux (*Redshift*, *gammastep*).
  3. A LUT from 1000 K to 6500 K in 100 K steps holds just **56 `f32` triplets** ($\approx 672$ bytes). It is faster than calling `ln()` and `powf()`.

### 6.2 Comparison Table of RGB Multipliers (`[0.0, 1.0]`)

| Temp. (K) | Tanner Helland `(R, G, B)` | CIE / Redshift (Ingo Thies) `(R, G, B)` | Notable Difference |
| :---: | :---: | :---: | :--- |
| **1000 K** | `(1.0000, 0.2664, 0.0000)` | `(1.0000, 0.1817, 0.0000)` | TH has +0.085 more green (less red/amber). |
| **1900 K** | `(1.0000, 0.5167, 0.0000)` | `(1.0000, 0.5194, 0.0000)` | Very close; both clamp `B = 0.0`. |
| **2700 K** | `(1.0000, 0.6538, 0.3428)` | `(1.0000, 0.6765, 0.3479)` | TH slightly lower in green (-0.023). |
| **3500 K** | `(1.0000, 0.7550, 0.5523)` | `(1.0000, 0.7799, 0.5464)` | Very close in blue; green -0.025 in TH. |
| **4500 K** | `(1.0000, 0.8531, 0.7350)` | `(1.0000, 0.8686, 0.7369)` | TH lower in green (-0.016). |
| **5000 K** | `(1.0000, 0.8942, 0.8076)` | `(1.0000, 0.9020, 0.8147)` | TH lower in green (-0.008) and blue (-0.007). |
| **6500 K** | `(1.0000, 0.9965, 0.9806)` | `(1.0000, 1.0000, 1.0000)` | **TH is not neutral at D65** (-0.019 in blue). |

> **Source note:** CIE / Redshift values above are taken verbatim from upstream `jonls/redshift` `src/colorramp.c` (Ingo Thies, 2013), matching `crates/ezeyes-core/src/color.rs`.

### 6.3 Implementation Recommendation for `ezeyes`
1. **Use the Ingo Thies / CIE 1931 LUT (`[1000 K ..= 6500 K]` in 100 K steps)** with linear interpolation between adjacent entries (and clamping at the bounds).
2. **Multiply the RGB factors by the brightness scalar** in the same step before populating the OS gamma ramp:
   ```text
   ramp_r[i] = pow(i / (N - 1), gamma_r) * (mult_r * brightness)
   ```
   (or the direct equivalent `min(1.0, v) * mult * brightness` depending on the backend: XRandR/Wayland/DXGI/CoreGraphics).
3. **Interpolate timed transitions in mireds** ($M = 10^6 / T$) using `smoothstep` or `cosine easing`, then convert back to Kelvin to query the LUT.
4. **Guarantee exact identity at 6500 K and 100% brightness:** return exact `(1.0, 1.0, 1.0)` to avoid rounding error or residual tint when the filter is off.

---

## 7. Accessibility (Color Blindness / CVD)

Color vision deficiencies (CVD) affect roughly 8% of men and 0.5% of women. Blue light filters interact differently depending on the type:

- **Tritanopia / tritanomaly (S-cone deficiency — blue/yellow):** By heavily attenuating the short-wavelength (blue) band, warm filters compress the exact portion of the spectrum these users already have the most trouble distinguishing. At presets $\le 2700\text{ K}$, blues, dark grays, and soft yellows can collapse together.
- **Protanopia and deuteranopia (L- or M-cone deficiency — red/green):** Although the filter targets the blue band, shifting the white point alters **relative luminance contrast** between pairs such as white/yellow or blue/green, affecting the brightness cues many CVD users rely on to tell UI elements apart.

**Design recommendations for `ezeyes`:**
1. **Never rely on color alone in the `ezeyes` UI:** use icons, shapes, text labels, and luminance contrast (active/inactive state, warnings, solar curve charts).
2. **Moderate filter / warm limit mode for CVD:** offer an accessibility option that automatically floors the minimum temperature (e.g., **$\ge 3000\text{ K}$** or **$\ge 3400\text{ K}$**) and prioritizes **brightness reduction** over extreme orange shift.
3. **Global quick-pause shortcut:** essential for users who need to check exact colors momentarily (design, editing, color-coded navigation).
4. **Do not confuse the filter with color-blindness correction:** clearly state in the app that a warm filter does not replace operating-system color accessibility tools.

---

## 8. References

1. **CIE (2018).** *CIE S 026/E:2018 — CIE System for Metrology of Optical Radiation for ipRGC-Influenced Responses to Light*. Commission Internationale de l'Éclairage. DOI: [10.25039/S026.2018](https://doi.org/10.25039/S026.2018)
2. **Lucas, R. J., et al. (2014).** *Measuring and using light in the melanopsin age*. Trends in Neurosciences, 37(1), 1–9. DOI: [10.1016/j.tins.2013.10.004](https://doi.org/10.1016/j.tins.2013.10.004)
3. **Brown, T. M., et al. (2022).** *Recommendations for daytime, evening, and nighttime indoor light exposure to best support physiology, sleep, and wakefulness in healthy adults*. PLOS Biology, 20(3), e3001571. [PubMed Summary](https://pubmed.ncbi.nlm.nih.gov/35298459/) · [PLOS Biology](https://journals.plos.org/plosbiology/article?id=10.1371/journal.pbio.3001571)
4. **Chang, A.-M., Aeschbach, D., Duffy, J. F., & Czeisler, C. A. (2015).** *Evening use of light-emitting eReaders negatively affects sleep, circadian timing, and next-morning alertness*. PNAS, 112(4), 1232–1237. DOI: [10.1073/pnas.1418490112](https://doi.org/10.1073/pnas.1418490112)
5. **Nagare, R., Plitnick, B., & Figueiro, M. G. (2019).** *Does the iPad Night Shift mode reduce melatonin suppression?* Lighting Research & Technology, 51(3), 373–383. DOI: [10.1177/1477153517748189](https://doi.org/10.1177/1477153517748189)
6. **Duraccio, K. M., Zaugg, K. K., Blackburn, R. C., & Jensen, C. D. (2021).** *Does iPhone night shift mitigate negative effects of smartphone use on sleep outcomes in emerging adults?* Sleep Health, 7(4), 478–484. DOI: [10.1016/j.sleh.2021.03.005](https://doi.org/10.1016/j.sleh.2021.03.005)
7. **Singh, S., Keller, P. R., Busija, L., McMillan, P., Makrai, E., Lawrenson, J. G., Hull, C. C., & Downie, L. E. (2023).** *Blue-light filtering spectacle lenses for visual performance, sleep, and macular health in adults*. Cochrane Database of Systematic Reviews, 2023(8), CD013244. DOI: [10.1002/14651858.CD013244.pub2](https://doi.org/10.1002/14651858.CD013244.pub2)
8. **Harvard Health Publishing.** *Blue light has a dark side*. Harvard Medical School. [Harvard Health article](https://www.health.harvard.edu/staying-healthy/blue-light-has-a-dark-side)
9. **American Medical Association (2016).** *AMA adopts guidance to reduce harm from high intensity street lights* (CSAPH Report 2-A-16 policy, 3000 K limit for nighttime outdoor lighting). [DarkSky press release / AMA summary](https://darksky.org/news/ama-report-affirms-human-health-impacts-from-leds/)
10. **Redshift (`jonls/redshift`).** *`src/colorramp.c` — Blackbody/CIE 1931 table (Ingo Thies, 2013)*. [GitHub repository](https://github.com/jonls/redshift/blob/master/src/colorramp.c)
11. **Helland, T. (2012).** *How to Convert Temperature (K) to RGB: Algorithm and Sample Code*. [tannerhelland.com](https://tannerhelland.com/2012/09/18/convert-temperature-rgb-algorithm-code.html)
