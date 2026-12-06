# Methods for a "go / stop / sample more" land-valuation engine (gold and ionic-clay REE)

Scope note for the report writer. These notes cover six engine parts: resource uncertainty, method selection, ranged economics, value of information (VOI), closure cost, and footprint metrics. A seventh section covers open-source code and how the engine fits the existing sampler. They avoid repeating the price, AISC, cut-off and ionic-clay capex/opex tables already in `reports/Gold and rare earth discovery data.md` and `reports/Malaysia jungle discovery and mining app.md`, and point back to them instead.

Labels used:
- **Sourced**: a claim carries a link I saw in a search result this session.
- **(via earlier report)**: the claim comes from the earlier reports' own citations, which I did not re-check.
- **(standard method, not verified this session)**: textbook formulas and defaults I wrote from domain knowledge. They are scaffolding to check against Rendu, Hustrulid or the SME Handbook before release.

Research limits: this session's network blocked direct page fetches for wa.gov.au, sintef.no, doi.org and mdpi.com. So most findings rest on search-result excerpts, not full texts. These hosts would need to be allowed in the session's network settings to fetch them.

Existing code to align with: `apps/deck/src/data/volumetrics-model.ts`, read only. It has a seeded mulberry32 RNG (`random(seed)`), a triangular inverse-CDF sampler (`triangular(range,u)`), and independent sampling with 4,000 runs by default and seed 2026. It reports exceedance-convention percentiles (`exceeded(sorted, 0.9)` = P90 = low case), a `mostLikely` case, and a one-at-a-time `tornado()` that sets each input to its P10/P90 values.

---

## 1. Estimating tonnes and grade with uncertainty from sparse samples

### Takeaway
At the auger or pit stage, use a seeded volumetric Monte Carlo: area × thickness × dry density × grade (× leachable fraction for REE). It is the same form as the existing `inPlace()` and can reuse the sampler directly. Add conditional geostatistical simulation (SGS or GSTools `CondSRF`) once a prospect has about 30 or more spatially spread samples. Its realizations feed both the economics and the VOI calculation. Kriging variance is cheap and good for ranking "where is the model blind". It does not depend on the sample values, so it should not be used alone for value-at-risk.

### Cited Findings
- **Ionic-clay density, sourced analogue.** The Tantalus (Madagascar) NI 43-101 lists a Measured resource of about 40.1 Mt in 35.9 million m³, a bulk density of about **1.12 t/m³**. It used 4,412 pits and 359 drill holes. — [SGS Canada NI 43-101 for Tantalus, 2016 (SGX filing)](https://links.sgx.com/1.0.0/corporate-announcements/LHQ3DXU7H7RN0R9F/413768_Updated%20NI%2043-101%20Technical%20Report%20issued%20by%20SGS%20Canada%20Inc%20-%2010%20June%202016%20-%20Final.pdf)
- **Makuutu (Uganda) practice.** Density comes from many in-situ dry bulk density measurements on drill core: 487 in one update and 603 in a later phase. The regolith is **10–20 m thick from surface**. — [Ionic Rare Earths ASX release](https://wcsecure.weblink.com.au/pdf/IXR/02517527.pdf); [IXR resource update](https://wcsecure.weblink.com.au/pdf/IXR/02806927.pdf)
- **Malaysian sources exist but gave no project-level density or thickness in the excerpts.** These are the NRES business model for ion-adsorption clay REE and the Geological Society of Malaysia guideline note (GN-1, Aug 2026). — [NRES business model](https://www.nres.gov.my/ms-my/pustakamedia/Penerbitan/Business%20Model%20for%20the%20Development%20of%20Ion-Adsorption%20Clay%20Rare%20Earths%20Industry%20in%20Malaysia.pdf); [GSM GN-1](https://gsm.org.my/wp-content/uploads/2026/08/GN-1-5.8.2026.pdf)
- **Ion-adsorption deposits have the lowest cut-off grade of any producing REE deposit type.** Enrichment depends on pH and clay chemistry, and a low-erosion setting is needed to preserve it. — search excerpts of [Nature Reviews Earth & Environment review](https://www.nature.com/articles/s43017-022-00301-z.pdf) and [Brighton research portal](https://research.brighton.ac.uk/en/publications/ion-adsorption-mineralisation-in-regolith-hosted-ree-deposits/)
- **GSTools supports conditioned random fields**, which are simulations that honour the data. The API is `krige = gs.krige.Ordinary(model, cond_pos, cond_val)` then `gs.CondSRF(krige)`, with an "ensemble of conditioned 2D fields" example. Kriging classes include Simple, Ordinary, Universal, ExtDrift and Detrended. Newer versions add collocated cokriging and plurigaussian simulation. — [GSTools GitHub](https://github.com/Geostat-Framework/GSTools); [GSTools docs](https://geostat-framework.readthedocs.io/projects/gstools/en/latest/search.html)
- **Gold sampling variance is hard.** Gy's sampling formulas have had "limited success" for gold, which needed empirical corrections from tests at four gold deposits. — [CIM paper, via earlier research notes](https://store.cim.org/en/geostatistical-determination-of-sample-variances-in-the-sampling-of-broken-gold-ores)
- **Malaysian gold grade benchmark (via earlier report).** Selinsing (Pahang) processed 941,525 t at **1.66 g/t** in the year to June 2026, with about 88.8% recovery in Q4. — [Monument FY2026](https://www.manilatimes.net/2026/09/30/tmt-newswire/globenewswire/monument-reports-fourth-quarter-and-fiscal-2026-results/2435706)

### Inferences
**A. Volumetric Monte Carlo** (standard method; the structure mirrors `inPlace()`):
```
tonnes      T  = A [m²] × h [m] × ρ_dry [t/m³] × f_mineralised   (f = share of area/thickness above cut-off)
REE         TREO_kg     = T × g_TREO[ppm] / 1000              (ppm = g/t)
            leachable_kg = TREO_kg × f_ionic                   (f_ionic = exchangeable share from desorption tests)
            payable_value = leachable_kg × R_process × payability × Σ_i (w_i × P_i)   (w_i = oxide share of each element in the basket)
gold        oz = T × g[g/t] / 31.1035 ;  recoverable oz = oz × R
```
Suggested default ranges. Label all of these **unverified starting priors**, to be replaced by PMC data.

| Input | Ionic clay REE | Gold (orogenic, Central Belt) | Basis |
|---|---|---|---|
| Dry density ρ | 1.1–1.6 t/m³, mode about 1.3 | Oxide/saprolite 1.8–2.3, transitional 2.3–2.6, fresh 2.6–2.8 | Tantalus 1.12 and Makuutu measured density (sourced); gold values are textbook ranges (unverified) |
| Mineralised thickness h | 3–15 m within a 10–20 m regolith (pallid/mottled clay zone) | Vein/shear width 1–10 m (lode); bulk zones wider | Makuutu 10–20 m (sourced); the rest is unverified |
| Grade | TREO 300–2,000 ppm (lognormal) | 0.5–5 g/t (lognormal, heavy right tail) | Unverified; check against PMC assays |
| Ionic/leachable fraction f_ionic | 0.2–0.8 (very site-specific) | n/a | Unverified; measure with a standard 0.5 M ammonium sulfate desorption test |
| Area A | Polygon from mapping/radiometrics ± boundary buffer | Strike length × down-dip extent | Geometry from the GIS |

- **Distributions.** Triangular is fine for geometry and density. For grade use **lognormal**, fitted to log-assays (μ̂, σ̂ of ln g). The mean grade of a lognormal is exp(μ+σ²/2), so a triangular fitted to raw assays understates upside and mis-centres the mean. Add a `lognormal(mu, sigma, u)` sampler (inverse normal CDF of u) alongside `triangular()`. That keeps the seeded single-uniform-per-input design.
- **Uncertainty in the mean grade with few samples** (standard method, not verified this session). For n log-assays, the mean of ln g follows a Student-t: μ ~ μ̂ + t_{n−1}·σ̂/√n. Then sample σ² from a scaled inverse-χ² (σ̂²(n−1)/χ²_{n−1}). This is the conjugate noninformative Bayesian posterior. Each run draws (μ, σ) and then mean grade = exp(μ+σ²/2). It is easy to code and widens properly when n is 5–20. If samples are spatially clustered, shrink n to an "effective n" (for example, one per declustering cell), because nearby pits are not independent.
- **Correlation matters.** Thickness and grade, and density and grade, are often correlated. Independent sampling (the current `monteCarlo`) can over- or under-state the spread. Add an optional Gaussian copula: draw correlated normals with a Cholesky factor, map to u by Φ, then feed the existing inverse CDFs. This keeps seeding deterministic.
- **Kriging variance** (standard). Ordinary kriging variance σ²_OK(x0) = C(0) − Σ λ_i C(x_i,x0) − μ_L, where μ_L is the Lagrange multiplier. It depends only on sample geometry and the variogram, not on the values. It is useful as a "data-gap map", but it understates risk where grade is high, because of the proportional effect. Do not use it alone as the grade-uncertainty band for economics.
- **Sequential Gaussian simulation (SGS)** (standard GSLIB algorithm, not verified this session):
  1. Decluster the data.
  2. Normal-score transform the grades.
  3. Fit a variogram to the normal scores.
  4. Visit grid nodes along a random path. At each node, run simple kriging on the data plus previously simulated nodes to get mean m and variance s². Draw m + s·z and add it to the conditioning set.
  5. Back-transform.
  6. Repeat for 50–200 realizations.
  7. Apply the cut-off and economics to each realization, giving P10/P50/P90 tonnes, grade and NPV.
  GSTools' `CondSRF` is a different algorithm (kriging plus a conditioned spectral random field) but serves the same purpose and is simpler to use. GeostatsPy has an `sgsim` port (unverified this session).
- **When to switch from volumetric MC to geostatistics.** Variograms are not reliable with very few samples. A common rule of thumb is about 30 or more pairs per lag and about 50 or more samples (Journel & Huijbregts-style guidance; unverified). Below that, use volumetric MC with Bayesian mean-grade uncertainty and borrow variogram ranges from analogues for VOI only.
- **Malaysian context.** For gold, use the PMC drill and assay data or public Selinsing figures as a grade-scale sanity check (1.66 g/t is processed grade after dilution).

### Gaps
- No published Malaysian ionic-clay density, thickness or ionic-fraction values were found. The NRES and GSM documents might hold them, but their text could not be fetched.
- I did not verify typical TREO grade or ionic-fraction ranges across Asian ionic-clay deposits. The defaults in the table are unverified priors.
- I did not verify gold oxide and fresh densities or Central Belt vein widths against a Malaysian source.

---

## 2. Selecting the extraction and processing method

### Takeaway
Build it as two layers. **First, hard screening rules** that remove infeasible methods: for example, no in-situ leaching (ISL) without a confining false floor, and no plain cyanidation on refractory sulfide ore. **Second, a weighted multi-criteria score.** Use AHP to derive weights from PMC's geologists, then TOPSIS to rank the surviving options. Report the ranking beside each option's own Monte Carlo NPV, so the "method" choice is also an economic choice. The UBC and Nicholas scoring tables suit underground/open-pit geometry. Ionic clay and gold processing need custom criteria tables.

### Cited Findings
- **Nicholas and UBC are the standard first-pass screens.** UBC (Miller, Pakalnis & Poulin 1995) modifies Nicholas and puts more weight on stoping methods. Nicholas added a weighting factor in 1992. Their main weakness is that they ignore how much each criterion matters. — [Ali & Kim style TOPSIS + modified UBC paper (BazTech PDF)](https://yadda.icm.edu.pl/baztech/element/bwmeta1.element.baztech-9ae96e1c-9d95-4e17-8474-891b31bf9388/c/Selection_mining_methods_via_multiple_criteria_decision_analysis_using_TOPSIS_and_modification_of_the_UBC_method.pdf); [Methodology for underground mining method selection](https://dbc.wroc.pl//Content/121612/16_Methodology_fo_underground.pdf)
- **UBC criteria** include general shape, ore thickness, ore plunge, grade distribution, rock quality designation (RQD) and rock substance strength (RSS). — [same BazTech paper](https://yadda.icm.edu.pl/baztech/element/bwmeta1.element.baztech-9ae96e1c-9d95-4e17-8474-891b31bf9388/c/Selection_mining_methods_via_multiple_criteria_decision_analysis_using_TOPSIS_and_modification_of_the_UBC_method.pdf)
- **The common workflow is AHP for weights, then TOPSIS or PROMETHEE for ranking.** TOPSIS cannot check judgment consistency or elicit weights, so it depends on AHP. One iron-mine case found AHP more effective and picked open pit. A modified-UBC TOPSIS tool runs in an Excel sheet. — [IIETA MMEP paper](https://iieta.org/journals/mmep/paper/10.18280/mmep.100516); [UGD TOPSIS paper](https://eprints.ugd.edu.mk/30705/1/Trud%20131.%20Underground%20mining%20method%20selection%20with%20the%20application%20of%20TOPSIS%20method.pdf); [Nature Index topic](https://www.nature.com/nature-index/topics/l4/multi-criteria-decision-making-in-mining-method-selection)
- **A hierarchical-clustering comparison** of UBC and Nicholas against AHP, EDAS, PROMETHEE II, TOPSIS and VIKOR found results closer to UBC than to Nicholas for its deposit. — [AGRIS record](https://agris.fao.org/search/fr/records/68b6dc0768d9e6806700a9ee)
- **Ionic clay: ISL needs a confining floor.** In-situ leaching is "more suitable for rare earth ores with false floors and few ore body cracks". Where there is no false floor and the ore is cracked, leachate leaks and pollutes groundwater (Chinese review, search excerpt). — search result cluster incl. [Springer GGGR paper](https://link.springer.com/content/pdf/10.1007/s40948-023-00661-w.pdf) and [Frontiers in Earth Science 2023](https://public-pages-files-2025.frontiersin.org/journals/earth-science/articles/10.3389/feart.2023.1212017/xml)
- **Ionic clay: permeability and swelling.** Clay swelling and shrinkage directly affect leaching permeability, especially for ISL. The unsaturated permeability coefficient falls as leach-solution concentration rises, at the same matric suction. — same search cluster ([MDPI Minerals 13/9/1223](https://www.mdpi.com/2075-163X/13/9/1223/html))
- **Ionic clay: landslides** are "one of the most deadly potential safety hazards in in-situ leaching". A Journal of Rare Earths critical review (He et al., 342 publications) names permeability and slope instability as key bottlenecks. Its priorities include improving seepage and inhibiting clay expansion. — search excerpts ([RGN 2024 via DOAJ](https://doaj.org/article/8631a58333a2403eabb52bde66b7aa45))
- **Heap-leach risk.** Some leach solutions make clay swell and disperse, which cuts heap permeability. — [911Metallurgist (secondary)](https://www.911metallurgist.com/blog/prevent-permeability-loss-heap-leaching/)
- **Ion-adsorption deposits use simple ammonium sulfate leaching, in situ, heap or tank.** — [Nature Reviews Earth & Environment](https://www.nature.com/articles/s43017-022-00301-z.pdf)
- **Projects outside China use heap or tank leaching, not ISL**: Colossus, Makuutu and Caldeira. No ISL feasibility study with costs was found (via earlier report). See `reports/Malaysia jungle discovery and mining app.md`, Table 4.
- **Gold processing:**
  - Low-grade ores are more likely to be heap leached. Typical heap-leach recoveries are 60–80%.
  - Refractory ore (gold locked in sulfides) needs pretreatment: flotation, then pressure oxidation or bio-oxidation.
  - Mild preg-robbers can be handled by CIL. Strong preg-robbers may need roasting or chlorination. Ores that are both preg-robbing and refractory are "double refractory".
  - Keeping preg-robbing ore separate and maximising gravity recovery helps overall recovery.
  - Mineralogy is the key to flowsheet choice.
  — [Mining Magazine "Gold processing 101"](https://miningmagazine.com/plant/news/1331633/gold-processing-101); [Britannica](https://www.britannica.com/technology/gold-processing/Mining-and-concentrating); [Adams, Gold Ore Processing (Elsevier)](https://shop.elsevier.com/books/gold-ore-processing/adams/978-0-444-63658-4)
- **Malaysian gold flowsheet precedent (via earlier report).** Selinsing switched to selling a sulfide flotation concentrate, which takes cyanide off site. Raub's CIL plant drew a social-licence backlash. See `reports/Malaysia jungle discovery and mining app.md`.

### Inferences
**AHP and TOPSIS formulas** (standard, Saaty / Hwang & Yoon; not verified this session):
```
AHP:  pairwise matrix A (a_ij on 1–9 scale, a_ji = 1/a_ij); weights w = principal eigenvector (normalised)
      λ_max from A·w;  CI = (λ_max − n)/(n − 1);  CR = CI / RI(n);  accept if CR < 0.10
      RI: n=3 0.58, n=4 0.90, n=5 1.12, n=6 1.24, n=7 1.32, n=8 1.41, n=9 1.45
TOPSIS: decision matrix x_ij (option i, criterion j); r_ij = x_ij / sqrt(Σ_i x_ij²); v_ij = w_j r_ij
      A+ = best v per criterion (max for benefit, min for cost), A− = worst
      S_i+ = ||v_i − A+||, S_i− = ||v_i − A−||;  C_i = S_i− / (S_i+ + S_i−)  → rank by C_i (higher better)
Nicholas scoring: each method × criterion gets 0–4 (4 preferred) or −49 (eliminates); sum = suitability
```
Implementation tip: run TOPSIS **inside the Monte Carlo**, with the NPV per option as one criterion. Report "probability option k ranks first" rather than a single ranking.

**Ionic-clay method screen** (my synthesis of the cited qualitative criteria; thresholds are **unverified and must be set with PMC/JMG**):

| Criterion | ISL | Heap leach | Tank/agitated leach |
|---|---|---|---|
| Confining false floor / intact low-permeability bedrock under ore | **Required** (hard rule) | Not required | Not required |
| Slope / landslide risk (monsoon pore pressure) | Exclude on steep or unstable slopes (threshold to set, for example a slope-angle limit from geotech) | Moderate (pad on flatter ground) | Lowest |
| Regolith permeability | Needs adequate, uniform permeability; swelling clays bad | Needs a free-draining heap; swelling or dispersive clays bad | Insensitive |
| Groundwater depth / nearby wells and streams | Shallow water table or nearby users is a strong negative | Liner protects | Plant footprint only |
| Ionic fraction and kinetics | Must leach well at ambient conditions | Same | Can push recovery with stronger conditions |
| Capex / opex | Lowest capex, uncertain recovery, long liability tail (via earlier report) | Medium | Highest; used where recovery and control matter |
| Land disturbance | Low surface excavation, high subsurface risk | Full excavation of ore zone, backfill possible | Full excavation |

**Gold method screen** (standard rules of thumb, unverified this session):
- **Gravity** if gravity-recoverable gold (GRG test) is significant.
- **Heap leach** for oxide, low-grade, coarse-crush-amenable ore (column tests); recovery 60–80% (sourced).
- **CIL/CIP** for free-milling ore at higher grade (bottle-roll recovery often above 85–90%).
- **Flotation to concentrate** for sulfide or refractory ore, sold to a smelter or treated by POX/BIOX. This is the Selinsing route and avoids on-site cyanide.
- **Strong preg-robbers** need a special route.
- **Open pit vs underground**: compare the open-pit cut-off grade (plus waste cost × strip ratio) with the underground cut-off. Cut-off formula and Equinox benchmarks (0.30 g/t open pit vs 1.21 g/t underground) are in the earlier report. Break-even strip ratio SR_max = (value per t ore − ore cost per t) / waste cost per t (standard).

### Gaps
- No quantitative ISL thresholds (slope angle, hydraulic conductivity, depth to bedrock, water-table depth) were found in a primary source; full texts could not be fetched. The He et al. Journal of Rare Earths review and the Chinese GB/T or industry rules would be the next sources.
- No published heap/CIL grade crossover threshold was found for gold. The Adams textbook is the likely source.
- Nicholas 1981 scoring tables were not retrieved this session.

---

## 3. Ranged economics (Monte Carlo DCF, NPV/IRR distributions, P(NPV>0))

### Takeaway
Use an annual after-tax DCF per simulation run, fed by:
- resource realizations (section 1);
- a method-specific recovery and cost set (section 2);
- price paths;
- capex/opex uncertainty;
- royalty (state-specific, configurable);
- **24% Malaysian corporate tax**;
- closure cost (section 5).

Output the NPV distribution, P90/P50/P10 in the same exceedance convention as `volumetrics-model.ts`, P(NPV>0), IRR distribution, payback and a tornado. Size throughput from tonnage with Taylor's rule, or better Long (2009), and scale capex with a power law.

### Cited Findings
- **Malaysian corporate income tax is 24%** standard. Resident SMEs get lower scale rates, and non-residents pay 24%. — [PwC Malaysia Tax Booklet](https://www.pwc.com/my/en/publications/mtb/corporate-income-tax.html); [Deloitte Malaysia highlights 2026](https://www.deloitte.com/content/dam/assets-shared/docs/services/tax/2026/dttl-tax-malaysiahighlights-2026.pdf)
- **Mineral royalties are set by each state, not federally** (via earlier report). Kelantan raised its gold royalty from 10% to 15%, and the change is disputed. Pahang uses a rehabilitation trust fund. A national audit found royalty rates inconsistent across states. — [Azmi & Associates](https://www.azmilaw.com/insights/latest-update-on-legal-framework-and-regulations-for-the-mining-sector-and-mining-industry-in-malaysia/); [The Edge](https://theedgemalaysia.com/node/803632); [Malay Mail](https://www.malaymail.com/news/malaysia/2020/06/11/pahang-to-review-mining-activities-regulations-says-state-secretary/1874518)
- **Taylor's rule (USGS form).** Daily capacity scales with tonnage^0.75; mine life (years) = 0.2 × tonnage^0.25, assuming 350 operating days per year. — [USGS OFR 2000-349](https://pubs.usgs.gov/of/2000/0349/report.pdf)
- **Long (2009) re-estimated the rule.** Capacity grows proportionally less than reserves, and the 0.75 slope was not significantly different. A later paper found Taylor's rule underperformed against recent data and **recommends Long's relationship for exploration-stage evaluations**. — [USGS publication page](https://www.usgs.gov/publications/a-test-and-re-estimation-taylors-empirical-capacity-reserve-relationship); [Boletín Geológico y Minero paper](https://bgm.revistas.csic.es/index.php/bgm/article/view/209)
- **USGS/USBM simplified cost models use Y = A·X^B**, with X the daily capacity in short tons. Each mining or milling method has its own fitted capital and operating equations. — [USBM IC 9298 "Simplified cost models for prefeasibility"](https://pubs.usgs.gov/usbmic/ic-9298/html/camm5sfo.htm)
- **Worked example.** Doubling the inventory raises indicated capacity about 68% (2^0.75 ≈ 1.68). This is a non-peer-reviewed guide. — [Umbrex](https://umbrex.com/?p=401379)
- **Benchmarks (via earlier report).**
  - Industry AISC was a record $1,930/oz in Q2 2026. Gold was about $3,667/oz on 2 Dec 2026.
  - NPV discount rates are usually 5% for gold and 8–10% for REE.
  - Developers trade at 0.3–0.6× P/NAV.
  - For REE, MREC payability is 70–85%, and the Colossus DFS gives C1 opex of about US$9.84/kg REO.
  - Western NdPr sits near a US$110/kg floor.
  See `reports/Gold and rare earth discovery data.md` and the jungle-app report, Table 4.

### Inferences
**Annual DCF per run** (standard structure, not verified this session):
```
ore_t[t]   = min(capacity, remaining resource)                     # schedule; pre-strip / ramp-up year optional
metal[t]   = ore_t × grade × recovery_method                       # oz Au or kg REO (× f_ionic × R for clay)
Revenue    = metal × price[t] × payability                         # MREC payability 0.70–0.85; doré ~0.999; concentrate lower
Royalty    = royalty_rate(state, commodity) × Revenue              # configurable table; gross-revenue basis by default
Opex       = mining $/t × (ore + waste) + processing $/t × ore + G&A $/yr
EBITDA     = Revenue − Royalty − Opex
Tax        = 0.24 × max(0, EBITDA − capital_allowances[t] − loss_carryforward)   # allowances: straight-line over life as placeholder
CF[t]      = EBITDA − Tax − Capex[t] − SustainingCapex[t] − ClosureCost[t] (+ working capital)
NPV        = Σ_t CF[t] / (1 + r)^(t + 0.5)    # mid-year convention optional
IRR        = r such that NPV = 0 (bisection on [−0.99, 5]; flag "no IRR" if CF never changes sign)
```
- **Capacity and life defaults.** In metric tonnes, Taylor gives life = 0.2·T^0.25, which implies capacity_tpd ≈ T^0.75 / (0.2 × 350) ≈ 0.0143·T^0.75. That is my algebra from the sourced form, and the constant needs checking against the USGS PDF. Draw ±30% around it as a sampled input.
- **Capex scaling.** Capex₂ = Capex₁ × (Q₂/Q₁)^b with b ≈ 0.6 (the generic "six-tenths rule" from process engineering). This was **not found in a mining source this session**. Prefer USBM IC 9298 method-specific A, B constants (escalated) or scale from the Table 4 ionic-clay projects.
- **Suggested input distributions** (unverified defaults, document them in the UI):

| Input | Distribution | Default |
|---|---|---|
| Gold price | Lognormal per year, or GBM / mean-reverting path; consider a flat-real deck plus a stress case | Centre on a consensus long-term deck, not the spot price; σ about 15–20%/yr |
| NdPr / basket price | Lognormal with policy floor/cap scenarios (US$110/kg DoD floor) | Wide; use a scenario switch (China-domestic vs western) |
| Grade, tonnes | From section 1 realizations (keeps spatial correlation) | — |
| Recovery | Triangular per method (gold heap 60–80% sourced; CIL about 85–95%; clay from tests) | — |
| Capex | Right-skewed triangular/lognormal; AACE Class 5 accuracy about −20…−50% / +30…+100% | Unverified AACE recollection |
| Opex | Triangular ±25–35% | Unverified |
| Royalty | Discrete scenario per state (for example 5 / 10 / 15%) | Kelantan 10→15% sourced via earlier report |
| Tax | Fixed 24% (sourced); capital allowance schedule a placeholder | — |
| Discount rate | Fixed per run (5% gold, 8–10% REE) with a sensitivity table | via earlier report |

- **Outputs to match the existing code.** NPV P90/P50/P10 (P90 = low), mean (= expected NPV), `mostLikely` (all modes), P(NPV>0) = share of runs with NPV>0, P(IRR > hurdle), and `tornado()` reused on NPV. Add **conditional value-at-risk** (mean of the worst 10%) as a "stop" signal.
- **Correlate price with cost**, for example through diesel and reagent costs, using the copula from section 1. Otherwise P(NPV>0) is overstated in high-price draws.
- **Go / stop / sample-more rule.** This rule is my design proposal; PMC sets the thresholds.
  - **Go** if P(NPV>0) ≥ 0.8 and P90 NPV > −(acceptable loss).
  - **Stop** if P(NPV>0) ≤ 0.2 or P10 NPV < sampling cost.
  - **Sample more** otherwise, *and* when VOI (section 4) exceeds the sampling cost.
- **Real options (brief).**
  - Expected NPV under uncertainty understates the value of the option to defer, expand or abandon.
  - A simple option to implement is **abandonment/deferral inside each run**: if a run's cumulative cash turns hopeless, close early and pay closure. Do this through a decision rule, not perfect foresight.
  - Full real-options methods (binomial lattice on price; least-squares Monte Carlo, Longstaff–Schwartz) are a later-phase item.
  - Not verified this session.

### Gaps
- No Pahang-specific royalty rate for gold or REE was found. It must come from the Pahang State Mineral Enactment or PMC.
- Malaysian mining capital allowances and the treatment of exploration expenditure were not retrieved. Ask a Malaysian tax adviser or PMC finance.
- The Taylor constant in metric units and the exact Long (2009) coefficients were not read from the primary PDFs.
- No mining-specific source for the 0.6 capex exponent was found.

---

## 4. Value of information: whether and where to sample more

### Takeaway
VOI is the expected value of deciding *after* seeing new data minus the value of deciding now. Collect the data if VOI is greater than its cost. With the Monte Carlo engine already in place, a small team can compute it by **preposterior simulation**:
1. Simulate "true" worlds from the current uncertainty.
2. Simulate what a proposed pit or hole would measure in each world.
3. Update.
4. Re-decide.
5. Average.

Perfect-information VOI (EVPI) is a cheap upper bound and a good first screen. For "where", rank candidate locations by local uncertainty × how much the local value can flip the decision, then run full VOI on the top few.

### Cited Findings
- **Core definitions.**
  - VOI = expected posterior value − prior value, for a risk-neutral decision maker who maximizes expected value.
  - If VOI exceeds the price of the data, buy it.
  - Perfect information gives the **upper bound** on VOI and is easier to compute.
  - Mining information sources include bulk samples, diamond or RC drilling, and airborne geophysics.
  — [Eidsvik lecture notes, NTNU](https://joeid.folk.ntnu.no/emnemodul/DA_VOI.pdf); [Eidsvik VOI slides](https://joeid.folk.ntnu.no/eagedays/VOI_5Jan21.pdf); [Eidsvik Geilo lecture 1](https://www.sintef.no/contentassets/11da6d67207348db98a30ddbdf3b0bba/lecture1_eidsvik_geilo.pdf)
- **Eidsvik & Ellefmo (2013)**, "The value of information in mineral exploration within a multi-Gaussian framework", *Mathematical Geosciences*. An NTNU preprint exists (S2-2012). A related paper on imperfect borehole data uses about 2,000 observations from a Norwegian oxide deposit. It puts VOI in money terms and compares the price of XRF/XMET measurements against their value. — [NTNU preprint](https://www.math.ntnu.no/preprint/statistics/2012/S2-2012.pdf); [CORE copy](https://core.ac.uk/download/357313023.pdf)
- **Textbook.** Eidsvik, Mukerji & Bhattacharjya, *Value of Information in the Earth Sciences* (Cambridge University Press, 2015), which combines spatial models with decision analysis. — [Cambridge index](https://assets.cambridge.org/97811070/40267/index/9781107040267_index.pdf)
- **Adaptive sampling.** Leung & Melkumyan (University of Sydney, 2026 arXiv preprint, not necessarily peer-reviewed) use Gaussian processes to value drill-hole information for ore-grade estimation. They find regular grids suboptimal in some situations, and an adaptive strategy targeting spatial complexity narrows the gap. — [arXiv 2605.23172](https://arxiv.org/pdf/2605.23172)
- **Sequential drilling as planning.** A 2023 *Geoscientific Model Development* paper treats drilling as a sequence of decisions, drawing on Bayesian optimization and receding-horizon control. It notes little prior work applying these to resource exploration. — [GMD 16, 289, 2023](https://gmd.copernicus.org/articles/16/289/2023/)
- **Further work** (reference lists only, not verified):
  - a *Natural Resources Research* paper that uses VOI for the sequence and placement of exploration boreholes as target volume and drilling cost change;
  - Bhattacharjya, Eidsvik & Mukerji (2010) on spatial decisions;
  - Caers et al. (2022) on the efficacy of information in mineral-exploration drilling;
  - Froyland et al. on the value of additional drilling for open-pit projects.
  — [University of Alberta ERA thesis](https://era.library.ualberta.ca/items/fa0321f4-a91b-4202-bf92-a58fdd53842a/download/7092dcdf-a8f7-49b0-b549-828c57984f8a); [GMD preprint discussion](https://gmd.copernicus.org/preprints/gmd-2022-166/gmd-2022-166.pdf)
- **Drilling and assay costs** (via earlier report). Assays cost about US$25–29 per sample. RC drilling costs $30–55/m and diamond $110–250/m base, about 2× all-in (snippet). These feed the "cost of information" side. See `reports/Gold and rare earth discovery data.md`.

### Inferences
**Formulas** (standard decision analysis, consistent with the cited Eidsvik definitions):
```
Prior value       PV   = max_a  E_x[ v(x, a) ]                       a ∈ {go(method k), stop}
Posterior value   PoV  = E_y[ max_a  E_{x|y}[ v(x, a) ] ]             y = simulated data from proposed sampling plan
VOI (EVSI)             = PoV − PV          ≥ 0
EVPI (perfect)         = E_x[ max_a v(x, a) ] − PV                    (upper bound; zero extra modelling)
Decision: sample if VOI − cost_of_sampling > 0 (and pick plan with max VOI − cost)
```
Here v(x, a) is the NPV for "true world" x under action a, and v(stop) = 0 (or minus the sunk costs already spent).

**Monte Carlo implementation** (preposterior; a small team can ship it in weeks):
1. Generate N "true worlds" xⁿ: geostatistical realizations or volumetric draws plus price/cost draws. For each, compute v(xⁿ, a) for every action.
2. EVPI = mean over n of max_a v(xⁿ, a), minus max_a of the mean over n of v(xⁿ, a). If EVPI is below the cheapest sampling plan, **stop sampling**. This screen comes almost free from the runs already computed.
3. For a candidate plan (for example 10 auger pits at locations L), simulate yⁿ = xⁿ(L) plus measurement error (assay or sampling variance).
4. Approximate E[v(x,a) | y] cheaply. Two options:
   - **Regression approximation (preferred for speed):** regress v(x,a) on summary statistics of y (for example, the mean of the new samples) across the N runs, then PoV ≈ mean over n of max_a of the fitted value. This is the standard regression-based EVSI method from health economics (Strong et al.); unverified this session.
   - **Nested simulation:** re-condition the simulation on yⁿ. This is more accurate but N×M runs.
5. VOI = PoV − PV, compared with the plan cost (pits × (labour + assay)).

**"Where to sample next" heuristic** (my proposal, inspired by the cited adaptive-sampling work):
- Score each candidate cell by: score(c) = σ_c (local grade/thickness spread, from realizations or kriging variance) × |∂NPV/∂value_c| (from a tornado/regression on cell-block values) × P(decision flips | c).
- A simpler proxy is **misclassification risk**: P(block above cut-off) × (1 − P(block above cut-off)) × block tonnage × margin. It peaks where a block is close to 50/50 ore/waste and large.
- Pick the top k cells with spacing constraints (no two within one variogram range). Run full VOI on that plan versus a regular-grid plan, and show both.
- Re-run after each batch. This is the receding-horizon idea from the GMD 2023 paper.

**Practical defaults.** Use 1,000–4,000 outer runs (matching the current 4,000 default) and a regression on 1–3 summary statistics. Seed everything so the VOI table is reproducible.

### Gaps
- No full text of Eidsvik & Ellefmo (2013) or the textbook was read, so I cannot quote their worked mining numbers.
- No ready-made Python VOI package for mining was found. There are no verified GitHub VOI examples; general decision-analysis code would have to be adapted.
- I did not confirm the exact title or authors of the GMD 2023 paper from its page; it was matched only through the search result URL.

---

## 5. Rehabilitation and closure cost estimation

### Takeaway
Estimate closure **bottom-up by disturbance category**: hectares by type × unit rate per hectare, plus post-closure monitoring years × annual cost, plus indirect costs. This follows the structure of Western Australia's Mining Rehabilitation Fund and Nevada's SRCE. Sample the unit rates as ranges and include the cost in the DCF (final years plus any trust-fund contributions). This session found no published tropical per-hectare benchmark or Malaysian rate table. Ship with editable unit rates and PMC/JMG-supplied values.

### Cited Findings
- **WA Mining Rehabilitation Fund.** The levy = rehabilitation liability estimate (RLE) × a 1% fund contribution rate, per tenement. The RLE comes from land-disturbance **categories × unit rates per hectare** in Schedule 1 of the MRF Regulations 2013. A $50,000 RLE threshold in regulation 3 triggers a different rule. Levies of **A$51.6 million** were assessed in 2024–25, up 8.17%. Potash and brine-salt categories were added from 1 July 2021. — [WA Government MRF page](https://www.wa.gov.au/organisation/department-of-mines-petroleum-and-exploration/about-the-mining-rehabilitation-fund); [MRF Regulations 2013](https://www.legislation.wa.gov.au/legislation/prod/filestore.nsf/FileURL/mrdoc_44078.htm/$FILE/Mining%20Rehabilitation%20Fund%20Regulations%202013%20-%20%5B00-f0-00%5D.html); [MRF Reporting Guidelines (Nov 2026)](https://www.wa.gov.au/system/files/2026-11/mrf_reporting_guidelines.pdf); [MRF yearly report 2024–25](https://www.wa.gov.au/system/files/2025-12/mrf-yearly_report2024-25.pdf)
- **The actual WA per-hectare unit-rate values were not visible** in search excerpts, and the PDFs could not be fetched. Figures such as "A$50,000/ha Category A" are **unconfirmed**. The only $50,000 confirmed is the RLE threshold.
- **Nevada SRCE** is a standardized tool for calculating bond amounts to reclaim exploration, mining and processing land. NDEP and BLM update its cost data file by 1 August each year. The 2024–25 comparison shows diesel down about 16.9%. It has been used internationally for financial assurance, life-of-mine closure provisions and internal estimates, with third-party, site, contractor or regulator rates. After Nevada's approach was adopted, many financial-assurance estimates rose sharply (2009 paper). — [NDEP SRCE page](https://ndep.nv.gov/land/mining/reclamation/reclamation-cost-estimator); [2024–25 SRCE cost comparison](https://www.ndep.nv.gov/uploads/land-mining-recl-rce-docs/20250813_2024-2025_SRCE_Annual_Cost_Comparison_Final.pdf); [Parshley, ACG Mine Closure paper](https://papers.acg.uwa.edu.au/d/908_13_Parshley/13_Parshley.pdf)
- **SRCE example for indirect-cost structure**: Copper Flat, New Mexico. — [NM EMNRD SRCE attachment](https://www.emnrd.nm.gov/mmd/wp-content/uploads/sites/5/AttA_Copper_Flat_FA_SRCE_191000_060_FNL_Rev01_20181211_ft.pdf); [Idaho/Alaska indirect costs](https://www.idl.idaho.gov/wp-content/uploads/sites/2/2024/06/Alaska_IndirectCosts-PTS.pdf)
- **World Bank, *Mine Closure: A Toolbox for Governments***, is the government-facing guide on closure planning and financial assurance. — [World Bank toolbox PDF](https://documents1.worldbank.org/curated/en/278831617774355047/pdf/Mine-Closure-A-Toolbox-for-Governments.pdf)
- **Malaysia (via earlier report).** Pahang uses a rehabilitation trust fund. — [Malay Mail 2020](https://www.malaymail.com/news/malaysia/2020/06/11/pahang-to-review-mining-activities-regulations-says-state-secretary/1874518)
- **Ionic clay ISL (via earlier report).** Ammonium keeps washing out after mining ends, so post-closure monitoring must continue. — [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S0892687525004066)

### Inferences
**Closure cost model** (structure from WA MRF and SRCE; numbers to be set by PMC):
```
Direct    = Σ_k  area_k[ha] × unit_rate_k[RM/ha]          k ∈ {pit/void, waste dump, heap-leach pad, ISL hillside,
                                                           tailings/residue store, process plant, roads/tracks, camp, cleared-only}
          + earthworks volume × RM/m³ (backfill / re-profiling, if not in unit rates)
          + revegetation & erosion control (tropical: fast regrowth but high rainfall erosion)
Monitor   = years_post_closure × annual_monitoring_cost    (ISL: groundwater NH4+/NO3−, slope piezometers; gold: cyanide/ARD)
Indirect  = Direct × (engineering + contractor overhead + contingency + agency admin)   # SRCE-style percentages, placeholder 25–40% total (unverified)
Closure   = Direct + Monitor + Indirect ;   sample unit rates as triangular(low, mode, high)
```
- In the DCF, put progressive rehabilitation into opex during operations and the remainder in the final 1–3 years. Run monitoring for 5–30 years after closure. ISL deserves the long end because of ammonium tailing (via earlier report). Include trust-fund contributions or bond cost (for example 1–2% per year of the bond for a bank guarantee; unverified) as an annual cash cost.
- Show closure liability per hectare, and closure as a share of NPV, beside profit. This meets the user's stated need to "price rehab into NPV" (from user memory notes).
- Because there is no Malaysian table, offer **three presets**: "WA-style categories", "SRCE-style line items" and "PMC custom". Do not hard-code foreign rates as Malaysian truth.

### Gaps
- No Malaysian or other tropical per-hectare rehabilitation rates were found: not for Pahang, JMG, Indonesia's reclamation guarantee, or Brazil. Those are the next searches.
- WA Schedule 1 unit-rate values were not retrieved, and the PDFs were blocked.
- Pahang trust-fund contribution rules (amount per hectare or per tonne) are unknown.

---

## 6. Footprint and environmental metrics in the decision

### Takeaway
Treat environment in three ways:
1. **Hard no-go masks** that remove land before any valuation (protected forest, water catchments, steep or unstable slopes for ISL).
2. **Costs in the NPV**: closure, monitoring, and optionally shadow prices for carbon or water.
3. **Footprint ratios reported beside profit**: hectares disturbed per unit of metal, reagent and water use, waste tonnes, and a residual-risk flag.

MCDA (section 2) can also carry environmental criteria with PMC-set weights. Keep them visible rather than folding them into one score.

### Cited Findings
- **Reagent intensity for ionic clay** (via earlier report): about **6 kg ammonium sulfate per kg mixed REO** (Chinese life-cycle inventory), versus **7–12 t per t REO** in a tailings study. A garbled snippet says 26 kg/kg (unverified). Typical leach is 0.2–0.5 M ammonium sulfate at about 2 L/kg clay. — [Processes LCI](https://doi.org/10.3390/pr10071354); [ScienceDirect tailings study](https://www.sciencedirect.com/science/article/abs/pii/S0957582025009474); [Moldoveanu & Papangelakis](https://www.researchgate.net/publication/257130933_Recovery_of_rare_earth_elements_adsorbed_on_clay_minerals_II_Leaching_with_ammonium_sulfate)
- **ISL harms** (via earlier report): ammonium becomes nitrate in groundwater, rain keeps washing it out, and slopes are weakened. Kachin landslides killed at least 5 with 20 missing in June 2024. — [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S0892687525004066); [Global Witness](https://globalwitness.org/en/press-releases/deadly-landslide-at-rare-earth-mine-in-myanmar-global-witness-reaction/)
- **What auditors check** for ISL (via earlier report): the EIA groundwater model for named wells, leachate chemistry (NH₄⁺, SO₄²⁻, Ca, Mg) and Th/U. — [FoE Malaysia Kenering briefing](https://foe-malaysia.org/wp-content/uploads/2022/09/220904-Kenering-Briefing-Booklet.pdf); [ISIS Malaysia](https://www.isis.org.my/wp-content/uploads/2025/11/From_Mine_to_Magnet_web.pdf)
- **Gold waste intensity in Malaysia** (via earlier report): Selinsing's FY2026 strip ratio was **9.03** (868,712 t ore, 7.84 Mt waste). — [Monument FY2026](https://www.manilatimes.net/2026/09/30/tmt-newswire/globenewswire/monument-reports-fourth-quarter-and-fiscal-2026-results/2435706)
- **Clay swelling and slope instability** are the main ISL bottlenecks (section 2 sources). — [RGN 2024 via DOAJ](https://doaj.org/article/8631a58333a2403eabb52bde66b7aa45)

### Inferences
**Per-run footprint metrics** (my proposal; computed from the same simulation so they get P10/P50/P90 bands):

| Metric | Formula | Notes |
|---|---|---|
| Disturbed area | Σ area by category (ha) | Same categories as closure (section 5) |
| Land intensity | ha disturbed / (koz Au or t REO) | Compares methods: ISL vs heap vs tank; open pit vs underground |
| Waste intensity | (waste t + residue t) / unit metal | Strip ratio × ore t for gold; leached-clay residue for heap/tank |
| Reagent intensity | (NH₄)₂SO₄ or MgSO₄ t / t REO; NaCN kg / oz | Ranges from the cited LCI (6 kg/kg to 7–12 t/t) |
| Water | m³ / unit metal; injected vs recovered solution balance for ISL | ISL loss ratio is a key risk variable |
| Carbon | diesel L × emission factor + reagent embodied CO₂ | Optional carbon price as a cash cost |
| Residual risk flags | ISL without confirmed false floor; slope > limit; wells/streams within X m; cyanide near settlements; Th/U above threshold | Shown as red flags, not monetised |
| Closure share | Closure PV / gross NPV | Warns when closure eats the margin |

- **Ordering in the engine:**
  1. Apply no-go masks first.
  2. Value only the remaining polygons.
  3. Show "profit vs footprint" as a 2-D scatter of P50 NPV vs disturbed ha (or reagent t) per method option.
  4. Mark the Pareto-efficient options.
  This avoids a hidden trade-off weight and suits a government user.
- **Optional monetisation.** Use a shadow-price table (RM per t CO₂, per m³ water, per ha of forest-loss offset) that PMC can switch on. Default it off and display it separately, so headline NPV stays comparable with industry studies.

### Gaps
- No Malaysian standard for converting forest loss or biodiversity offsets to money was found; this was not searched in depth.
- No published per-oz or per-t-REO land-intensity benchmarks were gathered this session.
- Malaysian carbon-price guidance was not searched.

---

## 7. Open-source libraries and how to fit them to the existing sampler

### Takeaway
Keep the browser engine in TypeScript and extend `volumetrics-model.ts` patterns: seeded RNG, inverse-CDF samplers, exceedance percentiles, tornado. Add lognormal/PERT samplers, a copula, a DCF/IRR function and preposterior VOI. Do heavy geostatistics (variograms, kriging, conditional simulation) in a Python service, using GSTools (best fit), PyKrige or GeostatsPy. Return realizations as gridded arrays that the TS engine treats as one more input.

### Cited Findings
- **GSTools**: kriging (Simple, Ordinary, Universal, External Drift, Detrended), conditioned random fields (`CondSRF`), ensembles of conditioned fields, collocated cokriging and plurigaussian simulation in recent versions. Docs are hosted on Read the Docs. — [GSTools GitHub](https://github.com/Geostat-Framework/GSTools); [docs](https://geostat-framework.readthedocs.io/projects/gstools/en/latest/search.html)
- No search result this session confirmed a dedicated SGS function in GSTools. Its conditioned-field method is a different algorithm. — [GSTools docs index](https://gstools.readthedocs.io/en/v1.3.5/genindex.html)
- **TOPSIS plus modified UBC has been implemented in Excel**, which shows the method-selection layer is light. — [BazTech paper](https://yadda.icm.edu.pl/baztech/element/bwmeta1.element.baztech-9ae96e1c-9d95-4e17-8474-891b31bf9388/c/Selection_mining_methods_via_multiple_criteria_decision_analysis_using_TOPSIS_and_modification_of_the_UBC_method.pdf)

### Inferences
Libraries I know of but **did not verify this session** (check licences before use):
- **PyKrige**: ordinary/universal kriging with variance; BSD-3 licence.
- **GeostatsPy** (Michael Pyrcz): GSLIB ports including `sgsim`, `kb2d` and declustering; good teaching notebooks.
- **pygslib**: GSLIB wrappers for resource modelling; maintenance status uncertain.
- **OMF** (Open Mining Format, Global Mining Guidelines Group): a file format for exchanging drillholes, surfaces and block models with commercial software such as Leapfrog or Micromine.
- **numpy-financial**: `npv` and `irr`.
- **SALib**: global sensitivity analysis, such as Sobol indices, to replace the one-at-a-time tornado later.

**Concrete extensions to `volumetrics-model.ts`** (design proposal; do not edit that file for O&G, but copy the pattern into a `mineral-valuation-model.ts`):
1. Generalise `Range` to a distribution union: `{kind:"tri"|"pert"|"lognormal"|"discrete", ...}`. Each maps one uniform u to a value, which keeps the seeded, reproducible design.
2. Add `inPlaceMetal(area, thickness, density, grade, fIonic)` beside `inPlace()`.
3. Add `dcf(runInputs) → {npv, irr, payback, cashflows}` and `monteCarloNpv()`. Return the same `{runs, p90, p50, p10, mean, mostLikely}` shape plus `pPositive`.
4. Reuse `tornado()` for NPV drivers. Its ranking also guides the VOI "what to measure" step: the input with the widest swing and the most reducible uncertainty is the first to sample.
5. Add `evpi(runs)` and `evsiRegression(runs, planSimulator)` (section 4).
6. Keep `seed` in all outputs, so every go/stop/sample-more verdict can be reproduced in an audit. This matters for a government client checking partners' claims.

### Gaps
- No verified open-source Python examples were found for DCF Monte Carlo or VOI in mining. Pages from GitHub and package indexes beyond GSTools were not retrieved this session.
- The maintenance status and licences of pygslib, GeostatsPy and OMF were not checked.
