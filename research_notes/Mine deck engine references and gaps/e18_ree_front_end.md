# E18 REE front end (leach, purification, MREC): source papers and element split fractions

Research date: 2026-12-06. Rule followed: values come only from pages opened in this session. Anything not opened is marked UNVERIFIED. Tool limits: nature.com table pages are robots-blocked, and direct curl to nature.com and ebi.ac.uk was refused by the egress proxy. Only the article body text of the Sci. Rep. paper could be read; Tables 2-6 themselves could not.

## Q1. Minerals 2022, 12(5), 554: which paper it is, and the "pH 5.4 removed 91.03% Al and 92.53% Fe" claim

### Takeaway
Minerals 12(5) 554 is a **review**: "Review on the Development and Utilization of Ionic Rare Earth Ore" by Luo et al. It is not a primary experimental paper. The figures 91.03 ± 0.1% Al and 92.53 ± 0.2% Fe are in it. They are for **ammonium bicarbonate** neutralisation to pH 5.4, and in the same sentence the review gives a **REE loss of 23.27 ± 1.3%**. The plan leaves that loss out, and it matters a great deal for the engine. The review has no per-pH table of Th, U or per-REE removal.

### Cited findings
- Bibliography: Xianping Luo, Yongbing Zhang, Hepeng Zhou, Kunzhong He, Caigui Luo, Zishuai Liu, Xuekun Tang, "Review on the Development and Utilization of Ionic Rare Earth Ore", *Minerals* 2022, 12(5), 554, DOI 10.3390/min12050554. — [MDPI full text](https://www.mdpi.com/2075-163X/12/5/554)
- Section 4.1 (impurity removal), pH 5.4, ammonium bicarbonate: "the removal rate of aluminum ion can reach 91.03 ± 0.1% and the removal rate of iron ion can reach 92.53 ± 0.2%", with rare earth loss of 23.27 ± 1.3%. — [MDPI full text, Sec. 4.1](https://www.mdpi.com/2075-163X/12/5/554)
- Same passage, lauryl (lauroyl) glucoside (LG) complexing additive at pH 5.4: Al removal 99.09%, and Fe given as "93.13" (no % sign in the source). The REE loss with LG was not in the text I extracted. — [MDPI full text, Sec. 4.1](https://www.mdpi.com/2075-163X/12/5/554)
- Test leachate (southern Jiangxi, low-concentration leachate used in the LG work): REE 777 mg/L, Al 184 mg/L, Fe 5 mg/L. — [MDPI full text](https://www.mdpi.com/2075-163X/12/5/554)
- In general, Al3+ in ionic-clay leachate "can be as high as 1000~3000 mg/L". The main impurities are Al3+, Fe3+ and Ca2+. — [MDPI full text](https://www.mdpi.com/2075-163X/12/5/554)
- Usual industrial practice is ammonium bicarbonate or ammonia to bring the pH to about 5.0. The review also lists a comparison by Luo et al. [ref 64] of ammonia, ammonium bicarbonate, hexamethylenetetramine, sodium acetate and sodium sulfide, plus complexing agents: 8-hydroxyquinoline [66], TA [69], benzoate/naphthenate [70,71] and LG [72]. — [MDPI full text](https://www.mdpi.com/2075-163X/12/5/554)
- DFT adsorption energies (Table 4 of the review): LG with Al(OH)3 −114.82 kJ/mol; LG with RE3+ −45.94 kJ/mol; LG with RE hydroxide −70.58 kJ/mol. — [MDPI full text, Table 4](https://www.mdpi.com/2075-163X/12/5/554)
- The likely primary source for the LG and pH 5.4 numbers is "Enhanced impurity removal of ionic rare earth leaching solution through the use of lauryl glucoside" (15 May 2022). — [British Library catalogue record](https://eld.bl.uk/catalog/100156052061_0x000001); [napstic record](https://search.napstic.cn/literature/periodical/38eaa04fff35d40ed9d5b7bc6acb0614)

### Inferences
- For the engine, a pH 5.4 NH4HCO3 purification step from this source would split as: Al 0.9103 to residue, Fe 0.9253 to residue, REE **0.2327 to residue (lost)**. A 23% REE loss is far above the plan's assumption. In practice the impurity cake is usually re-leached or recycled. The model should either carry that loss or add a recycle stream.
- No Th or U split for ionic-clay purification is available from this source. Th and U values have to come from elsewhere (see Q2, but that feed is a different one).

### Gaps
- Temperature, time, NH4HCO3 dosage and the full pH series behind these numbers: not in the review text. They would be in the primary LG paper, whose journal, authors and DOI I could not confirm. The catalogue record did not give them; it is probably in Separation and Purification Technology or Hydrometallurgy. **UNVERIFIED.**
- The citations for the review's refs [64] and [72] were not in the part of the page I could read. **UNVERIFIED.**
- Th, U and per-REE removal at each pH: **not reported in this review.**

## Q2. Sci. Rep. 2025, MgCO3 impurity removal

### Takeaway
The paper is Li, Sauber, Sun and Azimi (2025), "Iron, aluminum, and thorium impurity removal from a rare earth element pregnant leach solution using magnesium carbonate", *Scientific Reports*, DOI 10.1038/s41598-025-00847-0. The plan's figures are confirmed: complete Fe removal, about 95% Th, about 65% Al, TREE loss under 3%, at 81 °C, pH 3.6 and 0.52 mL H2O2. **Important caveat:** the feed is a sulphuric-acid-baked, water-leached PLS from a Canadian peralkaline volcanic deposit, with Fe 1624 mg/L. It is **not an ionic-clay desorption liquor.**

### Cited findings
- Bibliography: Sicheng Li, Maziar E. Sauber, Tong Sun, Gisele Azimi, *Scientific Reports* (2025), published 2025-05-01, DOI 10.1038/s41598-025-00847-0. — [Nature](https://www.nature.com/articles/s41598-025-00847-0); [catalogue record](https://library.kab.ac.ug/Record/doaj-art-15bc0dca0b134be699cfda44cc2a0230/Description)
- Abstract: "Optimal conditions, 81 °C, pH 3.6, and 0.52 mL H2O2, enabled complete removal of iron, ~ 95% removal of thorium, and ~ 65% of aluminum, with TREE losses under 3%." The conclusion repeats this. — [Nature](https://www.nature.com/articles/s41598-025-00847-0)
- Feed PLS (Table 2, mean of 3 measurements, mg/L): TREE 750.55; Ce 290.25 (the largest REE, followed by La and Nd); Fe 1624.00; Al 358.40; Th 12.51; pH 1.6–1.7; density 1.013 g/mL. The PLS came from sulphuric acid baking at 250 °C and water leaching at 80 °C of an ore with about 1.25% TREO+Y2O3. — [Nature, Table 2 and Methods](https://www.nature.com/articles/s41598-025-00847-0)
- Reagents and conditions: MgCO3 dosed as a 20 wt% slurry for pH control; H2O2 30 wt% (0.52 mL at the optimum) to oxidise Fe2+ to Fe3+; 30 min, since kinetics reached equilibrium within 30 min; DOE runs on 800 mL of PLS. — [Nature](https://www.nature.com/articles/s41598-025-00847-0)
- Stepwise pH test (Figure 5, separate from the optimum): Fe 100% precipitated by pH 3.5; Th 100% by pH 4.5; Al 100% by pH 5.5, where TREE loss reaches 34%. — [Nature, Fig. 5](https://www.nature.com/articles/s41598-025-00847-0)

### Inferences
- Engine split for "MgCO3 purification at pH 3.6, 81 °C" to residue: Fe 1.00, Th 0.95, Al 0.65, TREE about 0.03 or less. These numbers belong to a high-Fe, sulphate PLS. An ionic-clay liquor has little Fe and is mostly Al. Applying them to the Pahang case is an extrapolation and should be flagged in the UI.
- Mg2+ added this way goes into the liquor, and with oxalic precipitation it mostly stays in solution. Model it as a dissolved-solids load on the barren liquor.

### Gaps
- Per-REE losses (Nd, Ce and others), U behaviour, and the run-by-run Al/Fe/Th/TREE % values are in Tables 3, 4 and 6 and Figure 5. These table pages are robots-blocked to my fetch tool. **UNVERIFIED** (not copied). The full Table 2 element list (Ca, Mg, Mn, U and so on) was not readable either.
- MgCO3 mass per litre at the optimum: not given in the text I read.

## Q3. Desorption leach: leachable fraction of ionic clay with (NH4)2SO4

### Takeaway
I found no Malaysian primary study (Kelantan, Perak or Pahang) that I could open and that gives numeric (NH4)2SO4 leach efficiencies. Malaysian sources available here are a thermodynamic study, a modelling study, a USM student report and a UiTM MSc thesis. None gives a clean, citable "x% of REE leached at 0.5 M (NH4)2SO4, pH 4–5". The only numbers are second-hand, mostly Chinese ores: 93.87% with 0.23 M (NH4)2SO4 (Chen et al.), and "over 80%" in general.

### Cited findings
- Malaysian review/thermodynamic paper: Sobri, Harun, Yunus, "Enhancing Rare Earth Elements Stability in Ion Adsorption Clays during Ion-Exchange Leaching with Salt Solutions: A Thermodynamic Approach through Pourbaix Diagrams", *Jurnal Teknologi* 88:1 (2026) 41–51, DOI 10.11113/jurnalteknologi.v88.23169. It says La, Nd and Y are the most abundant REEs in Malaysian IAC and models 0.05–0.6 M (NH4)2SO4, MgSO4 and Al2(SO4)3 at 25–80 °C (Table 1), with 25 °C optimal. Pourbaix stability ranges for the RE3+ ion: La pH 0–5.8, Nd pH 0–5, Y pH 0–4.2. It cites Chen et al. at 93.87% REE leaching with 0.23 M (NH4)2SO4 vs 96.19% with 0.23 M MgSO4 (two-stage), and cites Moldoveanu & Papangelakis, Burcher-Jones et al. and Xu et al. for ammonium sulphate efficiencies "over 80%". No experiments of its own. — [Jurnal Teknologi PDF](https://journals.utm.my/jurnalteknologi/article/download/23169/8967/104385)
- Sobri & Harun (2025), "Mathematical Modelling of Rare Earth Elements Recovery by Ion Exchange Leaching from Ion Adsorption Clays", *J. Chem. Eng. Ind. Biotechnol.* 11(1) 41–58, DOI 10.15282/jceib.v11i1.12401. Column-leach model using literature data (MgSO4 0.2 M, pH 5.6–5.7, L/S 1.2:1, room temperature). It repeats the Chen et al. 93.87% / 96.19% figures. No Malaysian sample. — [JCEIB PDF](https://journal.ump.edu.my/index.php/jceib/article/download/12401/3657/50940)
- N. Haris (USM, 2022), "Sequential leaching of Malaysian's ion adsorption clay rare earth element": qualitative only, "ammonium sulfate leaching can leach almost all the REE compared to sodium acetate used in 5S". No numbers and no location. — [USM eRepository](https://erepo.usm.my/entities/publication/7729f856-c7b1-4316-b98d-9bd6091ee487/full)
- UiTM MSc thesis (N. A. Muna, 2026) on IAC sampled with help from UMPSA (Pahang): it reports 0.3% (NH4)2SO4 at pH 2 and pH 6 in batch and column. The extracted efficiencies include internally inconsistent values (La 354%, Th 454%), so I am not using them. — [UiTM IR PDF](https://ir.uitm.edu.my/145889/1/145889.pdf)

### Inferences
- A defensible default for the engine: ionic-phase REE desorption of about 85–95% of the *ion-exchangeable* fraction, with (NH4)2SO4 at roughly 0.2–0.5 M, pH 4–5.5 and ambient temperature. The 93.87% (0.23 M) figure is the closest citable number, but it is second-hand from Chen et al. Total-REE recovery depends on the ion-exchangeable fraction of the clay, which has to be measured per deposit.
- Keep leach pH below about 5 so that Nd and Y stay as RE3+, following the Pourbaix limits above.

### Gaps
- No opened Malaysian (Kelantan, Perak or Pahang) paper with a numeric (NH4)2SO4 leach efficiency. **UNVERIFIED.**
- The "0.5 M (NH4)2SO4" figure in the plan: no opened source states it. **UNVERIFIED.**
- The primary Chen et al. paper (0.23 M, 93.87%) was not opened. **UNVERIFIED at primary level.**

## Q4. Oxalic acid precipitation, bicarbonate precipitation, calcination

### Takeaway
I opened no source in this session for oxalate excess, bicarbonate precipitation yields or calcination temperature. The 1.5 mol oxalate per mol REE figure follows directly from the formula RE2(C2O4)3. That is stoichiometry, not a sourced number. Industrial excess is **UNVERIFIED**.

### Cited findings
- The Minerals 2022 review (Luo et al.) discusses oxalic acid precipitation, but the excerpt I could read gave no stoichiometric excess or yield. — [MDPI full text](https://www.mdpi.com/2075-163X/12/5/554)

### Inferences
- Stoichiometry: 2 RE3+ + 3 H2C2O4 → RE2(C2O4)3↓ + 6 H+, so 1.5 mol H2C2O4 per mol RE. This is chemistry, not a sourced figure. Calcination: RE2(C2O4)3 → RE2O3 (CeO2 for Ce, Pr6O11 for Pr, Tb4O7 for Tb).

### Gaps
- Typical oxalic acid excess (often quoted as 1.5–2.5× stoichiometric), NH4HCO3 precipitation stoichiometry and yield, and calcination temperature (often 800–900 °C): all **UNVERIFIED**. No opened source.

## Q5. Reagent consumption: "0.7–0.8 t NH3 per t REO" and "about 6 kg (NH4)2SO4 per kg REO"

### Takeaway
Neither figure could be confirmed from an opened source. Both are **UNVERIFIED**.

### Cited findings
- None. A search for ionic-clay reagent consumption per tonne REO found no openable primary source in this session.

### Inferences
- Plausibility check only (not a source): at 1.5 mol oxalate per mol RE and about 2 mol NH3 per mol RE needed to neutralise H+ during purification and precipitation, NH3 per tonne REO is roughly 0.2–0.4 t before losses. 0.7–0.8 t NH3 would therefore imply significant losses or pH-adjustment use. Treat it as a tunable parameter.

### Gaps
- Both consumption figures: **UNVERIFIED.** Candidate sources not yet opened: Chinese ionic-REE process reviews in *J. Rare Earths* and *Hydrometallurgy*, and life-cycle assessments of ionic-clay REE production (Vahidi/Zhao-type LCA studies).

## Q6. Th and U specific activity, and the Malaysian AELB 1 Bq/g rule

### Takeaway
Primary regulatory data, 49 CFR 173.434: **natural thorium = 8.1×10⁻⁹ TBq/g (8.1 kBq/g), including Th-228 in equilibrium.** So Th-232 alone is about 4.05 kBq/g. Malaysia's AELB criteria that I could open treat U-238 and Th-232 as separate nuclides with their own limits. Th-232 is at **1 Bq/g** (Ceramic Factory Order 1998 exemption; soil clean-up). The soil rule uses a **sum-of-fractions**: (U-238/0.33) + (Th-232/1.00) < 1. I could not open the specific guideline numbers for REE-plant residues (LEM/TEK/…).

### Cited findings
- 49 CFR §173.434 table: "Natural thorium" 8.1×10⁻⁹ TBq/g, 2.2×10⁻⁷ Ci/g. The note says the thorium value "includes the equilibrium concentration of thorium-228". Natural uranium (0.72 wt% U-235): 2.6×10⁻⁸ TBq/g (7.1×10⁻⁷ Ci/g), which includes U-234 and U-235. Depleted uranium (0.45%): 1.9×10⁻⁸ TBq/g. — [49 CFR 173.434 (Cornell LII)](https://www.law.cornell.edu/cfr/text/49/173.434)
- Malaysia FNCA country report on TENORM (AELB):
  - Soil clean-up criteria: U-238 0.33 Bq/g and Th-232 1.00 Bq/g from the surface to 1 m depth; U-238 0.9 Bq/g and Th-232 1.00 Bq/g from 1 m to bedrock; both excluding background; combined test "(238U/0.33) + (232Th/1.00) < 1.00" (p. 42).
  - Exclusion of materials not exceeding 0.05 weight% U or Th, based on IAEA Safety Series No. 26 (p. 41).
  - Atomic Energy Licensing (Ceramic Factory) Order 1998 exemption limits, Table 2 (p. 42): Th-232 1 Bq/g, Th-228 1 Bq/g, Ra-226 10, Ra-228 10, Bi-214 10, U-238 10 Bq/g.
  - Liquid effluent limit: Ra-226 1 Bq/L, or 0.33 Bq/L for clustered facilities (p. 43).
  - Public dose limit for disposal sites: 1 mSv/y (p. 40).
  - Guideline references: LEM/TEK/30 SEM 2 (Sept 1996), which covers **oil and gas** TENORM, not REE; KOD/EMT/37 Corrigendum 1, on methods of calculating U and Th in mineral samples (p. 41).
  — [FNCA TENORM Malaysia report PDF](https://www.fnca.mext.go.jp/english/rwm/task_img/TENORM_06_mal.pdf)

### Inferences
- Th-232 specific activity ≈ 8.1/2 ≈ **4.05 kBq/g** (Th-232 plus Th-228 at equal activity in secular equilibrium). This agrees with the plan's 4.06 kBq/g to within rounding. U-238 alone in natural U is about 12.4 kBq/g, roughly 48–49% of the 25.4–26 kBq/g total for natural U. That last figure is derived, not read directly; verify against NNDC half-lives (T½ Th-232 = 1.40×10¹⁰ y, U-238 = 4.468×10⁹ y, both UNVERIFIED in this session).
- Engine rule: activity_Th232 (Bq/g) = ppm_Th × 4.06e-3, and activity_U238 (Bq/g) = ppm_U × 12.4e-3. Test each **parent** nuclide against 1 Bq/g separately, or apply the sum-of-fractions where a combined criterion applies. Do not multiply by the number of chain members. The AELB 1 Bq/g figures are per parent nuclide (Th-232 and U-238 listed individually), which implies secular equilibrium in the chain.
- 1 Bq/g Th-232 corresponds to about 246 ppm Th, and 1 Bq/g U-238 to about 81 ppm U.

### Gaps
- The AELB guideline that defines "radioactive material" above 1 Bq/g for REE processing residues (e.g., LEM/TEK/34 or the Lynas WLP licence conditions): not opened. The FNCA report does not mention LEM/TEK/34 or Lynas. **UNVERIFIED.**
- NNDC/IAEA primary half-life values: not opened in this session. **UNVERIFIED** (the derivation above relies on 49 CFR).
- Whether the regulator is now named LPTA / Lembaga Perlesenan Tenaga Atom (AELB is its English name under Act 304, the Atomic Energy Licensing Act 1984), and any newer (post-2020) NORM regulations: not checked.
