# COCOMO II.2000 & COCOMO 81 Engineering Report — `chiochompi` (`@chiochompi`)

- **Repository:** https://github.com/cyberia-org/chiochompi
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/chiochompi/cocomo.html
- **Reference:** [YouTube `@chiochompi`](https://youtube.com/@chiochompi)
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `docs/COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets (`web/assets/avatar.jpg`)

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 3 | 704 | 86 | 1 | **617** |
| Rust (`crates/*`) | 4 | 317 | 29 | 7 | **281** |
| Manifests, CI & Scripts | 3 | 66 | 6 | 0 | **60** |
| Markdown Docs (`README.md`) | 1 | 24 | 6 | 0 | **18** |
| Other Config (`.gitignore`, `LICENSE`) | 2 | 23 | 4 | 0 | **19** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **958** |
| **All Tracked Text Total** | **13** | — | — | — | **995** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 0.958$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.958 | 2.29 | 348.7 | 3.43 | 0.67 | **$25,827** | **21,95,302** |
| Basic COCOMO 81 — Semi-Detached | 0.958 | 2.86 | 434.6 | 3.61 | 0.79 | **$32,187** | **27,35,898** |
| COCOMO II.2000 — Nominal | 0.958 | 2.80 | 426.3 | 5.09 | 0.55 | **$31,571** | **26,83,517** |
| COCOMO II.2000 — Classical Calibrated | 0.958 | 1.31 | 198.5 | 3.98 | 0.33 | **$14,699** | **12,49,373** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.958 | 0.58 | 88.1 | 3.13 | 0.19 | **$6,528** | **5,54,842** |

### B. All Tracked Text ($K = 0.995$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 0.995 | 2.39 | 362.9 | 3.48 | 0.69 | **$26,875** | **22,84,414** |
| Basic COCOMO 81 — Semi-Detached | 0.995 | 2.98 | 453.4 | 3.67 | 0.81 | **$33,583** | **28,54,516** |
| COCOMO II.2000 — Nominal | 0.995 | 2.92 | 444.4 | 5.16 | 0.57 | **$32,914** | **27,97,710** |
| COCOMO II.2000 — Classical Calibrated | 0.995 | 1.36 | 206.3 | 4.03 | 0.34 | **$15,281** | **12,98,886** |
| COCOMO II.2000 — AI-Tools Calibrated | 0.995 | 0.60 | 91.4 | 3.17 | 0.19 | **$6,770** | **5,75,446** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **958 SLOC** (`10` files) | **995 SLOC** (`13` files) |
| **COCOMO II.2000 — Nominal** | **2.80 PM** · 5.09 mo · **$31,571** (`26,83,517 INR`) | 2.92 PM · 5.16 mo · **$32,914** (`27,97,710 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **1.31 PM** · 3.98 mo · **$14,699** (`12,49,373 INR`) | 1.36 PM · 4.03 mo · **$15,281** (`12,98,886 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.58 PM** · 3.13 mo · **$6,528** (`5,54,842 INR`) | 0.60 PM · 3.17 mo · **$6,770** (`5,75,446 INR`) |

---

## 4. Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`, `Cost_INR = Cost_USD × 85`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
- **AI-Tools Calibrated:** `ΣSF = 5.22`, `E_exp = 0.9622`, `F = 0.29044`, `EAF = 0.205543` (`TOOL = Very High`)

---

## 5. AI Tools (Pro LLM) & 2-Laptop Depreciation Cost Analysis (USD & INR)

| Cost Scenario | LLM Share (USD / INR) | HW Depr. (USD / INR) | Total Direct (USD) | Total Direct (INR) | vs. Classical | vs. AI-Tools | Direct Savings |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-Month Actual Sprint (6.8% pro-rata HW) | $24 / 2,043 | $2 / 151 | **$26** | **2,195** | **569x** | **253x** | 99.60% |
| COCOMO II.2000 AI-Tools (3.13 mo, full 2 laptops) | $24 / 2,043 | $82 / 6,962 | **$106** | **9,005** | **139x** | **62x** | 98.38% |
| COCOMO II.2000 Classical (3.98 mo, full 2 laptops) | $24 / 2,043 | $104 / 8,842 | **$128** | **10,886** | **115x** | **51x** | 98.04% |
| Full 100% CapEx Upper Bound (6.8% of $941 / 80,000 INR) | $24 / 2,043 | $64 / 5,449 | **$88** | **7,492** | **167x** | **74x** | 98.65% |

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **2** attributed AI session(s) and enriched via `gh` for `cyberia-org/chiochompi`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`cyberia-org/chiochompi`](https://github.com/cyberia-org/chiochompi) (Public, `109 KB` on GitHub) |
| **Primary Language (`gh`)** | `HTML` |
| **Attributed AI Sessions** | **2** |
| **Deduplicated Brain Data** | **1.04 MB** (`1,062.4 KB`) |
| **Raw Brain On-Disk Footprint** | 1.34 MB (`1,369.7 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **17,412** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `1.09 KB/SLOC` (`17.9 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `9.75x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$6,619** (`5,62,642 INR`, `0.59 PM`) |
| **Brain-Weighted Pro LLM Allocation (1.22% share)** | **$4** (`366 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 152.3 KB | 0.15 MB | 14.3% |
| Steps, Tasks & Messages | 95.9 KB | 0.09 MB | 9.0% |
| Scratch Scripts (`scratch/`) | 120.5 KB | 0.12 MB | 11.3% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 693.7 KB | 0.68 MB | 65.3% |

<!-- END_BRAIN_DATA_ADDENDUM -->
