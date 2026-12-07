# E3 QA/QC formulas and reference datasets (MineLib, GSLIB, Selinsing/Penjom)

Research date: 2026-12-06. Each value below was copied from a document opened in this session (opened through WebFetch, which returns a text extraction, so equations can come out garbled). Anything not opened is marked **UNVERIFIED**. The sandbox proxy blocked direct curl downloads of the PDFs (HTTP 403), so no file could be checked byte for byte.

## E3 QA/QC: a published guide with worked numbers (HARD / CVavg, CRM rules, blanks, precision targets)

### Takeaway
The best open-licence source I could open is Abzalov (2011), "Sampling Errors and Control of Assay Data Quality in Exploration and Mining Geology", a chapter in the InTech book *Applications and Experiences of Quality Control*, licensed CC BY-NC-SA 3.0. It gives the per-pair CV and average-CV formulas, AMPD/HARD, RMA, CRM acceptance tests and control-chart trend rules, and a table of precision limits by deposit type. It does **not** include a worked numerical duplicate dataset with computed CVavg/HARD, and it gives no numeric blank threshold. Unit-test fixtures will therefore have to be built from the formulas, by hand calculation or against a second implementation, not copied from a published table.

### Cited Findings
- **Source and licence.** Abzalov, M. (2011), "Sampling Errors and Control of Assay Data Quality in Exploration and Mining Geology", in *Applications and Experiences of Quality Control*, ed. O. Ivanov, InTech, published online 26 April 2011, chapter pp. ~611–644. Licence: Creative Commons Attribution-NonCommercial-ShareAlike 3.0. — [InTech PDF](https://cdn.intechopen.com/pdfs/14863.pdf)
- **Per-pair precision, Eq. 22, p. 629.** SD_i = |a_i − b_i|/√2 (footnote 2). CV_i% = 100 × SD_i / Mean_i, with Mean_i = (a_i + b_i)/2. The extracted equation is garbled, so check it against the PDF before relying on it. — [InTech PDF](https://cdn.intechopen.com/pdfs/14863.pdf)
- **Average CV, Eq. 23, p. 629.** CV_avg% = 100 × sqrt( (1/N) Σ CV_i² ), i.e. the root mean square of the per-pair relative SD. This is the Stanley & Lawie (2007) recommended form. The extraction was garbled. In terms of the pair this is CV_avg% = 100 × sqrt( (2/N) Σ (a_i−b_i)²/(a_i+b_i)² ), my algebra from SD_i = |a−b|/√2 and mean = (a+b)/2; check the PDF before hard-coding it. — [InTech PDF](https://cdn.intechopen.com/pdfs/14863.pdf)
- **AMPD and HARD, Table 3, p. 630.** AMPD = |a−b|/(a+b) × 100%. HARD is "simply the half of the corresponding AMPD". Table 3 relates both to CV%; the extraction read approximately "AMPD ≈ 2 × CV%" and "HARD ≈ CV%", but the constants are unclear. Algebraically, CV_i = √2·|a−b|/(a+b), so AMPD = CV/√2 and HARD = CV/(2√2) as defined here. That is my derivation and conflicts with the garbled extraction, so confirm against the PDF. — [InTech PDF](https://cdn.intechopen.com/pdfs/14863.pdf)
- **Reduced major axis (RMA), Eqs. 25–27, pp. 630–631.** Slope W1 = SD(b)/SD(a). Intercept W0 = mean(b) − W1·mean(a). Scatter S_RMA = sqrt( 2(1−r)(Var(a)+Var(b)) ). Relative precision P%_RMA is Eq. 30, garbled in extraction. — [InTech PDF](https://cdn.intechopen.com/pdfs/14863.pdf)
- **Relative difference plot, Eq. 31, p. 632.** RD% = (100/N) Σ (a_i − b_i)/((a_i + b_i)/2). Pairs are sorted by mean grade and smoothed with a moving window. In the Fig. 12 example the mean RD% is −21.6; at point A (sequence 100) RD = −16% at Cu = 1.1%. — [InTech PDF](https://cdn.intechopen.com/pdfs/14863.pdf)
- **CRM accuracy tests, Eqs. 14–17 and 21, pp. 623–625.**
  - Eq. 14: |m − μ| ≤ 2·sqrt(σ_L² + S_W²/n).
  - Eq. 15, large n: |m − μ| ≤ 2σ_L.
  - Eq. 16, σ_L unknown: |m − μ| ≤ 4S_W.
  - Eq. 17, precision: (n−1)S_W²/σ_C² ≤ χ²(n−1; 0.95), with at least 3 repeats.
  - Eq. 21, single assay: |X − μ| ≤ 2σ_C.

  Eq. 14 was reconstructed from garbled text. — [InTech PDF](https://cdn.intechopen.com/pdfs/14863.pdf)
- **Control-chart pattern rules, pp. 626–627, citing Leaver et al. 1997.** About 95% of points should lie within ±2 SD and about 5% outside, with equal numbers above and below the mean. Trend flags: "two successive points lie outside of the two standard deviation range" or "four successive points lie outside the one standard deviation range". The chapter does not label limits as "warning" or "failure". — [InTech PDF](https://cdn.intechopen.com/pdfs/14863.pdf)
- **Blanks, p. 623.** Blank material is "usually below detection at the given laboratory". No numeric multiple of LDL is given. — [InTech PDF](https://cdn.intechopen.com/pdfs/14863.pdf)
- **Insertion rates, p. 638.** Field duplicates 5–10%. Pulp duplicates 3–5%. Standards 3–5% per batch. At least 5% of duplicates sent to an external (umpire) lab. — [InTech PDF](https://cdn.intechopen.com/pdfs/14863.pdf)
- **Precision limits as CV%, best/acceptable, Table 4, p. 641.** The text calls these "approximate guidelines" (p. 640). Row-to-sample-type alignment was imperfect in the extraction; verify before use.
  - Gold, very coarse/nuggety, coarse rejects: 20(?)/40
  - Gold, coarse rejects: 20/30
  - Gold, pulp duplicates: 10/20
  - Gold coarse–medium, pulp: Au 7.5/15, Cu 5/10
  - Cu-Mo-Au porphyry: Cu 5/10, Mo 10/15, Au 10/15
  - Cu-Au skarn/IOCG: Cu 3/10, Mo 5/10, Au 5/10
  - Cu-Au-Fe skarn/IOCG, coarse rejects: Cu 7.5/15, Au 15/25
  - Iron ore (CID), field duplicates: Fe 1/3, Al2O3 10/15, SiO2 5/10, LOI 3/5
  - Ni-Cu-PGE, coarse rejects: Ni 10/15, Cu 10/15, PGE 15/30
  - Ni-Cu-PGE, pulp: Ni 5/10, Cu 5/10, PGE 10/20
  - Heavy mineral sands, field duplicates/coarse rejects: THM 5/10

  — [InTech PDF](https://cdn.intechopen.com/pdfs/14863.pdf)
- **Other worked numbers in the chapter.**
  - Gy sampling-constant calibration, Fig. 3, p. 617: K = 195.3, α = 1.1.
  - Default for gold veins, p. 615: K = 470, α = 1.5.
  - Nomogram, Fig. 4: about 20% error at the 200 g / −0.5 mm stage.
  - Yandi twin holes, p. 634: Al2O3 CV% rose from 23.8% to 35.7% as twin separation grew from 1 m to 10 m.

  These could serve as a Gy nomogram test. — [InTech PDF](https://cdn.intechopen.com/pdfs/14863.pdf)
- **Other sources found.** Searching located Stanley & Lawie and related precision literature: the Thompson & Howard (1976) duplicate method, the Stanley (Sampling 2012) "Average relative error in geochemical determinations: clarification, calculation and a plea for consistency", and Newfoundland & Labrador government open-file QA/QC appendices. None of these were opened. — [OneMine listing](https://onemine.org/documents/average-relative-error-in-geochemical-determinations-clarification-calculation-and-a-plea-for-consistency-31b12265-3348-4f2c-b091-f58cbc224f80-); [AusIMM listing](https://ausimm.com/publications/conference-proceedings/sampling-2012-conference/average-relative-error-in-geochemical-determinations---clarification-calculation-and-a-plea-for-consistency); [NL OF_012A Appendix C](https://www.gov.nl.ca/iet/files/OF_012A_1843_AppendixC.pdf)

### Inferences
- For E3 tests, implement CV_i, CV_avg (RMS), AMPD, HARD, RD% and RMA exactly as defined above. Build fixtures from small hand-computed pairs. Example, my arithmetic: a=1.0, b=1.2 gives mean 1.1, SD = 0.2/√2 = 0.141421, CV_i = 12.856%, AMPD = 9.0909%, HARD = 4.5455%. Cross-check against a second implementation, since no published worked dataset was opened.
- Make CRM rules configurable: ±2σ (Eq. 15/21), "2 successive beyond 2σ", and "4 successive beyond 1σ" are sourced. A ±3σ "failure" rule is common industry practice but was not found in an opened source.
- Gold precision gates for Pahang gold: pulp duplicates CV ≤ 10% (best) / 20% (acceptable); coarse rejects 20/30 (Abzalov 2011 Table 4).

### Gaps
- **Abzalov (2008)**, "Quality control of assay data: a review of procedures for measuring and monitoring precision and accuracy", *Exploration and Mining Geology* 17(3–4): not opened. It is behind a paywall (CIM/GeoScienceWorld). Its formulas and precision table are **UNVERIFIED**.
- **Stanley & Lawie (2007)**, GEEA 7(3) (Lyell Collection): not opened. Its exact CVavg formula and its statement of relationships between precision metrics are **UNVERIFIED**.
- **"±20% HARD at the 90th percentile for field duplicates (gold)"** and similar thresholds (e.g. 90% of pulp pairs within ±10% HARD): no opened source states them. **UNVERIFIED**, treat as industry folklore until a source is found.
- **Blank thresholds** (3×, 5× or 10× LDL): no opened source states them. **UNVERIFIED**. Abzalov 2011 gives only "usually below detection".
- **±3σ failure and bias-trend rules** (e.g. Westgard-style runs, such as several consecutive points on one side of the mean): not found in an opened source. **UNVERIFIED**.

## MineLib: URL, licence, UPIT optimal values, file format

### Takeaway
MineLib is live at https://mansci-web.uai.cl/minelib/ under a CC BY-SA 3.0 licence. The paper itself gives the library URL as http://mansci.uai.cl/minelib. The paper's Table 1 lists 11 UPIT instances with their optimal values, copied below. Files are ASCII: a block model, a precedence file, and one optimization-model descriptor per problem type (`.upit`, `.cpit`, `.pcpsp`).

### Cited Findings
- **Live site.** https://mansci-web.uai.cl/minelib/ states "Minelib is licensed under a Creative Commons Attribution-ShareAlike 3.0 Unported License". It links a preprint and DOI 10.1007/s10479-012-1258-3. The library covers "the ultimate pit limit problem and two variants of open pit production scheduling problems". — [MineLib site](https://mansci-web.uai.cl/minelib/)
- **Paper.** Espinoza, Goycoolea, Moreno, Newman (2013), "MineLib: a library of open pit mining problems", *Annals of Operations Research* 206(1):93–114. The paper gives the library URL as http://mansci.uai.cl/minelib (Section 4, p. 16 of the preprint). — [preprint (scispace)](https://scispace.com/pdf/minelib-a-library-of-open-pit-mining-problems-2ugxlreisk.pdf); [RePEc](https://ideas.repec.org/a/spr/annopr/v206y2013i1p93-11410.1007-s10479-012-1258-3.html)
- **UPIT instances: blocks, precedences, optimal value.** Preprint Tables 1–2, pp. 17–18. Values are as extracted; the order of the precedence and value columns was rebuilt by the extraction tool, so spot-check them against the PDF.

  | Instance | Blocks | Precedences | UPIT optimum |
  |---|---|---|---|
  | newman1 | 1,060 | 3,922 | 26,086,899 |
  | zuck_small | 9,400 | 145,640 | 1,422,726,898 |
  | d | 14,153 | 219,778 | 652,195,037 |
  | zuck_medium | 29,277 | 1,271,207 | 1,075,124,490 |
  | p4hd | 40,947 | 738,609 | 293,373,256 |
  | marvin | 53,271 | 650,631 | 1,415,655,436 |
  | w23 | 74,260 | 764,786 | 510,973,998 |
  | zuck_large | 96,821 | 1,053,105 | 122,220,280 |
  | sm2 | 99,014 | 96,642 | 2,743,603,730 |
  | mclaughlin_limit | 112,687 | 3,035,483 | 1,495,726,474 |
  | mclaughlin | 2,140,342 | 73,143,770 | 1,495,886,962 |

  — [preprint](https://scispace.com/pdf/minelib-a-library-of-open-pit-mining-problems-2ugxlreisk.pdf)
- **CPIT, Table 2: |R|, LP upper bound, best known value, gap.**
  - Newman1: 2, 24,486,184, 23,483,671, 4.1%
  - Zuck small: 2, 854,182,396, 788,652,600, 7.7%
  - D: 2, 409,498,555, 396,858,193, 3.1%
  - Zuck medium: 2, 710,641,410, 615,411,415, 13.4%
  - P4HD: 2, 247,415,730, 246,138,696, 0.5%
  - Marvin: 2, 863,916,131, 820,726,048, 5.0%
  - W23: 3, 400,653,199, 392,226,063, 2.1%
  - Zuck large: 2, 57,389,094, 56,777,190, 1.1%
  - SM2: 2, 1,648,051,083, 1,645,242,774, 0.2%
  - McLaughlin limit: 1, 1,078,979,501, 1,073,327,197, 0.5%
  - McLaughlin: 1, 1,079,024,268, 1,073,530,279, 0.5%

  — [preprint](https://scispace.com/pdf/minelib-a-library-of-open-pit-mining-problems-2ugxlreisk.pdf)
- **PCPSP, Table 3: |D|, |R|, LP upper bound, best known value, gap.**
  - Newman1: 2, 2, 24,486,549, 23,658,230, 3.4%
  - Zuck small: 2, 2, 905,878,172, 872,372,967, 3.7%
  - D: 2, 2, 410,891,003, 406,871,207, 1.0%
  - Zuck medium: 2, 2, 750,519,109, 675,931,038, 9.9%
  - Marvin: 2, 2, 911,704,665, 885,968,070, 2.8%
  - W23: 4, 7, 387,693,394, 0 (no feasible TopoSort solution, due to blending constraints), 100%
  - Zuck large: 2, 2, 57,938,790, 57,334,014, 1.0%
  - SM2: 2, 2, 1,652,394,327, 1,650,439,213, 0.1%
  - McLaughlin limit: 2, 1, 1,324,829,727, 1,321,662,551, 0.2%
  - McLaughlin: 2, 1, 1,512,971,680, 1,510,126,435, 0.2%

  P4HD has no PCPSP instance. — [preprint](https://scispace.com/pdf/minelib-a-library-of-open-pit-mining-problems-2ugxlreisk.pdf)
- **File format, Appendices A–D, pp. 24–27.** ASCII; `%` starts a comment; fields are separated by spaces, tabs or colons.
  - Block file: `<id> <x> <y> <z> <str1>...<strk>`, with ids from 0 and z pointing up.
  - Precedence file: `<b> <n> <p1>...<pn>`.
  - Model descriptor headers: NAME, TYPE (UPIT|CPIT|PCPSP), NBLOCKS, NPERIODS, NDESTINATIONS, NRESOURCE_SIDE_CONSTRAINTS, NGENERAL_SIDE_CONSTRAINTS, DISCOUNT_RATE.
  - Model descriptor sections: OBJECTIVE_FUNCTION (`<b> <p_b1>...`), RESOURCE_CONSTRAINT_COEFFICIENTS (`<b> <r> <v>` or `<b> <d> <r> <v>`), RESOURCE_CONSTRAINT_LIMITS (`<r> <t> <L|G|I> <v1> [<v2>]`), GENERAL_CONSTRAINT_COEFFICIENTS, GENERAL_CONSTRAINT_LIMITS.

  — [preprint](https://scispace.com/pdf/minelib-a-library-of-open-pit-mining-problems-2ugxlreisk.pdf)
- **Independent re-solve.** The AMPL Colab notebook downloads files as `{instance}/{instance}.{prec,upit,cpit,pcpsp}` from the ampl/colab.ampl.com GitHub mirror and cites https://mansci-web.uai.cl/minelib/Help.xhtml for the format. Its newman1 results:
  - UPIT: 26,086,899.03, with 1,059 of 1,060 blocks extracted.
  - CPIT: 24,176,864.82 (solver gap 0%).
  - PCPSP: 24,176,864.82, with 487 processing and 572 waste blocks.

  — [AMPL Colab](https://colab.ampl.com/notebooks/minelib-in-ampl-and-amplpy.html)

### Inferences
- **UPIT test.** newman1 (26,086,899, i.e. 26,086,899.03 unrounded) is the ideal small UPIT regression test. marvin and mclaughlin_limit are good medium and large tests.
- **The paper's CPIT values are not optima.** The AMPL newman1 CPIT optimum (24,176,864.82) is above the paper's 2013 "best known" value (23,483,671) and below the LP bound (24,486,184). Treat Tables 2 and 3 as historical lower bounds, not targets.
- **Licence.** CC BY-SA 3.0 permits redistributing the instances in a test-fixture repository, provided attribution is given and the licence is kept (share-alike).

### Gaps
- I did not open Help.xhtml or the per-instance download pages on the live site, so current file names and sizes there are **UNVERIFIED**.
- I did not open the AMPL GitHub mirror's licence.
- No published post-2013 table of improved CPIT/PCPSP values was opened. Later papers report better values, but these are **UNVERIFIED** here.

## GSLIB reference datasets, Deutsch & Journel (1998) examples, licence, GeostatsPy

### Takeaway
GeostatsPy (MIT licence, v0.0.79, released 7 Nov 2025) re-implements the main GSLIB programs in Python: gamv, varmapv, kb2d, ik2d, kb3d, sgsim, declus, nscore, backtr. Its PyPI page does not claim numerical validation against GSLIB outputs. I could not open a current official download page or licence statement for GSLIB itself, or for cluster.dat/true.dat.

### Cited Findings
- **GeostatsPy package.**
  - Version 0.0.79, released 7 Nov 2025, MIT License.
  - `geostatspy.geostats` includes `backtr`, `nscore`, `declus`, `gam`, `gamv`, `varmapv`, `vmodel`, `kb2d`, `ik2d`, `kb3d`, `sgsim`, `postsim`, `correct_trend`.
  - `geostatspy.GSLIB` wraps GSLIB executables.
  - Source: github.com/GeostatsGuy/GeostatsPy. macOS GSLIB executables: github.com/GeostatsGuy/GSLIB_MacOS.
  - No statement of numerical verification against GSLIB. The new 3D SGSIM/SISIM was "tested" for SK/OK, stationary mean and data conditioning, but not for locally variable mean or collocated cokriging.

  — [PyPI geostatspy](https://pypi.org/project/geostatspy)
- **GeostatsPy e-book datasets.** Twelve (`12_sample_data.csv`, `12_AI.csv`), `Density_Por_data.csv`, SNMSv5, and `unconv_MV_v5.csv`, all served from raw.githubusercontent.com/GeostatsGuy/GeoDataSets/master/. All are synthetic. The page states no formal licence, only that the author will "freely share the datasets" and asks for citation through Zenodo DOIs. cluster.dat and true.dat are not mentioned. — [GeostatsPy datasets page](https://geostatsguy.github.io/GeostatsPyDemos_Book/GeostatsPy_datasets.html)
- **Other GSLIB distributions found by search, not opened.** GitHub mirrors of GSLIB source and executables (OriGenAI/gslib, upc-ghs/gslib-executables, GeostatsGuy/GSLIB_MacOS) and an OSTI code record. — [OriGenAI/gslib](https://github.com/OriGenAI/gslib); [upc-ghs/gslib-executables](https://github.com/upc-ghs/gslib-executables); [GSLIB_MacOS](https://github.com/GeostatsGuy/GSLIB_MacOS); [OSTI code-54616](https://www.osti.gov/biblio/code-54616)

### Inferences
- **Practical reference path.** Run the original GSLIB executables (`gamv`, `kb2d`, `declus`) on a public dataset with their sample parameter files. Store the outputs as golden files, and cross-check the Rust engine against both GSLIB and GeostatsPy (MIT licence, safe to use as a test oracle).
- **Datasets.** cluster.dat and true.dat ship with the GSLIB distribution, but their licence terms were not verified. Before bundling them, check the licence file in the source distribution. If unclear, use GeostatsPy GeoDataSets with attribution, or synthetic data.

### Gaps
- **GSLIB itself.** gslib.com availability, the GSLIB licence text, and the contents and values of cluster.dat and true.dat were not opened: **UNVERIFIED**.
- **Deutsch & Journel (1998)** worked kriging/variogram example values (e.g. declustered mean of cluster.dat, kb2d outputs): the book was not opened. **UNVERIFIED**; do not hard-code them from memory.
- **CCG (U. Alberta) download pages** were not opened.

## Selinsing (Monument Mining) NI 43-101 and Penjom JORC: published hole data and resource parameters

### Takeaway
The 31 Jan 2019 Selinsing NI 43-101 (Snowden, project AU10173) is free on monumentmining.com. It contains drilling summary tables and a collar location plan, but no collar, survey or assay listings, and its table of contents shows no appendices. The resource parameters sit in Section 14 tables that the text extraction could not read, apart from the cut-offs and the estimation method for old tailings. Penjom publishes only headline resource and reserve ounces on its website; no JORC technical report or hole data was found there.

### Cited Findings
- **Report identity.** "Selinsing Gold Sulphide Project – NI 43-101 Technical Report", marked "CONSOLIDATED REPORT", Project No. AU10173, "Final 31 January 2019". Compiled by Snowden Mining Industry Consultants Pty Ltd (compiler Frank Blanchfield; reviewer Tarrant Elkington). QP certificates: John Graindorge, Frank Blanchfield, Michael Kitney, Fred William Kock. Resources are depleted to end of March 2018. — [monumentmining.com 2019 NI 43-101](https://monumentmining.com/site/assets/files/4116/2019-01-31-selinsing-ni43-101.pdf)
- **Drillhole data.**
  - The report includes Sections 10.2 "Collar surveying" and 10.3 "Downhole surveying".
  - Drilling summaries: Tables 10.1 (to end Feb 2016), 10.2 (after Feb 2016), 10.3 (Selinsing 2012–2015) and 10.4 (Buffalo Reef 2012–2016), plus a Fig. 10.1 collar location plan.
  - No assay or collar listings appear in the extracted text, and the table of contents ends at "28 REFERENCES" (p. 354) with no appendices.

  — [2019 NI 43-101](https://monumentmining.com/site/assets/files/4116/2019-01-31-selinsing-ni43-101.pdf)
- **Cut-offs.** Selinsing (Table 1.1): oxide 0.3 g/t Au, transitional 0.5, fresh 0.5. Buffalo Reef (Table 1.2): oxide 0.3, transitional 0.5, fresh 0.5 for all four zones (BRN, BRC, Felda, BRS). — [2019 NI 43-101](https://monumentmining.com/site/assets/files/4116/2019-01-31-selinsing-ni43-101.pdf)
- **Resource method.**
  - Selinsing gold is modelled with indicator variograms, using the MINZONE 3000 mineralised domain (Table 14.5 indicator thresholds, Table 14.7 indicator variogram models, Fig. 14.10 median-indicator variogram), which suggests multiple indicator kriging.
  - Buffalo Reef: Au/As variogram models in Table 14.32, Sb indicator variograms in Table 14.33 (MINZONE 2000), and domains BRSCF/BRN with LODE codes 201 and 101.
  - Other parameter tables exist but their values could not be read from the extraction: top-cuts (Table 14.29, Buffalo Reef), block model settings (Table 14.8 Selinsing, local mine grid; Table 14.34 Buffalo Reef), search neighbourhoods (Tables 14.13, 14.38) and default bulk densities (Tables 14.16, 14.43).
  - Old tailings are estimated by ID² from 1.5 m composites, using 201 holes for 1,503 m on a 20 m × 20 m spacing. Stockpile density applies a 25% swell factor.

  — [2019 NI 43-101](https://monumentmining.com/site/assets/files/4116/2019-01-31-selinsing-ni43-101.pdf)
- **Earlier reports on the company site.** The 2013-05-23 Selinsing NI 43-101, a 2016 prefeasibility report (announced 14 Dec 2016), the 2011 Buffalo Reef report (Snowden), the Dec 2007 preliminary assessment, the 2006 Snowden report, and the 2018 Mengapur MRE. Not opened. — [2013 report](https://monumentmining.com/site/assets/files/3784/2013-05-23_selinsingni43-101.pdf); [Stockhouse 2016 PFS release](https://stockhouse.com/news/press-releases/2016/12/14/monument-files-ni-43-101-technical-report-on-prefeasibility-study-at-selinsing); [other report](https://monumentmining.com/site/assets/files/3778/monument-selinsing-technical-report.pdf)
- **Later drilling.** A December 2025 press release reports "first 16 drill hole results of Selinsing mine expansion drilling program". Not opened, so whether it contains a hole table is **UNVERIFIED**. — [finanznachrichten Dec 2025](https://www.finanznachrichten.de/nachrichten-2025-12/67141924-monument-mining-monument-announces-first-16-drill-hole-results-of-selinsing-mine-expansion-drilling-program-399.htm)
- **Penjom website.** J Resources' Penjom page gives Ore Reserves of 414,000 oz Au Proven & Probable ("JORC Compliant") and Mineral Resources of 1,420,000 oz Au Measured, Indicated & Inferred, as of 31 Dec 2023. The mine has been "in production since late 1996". No technical report or drillhole data is provided. — [J Resources Penjom](https://www.jresources.com/penjom-mine)
- **Penjom elsewhere.** Search also found Petromindo news on Penjom tailings-dam drilling and underground studies. Not opened. — [Petromindo](https://www.petromindo.com/news/article/j-resources-reports-encouraging-drilling-results-at-penjom-tailings-dam)

### Inferences
- Neither Selinsing nor Penjom gives raw drillhole data (collars, surveys, assays) that mine-deck could use as a public test dataset. Use the Selinsing report only for domain and parameter context: cut-offs of 0.3 (oxide) and 0.5 g/t (transitional/fresh), MIK on a MINZONE domain, ID² for tailings.
- Press-release drill tables (Monument 2025) might give intercept-level data only, not full assay strings.

### Gaps
- **Selinsing Section 14 values** (top-cut values, variogram nugget/sill/ranges, block size, densities, search parameters) are in tables the extraction could not read. Open PDF pages around Section 14 directly to copy them. **UNVERIFIED**.
- **SEDAR+.** I did not check whether the 2019 report, or any later Selinsing technical report (2020–2026), is filed on SEDAR+. SEDAR+ needs interactive search, so this is **UNVERIFIED**. I also did not confirm a 2019 "feasibility" study specifically; the 2019 document is titled a consolidated "Gold Sulphide Project" technical report.
- **Penjom JORC Table 1 or competent-person reports.** None were found publicly. The SGX-linked "QPR/IQPR" summaries that turned up in search appear to belong to other SGX issuers and were not opened.
