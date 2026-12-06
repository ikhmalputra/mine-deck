# Field / in-situ sensing for REE (incl. ionic-adsorption clay) and gold vs. what needs a lab

Research date: 2026-12-06. Method note: web search only. Direct page fetches failed because these hosts are outside the session's allowed network domains: mdpi.com, sciaps.com, ims.evidentscientific.com and intertek.com. Figures below therefore come from search-result snippets of the cited pages and were not read in full. Vendor figures are marked as vendor claims. Anything from background knowledge that I could not source is in the "Gaps" sections and labelled unverified.

## 1. Portable XRF (pXRF) for REE: which elements, detection limits, moisture, matrix, validation

### Takeaway
pXRF reliably sees Y and, at elevated grades, the light REE (La, Ce, Pr, Nd). Detection limits are tens to hundreds of ppm, and factory calibrations are biased. Heavy REE such as Dy and Tb sit at or below the detection limit (~40–80 ppm) at typical ionic-clay grades. pXRF is therefore a screening and anomaly-mapping sensor, not an assay. Samples must be dry (below ~20% moisture), and results need a site-specific calibration against fusion ICP-MS.

### Cited Findings
- The best pXRF instruments reach an LOD of about 5–100 mg/kg for elements from K (Z=19) to Pb, and pXRF is "not suitable for analysing very low concentrations". Below the method detection limit, site-specific recoveries rose non-linearly to almost 500% at very low concentrations, so near-LOD readings are overstated. — [Applied Sciences 2022, pXRF for mining wastes](https://www.mdpi.com/2076-3417/12/23/12189)
- A Thermo Fisher (Niton) application note lists handheld LODs of **Tb 40 ppm and Dy 80 ppm** on one model ("NA" on the other models). It gives typical crustal levels of about 1 ppm Tb and 5 ppm Dy, so heavy REE are well below handheld LODs at background levels. The note recommends matrix-matched adjustments checked against lab ICP-MS. — [Thermo Fisher REE application note](https://documents.thermofisher.com/TFS-Assets/CAD/Application-Notes/RareEarthREE.pdf)
- Evident (Olympus) marketing claims Vanta detects REE "down to double-digit ppm" (vendor claim, not independent). — [Evident Vanta REE application page](https://ims.evidentscientific.com/en/applications/portable-xrf-for-rare-earth-element-identification-and-exploration)
- SciAps states that the 55 kV tube on its X-555 XRF fully excites La, Ce, Pr, Nd, Sm, plus Eu, Gd and Y (vendor claim). — [SciAps X-555 GeoChem](https://sciaps.com/products/x-555/geochem)
- In dredged sediments, pXRF quantified Y at environmental levels without interference, but **Nd detection limits were about 250–500 mg/kg**. ICP-MS was needed to quantify all REE reliably. — [Trommetter et al., ICP-MS vs pXRF in dredged sediments (SedNet poster)](https://sednet.org/wp-content/uploads/2021/08/ConPol-3.24-G.-Billon-Poster-Trommetter-et-al-2.pdf); [same study, Keep.eu](https://keep.eu/api/project-attachment/44571/get_file/)
- In REE-enriched sedimentary phosphates, factory-calibrated pXRF read the light REE (incl. Nd) high relative to the lab and Y low. Ce and Nd showed only weak linear correlation with lithium-metaborate ICP-MS, while Y agreed well. The search snippet was partly garbled, so check the original. — [pXRF in REE phosphate deposits (ResearchGate)](https://www.researchgate.net/publication/275433496_Portable_X-ray_fluorescence_in_the_assessment_of_rare_earth_element-enriched_sedimentary_phosphate_deposits)
- The CSIRO/AMIRA-style Phase 1 evaluation of pXRF on reference materials (Lyell Collection, GEEA) covered Ce, La, Nd and Sm in soil mode. It notes that manufacturer-stated "optimum" LODs for several elements are too high for most geological materials. — [Evaluation of pXRF in exploration and mining: Phase 1, GEEA](https://www.lyellcollection.org/doi/full/10.1144/geochem2013-241)
- **Moisture:** US EPA SW-846 Method 6200 says soil moisture must not exceed 20% for in-situ pXRF analysis. Kalnicky & Singhvi (2001) recommend drying samples above 0.20 g/g water. — [Springer, J Soils Sediments 2015, FPXRF vs aqua regia and moisture](https://link.springer.com/article/10.1007/s11368-015-1252-x); [Sci Rep 2026, pXRF accuracy and moisture](https://www.nature.com/articles/s41598-026-58282-8)
- Signal loss with moisture follows a Lambert-Beer law, and fitted attenuation coefficients predicted pXRF concentrations at water contents up to 136.8%. Other work finds the response inconsistent across soil types, so no universal correction factor exists. A 2026 study found accuracy degraded especially above ~40% water, and simple gravimetric correction did not help. — [Springer 2015](https://link.springer.com/article/10.1007/s11368-015-1252-x); [Sci Rep 2026 / PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC13518830/); [PMC framework paper on moisture and organic matter correction](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC7955097/)
- A Malaysian study on weathered granite profiles found Y, La, Ce and Nd to be the dominant REE (measured by ICP-MS, not pXRF). — [REE in two weathered granitic profiles, Western Peninsular Malaysia](https://www.researchgate.net/publication/341733379_Comparison_of_characteristics_and_geochemical_behaviors_of_REEs_in_two_weathered_granitic_profiles_generated_from_metamictized_bedrocks_in_Western_Peninsular_Malaysia)
- An ICP-MS study of Malaysian ion-adsorption clay found 62.21% light REE and 37.79% heavy REE (XRF/XRD were used only for characterisation). — [Characterisation of REE from Malaysian ion-adsorption clay, Materials Today: Proceedings](https://www.sciencedirect.com/science/article/abs/pii/S2214785322049653)

### Inferences
- Ionic-clay grades are commonly hundreds to low thousands of ppm TREO, and individual heavy REE are a few to tens of ppm (unverified typical range). On that basis, a rover pXRF should map Y + Ce + La + Nd anomalies, and Y can serve as a heavy-REE proxy, because Y is the best-behaved REE on pXRF. Dy/Tb would only appear in high-grade zones.
- Wet tropical saprolite (often above 20–30% moisture) means in-situ readings on a probe face will be biased low and inconsistently. A rover needs a drying step (sample cup plus heater) or a per-site empirical moisture correction, plus a co-located moisture sensor.
- Because of the factory-calibration bias (LREE high, Y low), the app should store raw pXRF values and apply a site-specific regression built from paired ICP-MS samples.

### Gaps
- I found no peer-reviewed study validating pXRF specifically on ion-adsorption clay against ICP-MS (correlation coefficients, bias), and no ASX announcements with pXRF-vs-lab HREE checks.
- Instrument prices were not sourced. Background knowledge, unverified: a mining-configured handheld XRF costs roughly US$25k–60k.
- I could not fetch Evident or SciAps pages for element-by-element LOD tables (host blocked).

## 2. pXRF for gold and pathfinders

### Takeaway
Native handheld XRF gold LOD is about 1–5 ppm. Soil gold anomalies are typically ppb-level, so pXRF cannot see gold in soil. Pathfinders it handles well are As (~5–15 ppm), Sb (~20 ppm), Cu, Pb, Zn and Bi. The sub-20/40 ppb "pXRF gold" claims depend on a wet-chemical preconcentration step (Portable PPB "DetectORE"), not on the sensor alone.

### Cited Findings
- Evident: the "Au LOD is 1–3 ppm for our Vanta handheld XRF analyzers… usually too high to be effective on its own for gold exploration". The sub-20 ppb results come from Portable PPB's proprietary technique interpreting the pXRF signal. — [Evident: Can Vanta measure Au < 20 ppb?](https://ims.evidentscientific.com/en/insights/can-vanta-portable-xrf-measure-gold-au-to-less-than-20-parts-per-billion)
- Another source puts handheld XRF Au LOD at 2–5 ppm and notes that commercial gold cut-offs are 0.5–2.0 ppm. W, Zn and As interferences can cause false positives or mask Au. — [AZoMining, gold exploration with pXRF](https://www.azomining.com/Article.aspx?ArticleID=1333); [VRXRF guide](https://www.vrxrf.com/resource/guide/can-portable-xrf-be-used-in-mineral-exploration/)
- Portable PPB's DetectORE leaches Au from the sample and concentrates it on a collector, which is then read on a pXRF (e.g., Bruker S1 TITAN) or a countertop XRF. Its report notes 2 ppb in a lab standard is equivalent to 8 ppb in a 250 g sample (vendor claims). — [Portable PPB technology](https://portableppb.com/our-technology/); [Portable PPB / AMIRA-style Report 543, field XRF for prompt Au](https://portableppb.com/wp-content/uploads/2024/08/220708-M0543-FINAL-REPORT.pdf); [Finnish paper "20 ppb kultaa kannettavalla XRF-analysaattorilla"](https://www.researchgate.net/publication/385301375_20_ppb_kultaa_kannettavalla_XRF-analysaattorilla)
- SciAps claims about 40 ppb Au and 0.4 ppm Ag in the field for the X-555 with the detectORE app (vendor claim, again preconcentration-based). — [SciAps X-555 GeoChem](https://sciaps.com/products/x-555/geochem)
- Arsenic LOD on most handheld XRFs is 5–15 ppm, and it is affected by soil moisture and Pb (As Kα / Pb Lα overlap). Typical field-XRF Sb LOD is 20 mg/kg. — [AZoMining](https://www.azomining.com/Article.aspx?ArticleID=1333); [Waikato Regional Council TR 2016/22](https://www.waikatoregion.govt.nz/assets/WRC/WRC-2019/tr201622.pdf)
- Case example: Crossroads Gold (Steiglitz, Victoria) used pXRF on 113 soils to map a 900 m As–Sb corridor (up to 648 ppm As, 65 ppm Sb). Gold was measured separately by fire assay with ICP-OES finish (up to 4.5 g/t Au in soil). — [Crossroads Gold news release, OTC Markets](https://www.otcmarkets.com/stock/CRGCF/news/Crossroads-Gold-Identifies-Strong-Gold-Antimony-Soil-Anomalies-Including-Gold-In-Soil-Values-up-to-45-gt-Au-at-Steiglitz?id=521401)
- SciAps publishes a gold-pathfinder XRF guide. — [SciAps Gold Pathfinders PDF](https://cdn.prod.website-files.com/63c0247dbe3fbf0e517c48c2/63dc1bab1de85c37fb02db16_Gold-Pathfinders-with-SciAps-XRF_0520_RGB.pdf)

### Inferences
- A rover's pXRF should run a pathfinder suite (As, Sb, Cu, Pb, Zn, Bi, plus Fe/Mn for scavenging normalisation) for gold. Gold itself requires lab fire assay, BLEG or PhotonAssay, or a field preconcentration kit, which is not a passive sensor.

### Gaps
- I found no independent (non-vendor) validation of DetectORE accuracy in tropical lateritic soils.
- Bi pXRF LODs were not sourced.

## 3. Downhole/probe XRF (XRF-CPT), LIBS, and handheld spectral sensing of clays (SWIR/NIR/Raman)

### Takeaway
Probe-mounted XRF exists. The SCAPS XRF-CPT from the US DoD in the late 1990s and 2000s had LODs of about 100 ppm for heavy metals, and modern borehole XRF winch probes exist. All of them struggle with wet or rough contact surfaces, and none has published REE-at-ppm performance. Handheld LIBS is light-element-strong but weak for REE (older soil LODs ~0.1–0.3% for La/Ce). For gold, LIBS LODs range from about 0.75 µg/g to hundreds of ppm depending on the study. SWIR/NIR suits identifying the kaolinite/halloysite host mineralogy, but I found no study tying SWIR directly to ionic REE grade.

### Cited Findings
- **XRF-CPT (SCAPS):** designed to detect metals below 100 ppm "in all soil types regardless of moisture level". The typical Pb LOD is about 100 ppm, depth is limited by the push system (~100 ft / ~30 m), and Cr response is poor (field LODs 5–10× the lab). — [OSTI, Field demonstration of the SCAPS XRF metals sensor](https://www.osti.gov/biblio/613798); [ScienceDirect, cone penetrometer XRF tool (NIM A)](https://www.sciencedirect.com/science/article/abs/pii/S0168900298010018); [CPEO tech tree, XRF](https://cpeo.org/techtree/ttdescript/xrayfl.htm)
- Development of CPT-deployed XRF has been hindered by detector size, and XRF struggles when in contact with an aqueous medium. XRF integrates a larger sample volume than LIBS. — [ESTCP SCAPS LIBS report (clu-in)](https://clu-in.org/characterization/technologies/pdf/estcp%20LIBS%20200304.pdf); [DOE fiber-optic CPT heavy metals report](https://frtr.gov/costperformance/pdf/itsr319.pdf)
- **Downhole XRF (2026 review):** accuracy depends heavily on wall contact and a clean surface. XRF is better in dry holes, and fluid-filled or rough holes degrade the data. Tool design and correction methods still need advances. — [Emerging downhole sensing technologies for mineral exploration (Springer 2026)](https://link.springer.com/article/10.1007/s44346-026-00023-w); [PMC mirror](https://pmc.ncbi.nlm.nih.gov/articles/PMC13743651)
- A commercial borehole XRF probe is winched up and down the hole, measuring the wall chemistry (vendor description). — [J.C. Bachmann geology/prospecting](https://jcbachmann.com/en/competencies/geology-prospecting/)
- **Handheld LIBS, REE:** an older SciAps Z-300 soil study found Ce/La LODs of 0.32% (medium-textured soils) and 0.13% (fine-textured soils), and called quantitative performance "disappointing". A 2025/2026 review only *expects* handheld LIBS to reach sub-10 µg/g for most REE, which is forward-looking and not demonstrated. — [Handheld LIBS in exploration of critical metals review, Minerals 16(7):757](https://www.mdpi.com/2075-163x/16/7/757); [Application of handheld LIBS to geochemical analysis (ResearchGate)](https://www.researchgate.net/publication/302980591_Application_of_Handheld_Laser-Induced_Breakdown_Spectroscopy_LIBS_to_Geochemical_Analysis)
- **Handheld LIBS, gold:** Z-500 Au LOD of about 0.8 µg/g on surrogate samples, but Au was not detected in a 9.5 µg/g ore sample. Another review cites a practical LOD of 0.75 µg/g in rocks and drill core. A critical review gives an LOD of 100–500 ppm Au, meaning only visible gold would be detectable. These sources conflict, likely because of differences in method and instrument generation. — [Handheld LIBS to trace gold (ResearchGate)](https://www.researchgate.net/publication/338441207_Handheld_Laser-Induced_Breakdown_Spectroscopy_LIBS_as_a_fast_and_easy_method_to_trace_gold); [Advances in LIBS for geology: critical review (HAL)](https://hal.science/hal-03048883/file/S0584854719306184.pdf)
- An optional argon purge improves LIBS LODs over air (vendor). — [SciAps geochemistry and mining](https://www.sciaps.com/industries/geochemistry-and-mining)
- **Clay mineralogy hosting ionic REE:** in Madagascar ion-adsorption profiles, XRD and IR spectroscopy show the clay fraction is dominated by kaolinite and halloysite (7 Å and 10 Å), with halloysite appearing from about 1 m depth. Synchrotron mapping shows Y enriched along kaolinite/halloysite grain boundaries in Chinese and Madagascan pedolith and saprolite. Distinguishing 7 Å halloysite from kaolinite by XRD is difficult in upper laterite. — [NERC/BGS, Ambohimirahavavy IAD study](https://nora.nerc.ac.uk/id/eprint/525160/1/main.pdf); [Diamond Light Source annual review 2020/21](https://www.diamond.ac.uk/docroot/flippingbooks/DiamondAnnualReview2021/98-99/); [Adsorption of REE in regolith-hosted clay deposits (PMC)](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC7463018/)
- Particle size and associated minerals control REE desorption in a South American ion-adsorption clay. — [Sci Rep 2024, particle size and REE desorption](https://www.nature.com/articles/s41598-024-67134-2)

### Inferences
- A rover/probe could carry a SWIR/VNIR spectrometer to map kaolin-group abundance and crystallinity, Fe-oxides, and the transition from saprolite to pedolith (the zones where ionic REE accumulate). This is a context sensor for the right horizon, not a grade sensor.
- LIBS adds Li, Be, B and light-element capability but does not beat pXRF for REE. For gold, LIBS can flag visible or high-grade gold in rock, not soil anomalies.
- Raman can identify discrete REE minerals (monazite, xenotime, bastnäsite) in rock, but in ionic clays the REE are adsorbed, not in minerals, so Raman adds little (inference; not sourced).

### Gaps
- I found no published REE detection limits for any current-generation XRF-CPT or downhole XRF probe.
- I found no study quantitatively linking SWIR kaolinite/halloysite indices to exchangeable REE grade.
- Handheld SWIR instrument specifications and prices (e.g., ASD/Malvern TerraSpec, Spectral Evolution oreXpress) were not sourced.

## 4. Gamma spectrometry (Th, U, K) as REE proxy in granites and ionic clays

### Takeaway
eTh (and eU) correlate with REE where REE sit in primary minerals (monazite etc.). A 2026 regolith-REE study shows REE tracking eTh/eU and not K. Evidence specific to ion-adsorption deposits is thin. Gamma is best treated as a parent-granite and regolith mapping tool, not a predictor of ionic grade.

### Cited Findings
- A 2026 study of regolith-hosted REE deposits used airborne radiometrics (K, eTh, eU) as indirect indicators of regolith and parent lithology. Cross-correlograms show REE tracking Th and U, with K showing essentially no correlation. Densely drilled areas were used as training sets for undrilled ground. — [Resource expansion with uncertainty quantification of regolith-hosted REE deposits using radiometric data, Natural Resources Research 2026](https://link.springer.com/article/10.1007/s11053-026-10692-1); [EarthArXiv preprint](https://eartharxiv.org/repository/object/11194/download/20361/)
- Airborne-gamma Th over Red Wine Mountain (Labrador) correlated strongly with TREO in rocks. This is primary REE mineralisation, not ionic clay. — [Shives, BC Geological Survey Paper 2015-3, Using gamma ray spectrometry to find rare metals](https://cmscontent.nrs.gov.bc.ca/geoscience/PublicationCatalogue/Paper/BCGS_P2015-03-23_Shives.pdf)
- Spectral (not total-count) data are needed, because Th gamma backscatter can inflate raw U counts. — [GSC, Geophysical logging methods for uranium](https://publications.gc.ca/collections/collection_2013/rncan-nrcan/M41-10-4-2013-eng.pdf)
- A Kedah (Bukit Enggang granite) case study measured REE, Th and U by ICP-MS in Malaysian granite. — [GSM bulletin, Bukit Enggang Granite case study](https://gsm.org.my/wp-content/uploads/2023/11/Final-3-Fauzi-Updated-29.12.23.pdf)

### Inferences
- In ionic clays, REE are mobilised and re-adsorbed lower in the profile, while Th stays largely in resistant minerals and Fe-oxides (geochemical reasoning, not sourced here). Surface eTh may therefore mark the favourable granite rather than the enriched B/C horizon. A handheld or probe gamma spectrometer (e.g., RS-125/RS-230 class) is cheap context data, but expect a weak point-scale correlation with exchangeable REE.

### Gaps
- I found no published quantitative eTh–REE correlation for ion-adsorption deposits (China, Malaysia, Brazil).
- RS-125/RS-230 specifications and prices were not sourced.

## 5. Ionic-clay specifics: the exchangeable ("ionic") fraction and whether it can be measured in the field

### Takeaway
The economic number is desorbable REE: ammonium sulfate (~0.5 M), pH ~4–6 (often quoted ~pH 4–5), ~30 min. No sensor measures it in situ. pXRF, LIBS and gamma all measure total element content. The desorption test is a simple wet-chemical leach that could be done in a field lab, but the leachate still needs ICP-MS/OES. Recoveries range from about 80–95% in good ores to minimal in some deposits, so total-REE assays can badly mislead.

### Cited Findings
- On kaolinite, 0.5 M ammonium sulfate and 30 min contact achieve maximum REE recovery at pH 4–6. Recovery falls to about zero above pH 7 (hydroxide precipitation). Ce(III) may oxidise to Ce(IV) during sulfate leaching at pH 5, which lowers Ce recovery. — [OSTI, REE ion-adsorption clays: speciation on kaolinite](https://www.osti.gov/servlets/purl/1849233); [OSTI, REE ion-adsorption clays with iron](https://www.osti.gov/servlets/purl/1908170)
- Moldoveanu & Papangelakis: overall REE extraction is about 80% by ion exchange (M⁺ ↔ Ln³⁺). — [Hydrometallurgy, Recovery of REE adsorbed on clays II: ammonium sulfate](https://www.sciencedirect.com/science/article/abs/pii/S0304386X1200240X); [Overview of REE recovery by ion-exchange leaching (ResearchGate)](https://www.researchgate.net/publication/298726205_An_overview_of_rare-earth_recovery_by_ion-exchange_leaching_from_ion-adsorption_clays_of_various_origins)
- Column leaching gave up to about 91% REE recovery under optimal conditions (~95% at best). — [IAEA INIS, column leaching of REE from ion adsorption clays](https://inis.iaea.org/records/qrhz4-zp419/files/55047051.pdf?download=1)
- Counter-examples: on an Indonesian weathered-granite IAC, the conventional ammonium sulfate process was "ineffective". On an iTech Minerals clay, commercial lab test work achieved minimal extraction, and the company moved to acid baking. — [J. Sustainable Metallurgy 2025, Indonesian IAC](https://link.springer.com/article/10.1007/s40831-025-01037-y); [Springer chapter, Recovering REE from an ionic clay-hosted deposit](https://link.springer.com/chapter/10.1007/978-3-031-67398-6_134)
- UCT thesis: ion-exchangeable REE were sample-dependent (e.g., 37.7% vs 66.9% recovery from the kaolinite fraction). — [UCT thesis, Mineralogical and ion-exchange leaching study of IAC](https://open.uct.ac.za/handle/11427/30161)
- Malaysian work used sequential leaching on ion-adsorption clay (USM). — [USM eprint, Sequential leaching of Malaysian IAC REE](http://eprints.usm.my/56893/1/Sequential%20Leaching%20Of%20Malaysian%E2%80%99s%20Ion%20Adsorption%20Clay%20Rare%20Earth%20Element_Nuradrina%20Haris.pdf); [Review: IAC as REE source in Malaysia](https://www.researchgate.net/publication/369715462_A_review_of_ion_adsorption_clay_as_a_high_potential_source_of_rare_earth_minerals_in_Malaysia)
- Commercial labs sell an "ionic clay leach" with ICP finish as a distinct package. Intertek Australia 2025 lists about 66.85 per sample (currency not shown in the snippet, likely AUD) vs about 54.10 for REE fusion ICP-MS. — [Intertek Minerals Schedule of Services & Charges 2025 (AUS)](https://www.intertek.com/siteassets/minerals/pdfs/intertek-minerals-schedule-of-services-and-charges-2025-aus-lr.pdf)

### Inferences
- The data model in the app should carry two REE grades per sample: total (fusion ICP-MS) and desorbable (AS leach), plus their ratio ("% recovery"). Sensor data should only be used to prioritise which samples get the leach test.
- A ruggedised field kit is feasible: weighed sample, 0.5 M (NH₄)₂SO₄, pH-controlled, 30 min shake, filter. Its leachate could be preserved and shipped (if export rules allow) or read on a benchtop ICP-OES in a Malaysian lab. An in-situ, sensor-only measurement of the ionic fraction is not available.

### Gaps
- I found no published field-portable rapid desorption kit or validated field protocol.
- No in-situ sensor for exchangeable REE was found.
- The exact standard pH used by ALS/SGS/Intertek ionic leach packages was not confirmed.

## 6. Gold field methods: BLEG, cyanide kits, panning/HMC, MMI, PhotonAssay, metal detectors

### Takeaway
For gold in soil and stream sediment, the low-LOD methods are all lab or semi-lab: BLEG (sub-ppb), fire assay, and PhotonAssay (~0.015–0.03 ppm on ore, bulk ~500 g, non-destructive). Panning/HMC and metal detectors only find coarse or nugget gold.

### Cited Findings
- PhotonAssay (Chrysos): LOD 0.01 ppm on reagent blanks and 0.015–0.030 ppm on typical ores (depending on U, Th, Ba). It substitutes for fire assay only above about 2× the LOD (>0.06 ppm). — [Chrysos, Introduction to PhotonAssay (April 2026)](https://chrysoscorp.com/app/uploads/2026/04/Introduction-to-PhotonAssay%E2%84%A2.pdf); [Chrysos Oct 2025 overview](https://chrysoscorp.com/app/uploads/2025/10/Introduction-to-PhotonAssay%E2%84%A2-October-2025.pdf); [PhotonAssay Paper II (ResearchGate)](https://www.researchgate.net/publication/335881236_PhotonAssay_-Efficient_Bulk_Gold_Analysis_in_the_Modern_World_Paper_II)
- BLEG: large sample mass plus solvent extraction gives LODs as low as 0.1 ppb (Wikipedia lists 0.01 ppb). It reads fine-grained gold and largely misses coarse/nuggety gold (secondary source). — [Wikipedia, Bulk leach extractable gold](https://en.wikipedia.org/wiki/Bulk_leach_extractable_gold)
- Portable XRF cannot replace fire assay for resource estimation. — [VRXRF guide](https://www.vrxrf.com/resource/guide/can-portable-xrf-be-used-in-mineral-exploration/)
- Review of indicator minerals, pathfinders and portable instruments in exploration. — [ResearchGate review](https://www.researchgate.net/publication/359444844_Indicator_Minerals_Pathfinder_Elements_and_Portable_Analytical_Instruments_in_Mineral_Exploration_Studies)

### Inferences
- For a jungle rover: collect -80 mesh soil or stream sediment (and HMC from panning for visual gold grain counts). Use pXRF pathfinders as the real-time layer and send samples to lab BLEG, fire assay or PhotonAssay.

### Gaps
- I found no MMI (SGS Mobile Metal Ion) Au LOD source. Unverified background: MMI Au LOD ~0.1 ppb.
- I found no sources on field cyanide-leach kit performance or on metal-detector depth/size sensitivity.

## 7. Magnetic susceptibility and conductivity as context sensors

### Takeaway
Not researched in depth within the tool budget. These are context sensors (lithology, magnetite destruction in weathering, clay/water content) rather than REE or Au grade sensors.

### Cited Findings
- No sources retrieved specifically on magnetic susceptibility or conductivity for REE/Au field work in this session.

### Inferences
- Handheld susceptibility meters (KT-10 class) help separate granite phases and weathering intensity. Soil EC/moisture probes are needed anyway to flag samples too wet for pXRF (see §1). This is background reasoning, not sourced.

### Gaps
- All quantitative specifications and costs for magnetic susceptibility and conductivity sensors are unsourced.

## 8. Lab side: methods, costs, turnaround, Malaysian/regional labs, sample export

### Takeaway
Standard practice is total REE by lithium-borate fusion ICP-MS, desorbable REE by ammonium sulfate ionic leach with ICP finish, and gold by fire assay, PhotonAssay or BLEG. Published schedules put REE fusion ICP-MS at about 52–54 and ionic leach at about 65–67 per sample (Intertek AUS 2024–25; currency likely AUD). In-country options include SGS Malaysia (REE package by ICP-AES/MS) and Nuclear Malaysia (ICP-MS at ppb, NAA covering REE). A raw-REE export moratorium has been in force since 1 Jan 2024. A 2026 parliamentary reply says raw REE may be exported for R&D and processing under conditions, so shipping clay samples overseas needs a permit check.

### Cited Findings
- Intertek Australia 2025: ionic clay leach with ICP finish about 66.85 per sample, REE fusion ICP-MS package about 54.10. 2024 figures were about 65.00 and 52.60. Currency was not shown in the snippet (likely AUD), and sample preparation is extra. — [Intertek 2025 AUS schedule](https://www.intertek.com/siteassets/minerals/pdfs/intertek-minerals-schedule-of-services-and-charges-2025-aus-lr.pdf); [Intertek 2024 AUS schedule](https://www.intertek.com/contentassets/7fcf1bd5099b4a78a6e978742ba908d2/intertek-minerals-schedule-of-services-and-charges-2024-aus.pdf)
- ALS publishes per-sample geochemistry fee schedules (USD 2023). A third-party summary cites ME-MS61 four-acid ICP-MS (48 elements) at C$40.95 and 2 kg preparation at C$12.25 (2022; secondary, verify). — [ALS Geochemistry Fee Schedule USD 2023](https://cdn-ceo-ca.s3.amazonaws.com/1i9bork-ALS+Geochemistry+Fee+Schedule+USD+2023.pdf); [Farmonaut summary (secondary)](https://farmonaut.com/mining/assay-tech-7-powerful-mineral-assay-and-testing-solutions)
- SGS Malaysia offers "radioactive & rare earth element (REE)" packages by ICP-AES or ICP-MS. — [SGS Malaysia, REE analysis](https://sgs.my/en/mining/analytical-services/geochemistry/trace-elements/radioactive-and-rare-earth-element-analysis)
- Nuclear Malaysia (Bangi) offers ICP-MS for trace elements at ppb in soil, sediment and minerals, and NAA for more than 30 elements including REE. ISO/IEC 17025 accreditation is cited for gamma radionuclides (radiochemistry lab), not for ICP-MS (older catalogue). — [Nuclear Malaysia technical services catalogue](https://anyflip.com/igxn/xowr/basic)
- **Export rules:** the moratorium on raw rare earth exports has been in force since 1 Jan 2024, with an NRES short-term suspension spanning 2025–2027. — [The Edge Malaysia, NRES on SOP/export](https://theedgemalaysia.com/node/732068); [NST Sept 2026, "Malaysia's rare earths need more than a ban"](https://www.nst.com.my/amp/business/economy/2026/09/1542548/mine-magnet-malaysias-rare-earths-meed-more-ban)
- The Perak Kenering (Hulu Perak) pilot has periodic Cabinet approval to export REE carbonate. — [Malay Mail, 3 Dec 2025](https://www.malaymail.com/amp/news/malaysia/2025/12/03/perak-not-affected-by-federal-govt-short-term-ree-export-ban-says-mb/200634)
- Dewan Rakyat (7 Oct 2026): raw REE may be exported for R&D and processing, "subject to conditions". — [The Star, 7 Oct 2026](https://www.thestar.com.my/news/nation/2026/10/07/raw-rare-earths-may-be-exported-for-rd-processing-dewan-rakyat-told)
- A single source reports a 17 Nov 2026 exception for France. Unverified, single source. — [boenexus insight](https://boenexus.com/insights/ai-rare-earths-malaysia)
- Kedah was earlier reported as still considering adoption of the moratorium SOP (older report). — [The Edge Malaysia](https://theedgemalaysia.com/node/732068)

### Inferences
- The safest plan is to keep REE analysis in-country: SGS Malaysia, Nuclear Malaysia, or university labs (USM, UKM). Alternatively, prepare samples in Malaysia and ship only pulps or leachates under an R&D permit. Whether exploration samples count as "raw rare earths" under the moratorium needs direct confirmation from NRES/JMG.

### Gaps
- I found no Malaysia-specific price lists or turnaround times for ALS, SGS or Intertek.
- It is unconfirmed whether ALS or Intertek run a sample-prep or analytical lab in Malaysia.
- JMG lab services were not found.
- I found no explicit rule on permits for exploration-sample export (as opposed to commercial raw-REE export).
- PhotonAssay availability in SE Asia was not checked.

## 9. QA/QC for field sensors: calibrating pXRF against lab, CRMs, correlations

### Takeaway
Use matrix-matched calibration from paired pXRF and fusion ICP-MS samples (typically 5–10% of samples), run CRMs and blanks each session, and report 2σ instrument error. Treat factory "soil/geochem" modes as uncalibrated for REE.

### Cited Findings
- Matrix-based adjustments use samples with matrices similar to the unknowns, checked against lab ICP-MS. — [Thermo Fisher REE app note](https://documents.thermofisher.com/TFS-Assets/CAD/Application-Notes/RareEarthREE.pdf)
- For low LODs, calibrate pXRF with custom standards and report instrument error at 2σ. ICP-MS is the usual route for ppb-level REE (patent; secondary-quality source). — [USPTO patent 11644454](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/11644454)
- pXRF LODs depend on calibration, matrix and count time. Vendor-supplied values should be verified with a multi-standard approach. — [Methods & Protocols 2024, multi-standard verification of XRF](https://doi.org/10.3390/mps7040053)
- The GEEA Phase 1 pXRF evaluation used control reference materials and found manufacturer optimum LODs too high for many geological materials. — [Lyell Collection GEEA](https://www.lyellcollection.org/doi/full/10.1144/geochem2013-241)
- Near-LOD over-recovery reached up to about 500%, so data below about 2–3× LOD should be censored. — [Applied Sciences 2022](https://www.mdpi.com/2076-3417/12/23/12189)

### Inferences
- Rover QA loop: at start, mid-shift and end, scan a blank (SiO₂) plus one or two REE CRMs. Duplicate about 5% of samples. Ship about 10% of scanned samples (stratified across the pXRF range) for fusion ICP-MS and AS leach, then regress per element and apply the correction in the app.

### Gaps
- I found no specific ionic-clay REE CRMs (e.g., OREAS) with certified desorbable values. This was not searched due to the tool budget.
- No published pXRF-vs-ICP-MS R² values for REE in clay-rich saprolite were found.
