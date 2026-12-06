# E4 Malaysian datums: reference values for unit tests

Method and access notes, applying to all sections:
- **EPSG values (main source).** Taken from the EPSG Dataset **v12.029 (EPSG.DATE 2025-10-02)** as bundled in `proj.db` of PROJ 9.8.1 / pyproj 3.8.0 (wheel `pyproj-3.8.0-cp312-cp312-manylinux_2_28_x86_64.whl` from [PyPI](https://pypi.org/project/pyproj/3.8.0/), file `pyproj/proj_dir/share/proj/proj.db`, metadata table `EPSG.VERSION=v12.029`). I queried the SQLite tables directly (`projected_crs`, `conversion`, `geodetic_datum`, `ellipsoid`, `helmert_transformation_table`, `concatenated_operation`, `usage`/`extent`). The sandbox proxy blocked epsg.org, epsg.io, iogp.org, jupem.gov.my, people.utm.my and cdn.proj.org for direct download (HTTP 403). The online EPSG registry may have newer versions than v12.029. The parameter values below are verbatim database values.
- **EPSG unit 9110 ("sexagesimal DMS").** A value in this unit is packed DDD.MMSSsss. For example, 323.013286728 means 323°01'32.86728". Each value below has its decoded decimal degrees next to it. I did the decoding arithmetic myself; it is not a quoted source value.
- **IOGP 373-7-2 (Sept 2019 revision, 162 pp.).** WebFetch only returned text up to p. 46, which stops in the middle of the Cassini-Soldner formulas. Pages 45-63 (Cassini and Hotine worked examples) **could not be read from the PDF**. The worked-example numbers below were instead copied from the EPSG registry method pages (epsg.org/coord-operation-method_98xx), which reproduce the GN7-2 examples. I read those pages through a summarising fetch tool, not as raw text. I then checked every final E/N independently with PROJ 9.8.1 (agreement within 1 cm).

---

## Q1. IOGP GN 7-2 worked examples: Hotine Oblique Mercator and Cassini-Soldner

### Takeaway
The GN7-2 / EPSG Hotine Oblique Mercator example does use **Timbalai 1948 / R.S.O. Borneo (m)** (EPSG:29873, variant B, method 9815). Forward: 5°23'14.1129"N, 115°48'19.8196"E -> E = 679245.73 m, N = 596562.78 m. The Cassini-Soldner (EPSG 9806) example is **Trinidad 1903 / Trinidad Grid**, in Clarke's links, not a Malaysian CRS. **All Malaysian state Cassini grids in EPSG use method 9806, the standard non-hyperbolic Cassini.** Hyperbolic Cassini (9833) is not used for any of them.

### Cited Findings

**IOGP 373-7-2 document facts**
- Title: IOGP Publication 373-7-2, Geomatics Guidance Note number 7, part 2, "Coordinate Conversions and Transformations including Formulas". The copy at this URL is the **September 2019** revision, 162 pages. Its table of contents gives these locations: §3.2.2 Cassini-Soldner starts p. 45; §3.2.2.1 Hyperbolic Cassini-Soldner starts p. 47; §3.2.4.1 Hotine Oblique Mercator starts p. 60; §3.2.4.2 Laborde follows on p. 64. — [IOGP 373-7-2 PDF](https://www.iogp.org/wp-content/uploads/2019/09/373-07-02.pdf)
- PROJ's test suite cites a later "March 2020" revision and an "October 2020" revision of 373-7-2 (comments at builtins.gie lines 8531, 8546, 8557). A revision newer than Sept 2019 therefore exists. I could not open it. — [PROJ test/gie/builtins.gie](https://github.com/OSGeo/PROJ/blob/master/test/gie/builtins.gie) (commit 4f4929049efe, 2026-12-04)

**Hotine Oblique Mercator, variant B (EPSG method 9815): worked example** (EPSG registry method page, which says its formulas are transcribed from GN7-2) — [EPSG method 9815](https://epsg.org/coord-operation-method_9815/index.html)
- CRS: Timbalai 1948 / R.S.O. Borneo (m)
- Ellipsoid: Everest 1830 (1967 Definition), a = 6377298.556 m, 1/f = 300.8017
- Latitude of projection centre = 4°00'00"N (0.069813170 rad)
- Longitude of projection centre = 115°00'00"E (2.007128640 rad)
- Azimuth of initial line αc = 53°18'56.9537" (0.930536611 rad)
- Angle from rectified to skew grid γc = 53°07'48.3685" (0.927295218 rad)
- Scale factor on initial line kc = 0.99984
- Easting at projection centre Ec = 590476.87 m; Northing at projection centre Nc = 442857.65 m
- Forward input: φ = 5°23'14.1129"N (0.094025313 rad), λ = 115°48'19.8196"E (2.021187362 rad)
- **Forward output: E = 679245.73 m, N = 596562.78 m**
- Reverse output: 5°23'14.113"N, 115°48'19.820"E
- Intermediate values as printed:
  - Constants: e = 0.081472981, e² = 0.006637847, B = 1.003303209, A = 6376278.686, t0 = 0.932946976, D = 1.002425787, D² = 1.004857458, F = 1.072121256, H = 1.000002991, γ0 = 0.927295218, λ0 = 1.914373469, uc = 738096.09, vc = 0.00
  - Forward: t = 0.910700729, Q = 1.098398182, S = 0.093990763, T = 1.004407419, V = 0.106961709, U = 0.010967247, v = -69702.787, u = 163238.163
  - Reverse: v' = -69702.787, u' = 901334.257, Q' = 1.011028053, S' = 0.010967907, T' = 1.000060146, V' = 0.141349378, U' = 0.093578324, t' = 0.910700729, χ = 0.093404829
  - Caveat: these intermediates came back through a summarising fetch tool. They are consistent with the inputs (for example, γc in radians matches 53.1301023611°), but check them against the GN7-2 PDF (p. 62-63 approx.) before using them as exact assertions.
- **Variant A example (EPSG method 9812):** the EPSG registry page for 9812 shows the *same* CRS, ellipsoid, centre, azimuth and γc, with **False easting = 0.00 m, False northing = 0.00 m**. It gives the same input and the same output, E = 679245.73 m and N = 596562.78 m. The tool reported no wording on the page about the differences between variants A and B. — [EPSG method 9812](https://epsg.org/coord-operation-method_9812/index.html)
  - My PROJ cross-check of variant A with FE = FN = 0 (`+proj=omerc +no_uoff`) and those parameters gives E = 679245.7335, N = 596562.7839. That agrees with the variant B result 679245.7282 / 596562.7775 to about 6 mm, so the two parameterisations are equivalent for this CRS to the printed precision. (These are my own computations with pyproj 3.8.0 / PROJ 9.8.1.)

**Secondary check: PROJ CLI test for RSO Borneo** — [PROJ test/cli/test_cs2cs_various.yaml, "Test RSO Borneo projection (re: ticket 62)"](https://github.com/OSGeo/PROJ/blob/master/test/cli/test_cs2cs_various.yaml)
- `+proj=omerc +a=6377298.556 +rf=300.8017 +lat_0=4 +lonc=115 +alpha=53d18'56.9537 +gamma=53d7'48.3685 +k_0=0.99984 +x_0=590476.87 +y_0=442857.65`
- Input 116d2'11.12630 E, 5d54'19.90183 N -> output **704570.40 653979.68**

**Cassini-Soldner (EPSG method 9806): worked example** — [EPSG method 9806](https://epsg.org/coord-operation-method_9806/index.html)
- CRS: Trinidad 1903 / Trinidad Grid. Ellipsoid: Clarke 1858, a = 20926348 ft = 31706587.88 links, b = 20855233 ft, 1/f = 294.97870, e² = 0.00676866
- Latitude of natural origin = 10°26'30"N (0.182241463 rad); Longitude of natural origin = 61°20'00"W (-1.07046861 rad)
- FE = 430000.00 links; FN = 325000.00 links
- Forward input: 10°00'00.00"N (0.17453293 rad), 62°00'00.00"W (-1.08210414 rad)
- Forward intermediates: A = -0.01145876, T = 0.03109120, C = 0.00662550, M = 5496860.24, ν = 31709831.92, M0 = 5739691.12
- **Forward output: E = 66644.94 links, N = 82536.22 links**
- Reverse intermediates: e1 = 0.00170207, D = -0.01145875, T1 = 0.03109544, M1 = 5497227.34, ν1 = 31709832.34, μ1 = 0.17367306, φ1 = 0.17454458, ρ1 = 31501122.40. Output: 10°00'00.000"N, 62°00'00.000"W.
- Same caveat about the summarising fetch tool applies to the intermediate values.
- PROJ gie version of the same example: `+proj=cass +lat_0=10.4416666666667 +lon_0=-61.3333333333333 +x_0=86501.46392052 +y_0=65379.0134283 +a=6378293.64520876 +b=6356617.98767984 +to_meter=0.201166195164`; input (-62, 10) -> **66644.94040882 82536.21873655**, tolerance 0.1 mm — [PROJ builtins.gie ~line 986](https://github.com/OSGeo/PROJ/blob/master/test/gie/builtins.gie)
- My own check: pyproj EPSG:30200 with (-62, 10) gives 66644.9404 / 82536.2187.

**Hyperbolic Cassini-Soldner (EPSG 9833)**, from the GN7-2 example as reproduced in PROJ (Fiji, Vanua Levu; not Malaysian): `+proj=cass +hyperbolic +a=6378306.376305601 +rf=293.466307 +lat_0=-16.25 +lon_0=179.33333333333333 +to_meter=20.1168 +x_0=251727.9155424 +y_0=334519.953768`; input 179.99433652777776, -16.841456527777776 -> **16015.28901692 13369.66005367** — [PROJ builtins.gie ~line 998](https://github.com/OSGeo/PROJ/blob/master/test/gie/builtins.gie)
- Which variant applies in Malaysia: every Malaysian Cassini CRS in EPSG v12.029 uses conversion method **9806 "Cassini-Soldner"**. That covers GDM2000 grids 3377-3385 and Kertau 1968 grids 4390-4398. None uses 9833. — proj.db EPSG v12.029 (see Q2)

### Inferences
- For mine-deck, implement HOM variant A (9812), which EPSG:3375, 3376, 3167 and 3168 use, and variant B (9815), which EPSG:29871 and 29873 use. The Timbalai example tests variant B. The same example with FE = FN = 0 tests variant A to about 1 cm. Use a 0.01 m tolerance against the printed 2-decimal values.
- Hyperbolic Cassini is not needed for Malaysia.

### Gaps
- I could not open the HOM and Cassini pages of the IOGP PDF (pp. 45-63). The values above come from the EPSG registry method pages, which say they reproduce GN7-2, read through a summarising tool. Mark the intermediate values as "verify against PDF". The final E/N values are independently confirmed by PROJ.
- I could not confirm the current IOGP revision number or date (PROJ comments mention March 2020 and October 2020).

---

## Q2. EPSG definitions for Malaysian CRSs (EPSG Dataset v12.029, 2025-10-02)

### Takeaway
All parameter sets are copied below from the EPSG dataset in PROJ 9.8.1's proj.db. There are two important traps. First, the GDM2000 RSO grids (3375, 3376) have slightly different azimuths and false easting from the old Kertau RSO / Timbalai RSO grids. Second, the GDM2000 Cassini codes run from **3377 to 3385 only**: 3386-3393 are Finnish, Caspian and Iraqi CRSs. The Pahang Grid is **EPSG:3379**.

### Cited Findings
Source for every item in this section: EPSG Dataset v12.029 via proj.db, from [pyproj 3.8.0 on PyPI](https://pypi.org/project/pyproj/3.8.0/). Equivalent online pages: [epsg.io/3377](https://epsg.io/3377), [epsg.io/3383](https://epsg.io/3383) and similar (these appeared in search results; I could not open epsg.io directly).

**Ellipsoids**
| EPSG | Name | a (m) | 1/f |
|---|---|---|---|
| 7019 | GRS 1980 | 6378137.0 | 298.257222101 |
| 7030 | WGS 84 | 6378137.0 | 298.257223563 |
| 7018 | Everest 1830 Modified | 6377304.063 | 300.8017 |
| 7056 | Everest 1830 (RSO 1969) | 6377295.664 | 300.8017 |
| 7016 | Everest 1830 (1967 Definition) | 6377298.556 | 300.8017 |

**Geographic CRSs and datums**
- EPSG:4742 GDM2000. Datum 6742 "Geodetic Datum of Malaysia 2000", ellipsoid 7019 GRS 1980, datum publication date 2003-08-01. Geocentric form EPSG:4920; 3D geographic EPSG:4921.
- EPSG:4245 **Kertau 1968**. Datum 6245 "Kertau 1968", ellipsoid 7018 Everest 1830 Modified, publication date 1968-01-01.
- EPSG:4751 **Kertau (RSO)**. Datum 6751, ellipsoid 7056 Everest 1830 (RSO 1969), publication date 1969-01-01.
- EPSG:4298 Timbalai 1948. Datum 6298, ellipsoid 7016 Everest 1830 (1967 Definition), publication date 1948-01-01.
- **Naming discrepancy:** EPSG has no CRS or datum named "Kertau 1948". The correct names are **"Kertau 1968"** (EPSG:4245 / datum 6245) and **"Kertau (RSO)"** (EPSG:4751, used by the RSO Malaya grids). The 1948 date belongs to the triangulation (MRT48, "Malayan Revised Triangulation 1948", per the JUPEM 2015 presentation in Q3) and to Timbalai 1948, which is Borneo. The app plan's "Kertau 1948" label is wrong.

**Projected CRSs: Hotine Oblique Mercator.** Angles are in unit 9110, packed DMS; decoded decimal degrees in brackets.
- **EPSG:3375 GDM2000 / Peninsula RSO.** Base CRS 4742; conversion 19895 "Peninsular RSO"; method **9812 HOM (variant A)**. Lat centre 4.0 (4°); lon centre 102.15 (102°15' = 102.25°); azimuth **323.013286728** (323°01'32.86728" = 323.025796466667°); angle rectified-to-skew 323.07483685 (323°07'48.3685" = 323.130102361111°); k = 0.99984; **FE = 804671.0 m**, FN = 0.0 m. Extent: West Malaysia, 1.13-7.81°N, 98.02-105.82°E.
- **EPSG:3376 GDM2000 / East Malaysia BRSO.** Conversion 19894 "Borneo RSO"; method **9812 (variant A)**. Lat centre 4.0; lon centre 115.0; azimuth **53.185691582** (53°18'56.91582" = 53.31580995°); γc 53.07483685 (53.130102361111°); k = 0.99984; FE = 0.0; FN = 0.0. Extent: East Malaysia, 0.85-7.67°N, 109.31-119.61°E.
- **EPSG:3168 Kertau (RSO) / RSO Malaya (m).** Base CRS 4751; conversion 19872; method 9812 (variant A). Lat centre 4.0; lon centre 102.15; azimuth **323.01328458** (323°01'32.8458" = 323.0257905°); γc 323.07483685; k = 0.99984; **FE = 804670.24 m**; FN = 0.0.
- **EPSG:3167 Kertau (RSO) / RSO Malaya (ch).** Same parameters as 3168, but FE = 40000.0 and FN = 0.0 in **unit 9301 (British chain, Sears 1922 truncated)**. EPSG:24571 "Kertau / R.S.O. Malaya (ch)" is **deprecated**.
- **EPSG:29873 Timbalai 1948 / RSO Borneo (m).** Conversion 19958; method **9815 HOM (variant B)**. Lat centre 4.0; lon centre 115.0; azimuth **53.18569537** (53°18'56.9537"); γc 53.07483685; k = 0.99984; Ec = 590476.87 m; Nc = 442857.65 m.
- EPSG:29871 Timbalai 1948 / RSO Borneo (ch). Same, with Ec = 29352.4763 and Nc = 22014.3572 in unit 9042 (British chain, Sears 1922). Also present: 29872 (ftSe) and 29874 RSO Sarawak LSD (m).

**Projected CRSs: GDM2000 state Cassini grids (method 9806 Cassini-Soldner, ellipsoid GRS80, FE/FN in metres)**
| EPSG | Name | Lat origin (9110) | = decimal ° | Lon origin (9110) | = decimal ° | FE (m) | FN (m) |
|---|---|---|---|---|---|---|---|
| 3377 | Johor Grid | 2.071804708 | 2.121679744444 | 103.254057045 | 103.427936236111 | -14810.562 | 8758.32 |
| 3378 | Sembilan and Melaka Grid | 2.405645149 | 2.682347636111 | 101.582965815 | 101.974905041667 | 3673.785 | -4240.573 |
| **3379** | **Pahang Grid** | **3.460979712** (3°46'09.79712") | 3.769388088889 | **102.220587634** (102°22'05.87634") | 102.368298983333 | **-7368.228** | **6485.858** |
| 3380 | Selangor Grid | 3.410473658 | 3.684649050000 | 101.232078849 | 101.389107913889 | -34836.161 | 56464.049 |
| 3381 | Terengganu Grid | 4.583462672 | 4.976285200000 | 103.041299225 | 103.070275625000 | 19594.245 | 3371.895 |
| 3382 | Pinang Grid | 5.251746315 | 5.421517541667 | 100.203975707 | 100.344376963889 | -23.414 | 62.283 |
| 3383 | Kedah and Perlis Grid | 5.575282177 | 5.964672713889 | 100.3810936 | 100.636371111111 | 0.0 | 0.0 |
| 3384 | Perak Grid | 4.513262688 | 4.859063022222 | 100.485547811 | 100.815410586111 | -1.769 | 133454.779 |
| 3385 | Kelantan Grid | 5.582115717 | 5.972543658333 | 102.174287001 | 102.295241669444 | 13227.851 | 8739.894 |
- EPSG:3379 extent: "Malaysia - West Malaysia - Pahang", 2.45-4.78°N, 101.33-103.67°E.
- EPSG 3386-3393 are **not** Malaysian: 3386 KKJ / Finland zone 0, 3387 KKJ / Finland zone 5, 3388 Pulkovo 1942 / Caspian Sea Mercator, 3389 and 3390 Pulkovo 3-degree GK zone 60, 3391-3393 Karbala 1979 / UTM 37N-39N.
- There are **no GDM2000 Cassini CRSs for Sabah or Sarawak** in EPSG.

**Projected CRSs: Kertau 1968 state Cassini grids (method 9806, ellipsoid Everest 1830 Modified)**
- EPSG:4390-4398 cover Johor, Sembilan & Melaka, Pahang, Selangor, Terengganu, Pinang, Kedah & Perlis, Perak Revised, and Kelantan. Also 24500 Singapore Grid and 24547/24548 UTM 47N/48N.
- EPSG:4392 Kertau 1968 / Pahang Grid: conversion 4116 "Pahang Cassini Grid"; lat origin 3.42395 (3°42'39.5" = 3.710972222222°); lon origin 102.261024 (102°26'10.24" = 102.436177777778°); FE = 0.0; FN = 0.0.
- EPSG:4390 Kertau 1968 / Johor Grid: lat origin 2.02333 (2°02'33.3"); lon origin 103.334593 (103°33'45.93"); FE = 0.0; FN = 0.0.

**Transformations involving these CRSs (all of them in v12.029)**
- EPSG:1158 "Kertau 1968 to WGS 84 (1)". Method 9603 Geocentric translations; tx = -11.0, ty = 851.0, tz = 5.0 m; accuracy 15.0 m; version "DMA-Mys Sgp"; remark: "Derived at 6 stations. Accuracy 10m, 8m and 6m in X, Y and Z axes."
- EPSG:15896 "Kertau (RSO) to Kertau 1968 (1)". Method 9603 with 0/0/0; accuracy 0.0. EPSG:8659 "Kertau (RSO) to WGS 84 (1)" is the concatenation of the two, accuracy 15.0 m.
- EPSG:10543 "GDM2000 to WGS 84 (1)". Method 9603 with 0/0/0; accuracy 1.0 m; remark: "Approximation at the +/- 1m level assuming that GDM2000 is equivalent to WGS 84 within the accuracy of the transformation."
- Timbalai 1948 to WGS 84:
  - (1) EPSG:1228: -679/669/-48, accuracy 19 m.
  - (2) EPSG:1592: -678/670/-48, accuracy 5 m, BSP.
  - (3) EPSG:1615: -726.282/703.611/-48.999, accuracy 100 m, flagged "CARE! Erroneous GPS data".
  - (4) EPSG:1852: method 9606 Position Vector; -533.4/669.2/-52.5 m, rx = 0, ry = 0, rz = 4.28″, ds = 9.4 ppm; accuracy 5 m.
  - (5) EPSG:5249: method 9607 Coordinate Frame; -689.5937/623.84046/-65.93566 m, rx = 0.02331, ry = -1.17094, rz = 0.80054″, ds = 5.88536 ppm; accuracy 1 m. Taken from Timbalai 1948 to GDBD2009 (Brunei), EPSG:5878.
  - (6) EPSG:6902: -679/667/-49, accuracy 6 m.
- **EPSG v12.029 has no Kertau 1968 to GDM2000 or Timbalai 1948 to GDM2000 transformation.** I searched helmert, grid, other and concatenated tables by CRS code and by name.

**Secondary test vectors I computed with PROJ 9.8.1 / pyproj 3.8.0 + EPSG v12.029** (not authoritative; usable as regression checks; input order lon, lat)
- EPSG:3375: (101.70, 3.15) -> E 411531.9609, N 348602.4518
- EPSG:3168: (101.70, 3.15) -> E 411564.3199, N 348576.1246
- EPSG:3376: (116.07, 5.98) -> E 708309.8545, N 662280.9108
- EPSG:3376: (115°48'19.8196", 5°23'14.1129") -> E 679301.7532, N 596607.5378. This is the GN7-2 point on the GRS80 ellipsoid with the 3376 azimuth.
- EPSG:29873: GN7-2 point -> E 679245.7282, N 596562.7775 (matches 679245.73 / 596562.78)
- EPSG:3379 Pahang: (102.30, 3.80) -> E -14954.6321, N 9871.1957
- EPSG:4392 Kertau Pahang: (102.30, 3.80) -> E -15124.1579, N 9845.0683
- PROJ strings exported by pyproj:
  - 3375: `+proj=omerc +no_uoff +lat_0=4 +lonc=102.25 +alpha=323.025796466667 +gamma=323.130102361111 +k=0.99984 +x_0=804671 +y_0=0 +ellps=GRS80`
  - 3379: `+proj=cass +lat_0=3.76938808888889 +lon_0=102.368298983333 +x_0=-7368.228 +y_0=6485.858 +ellps=GRS80`

### Inferences
- The decoded PROJ strings confirm the 9110 packed-DMS interpretation. Mine-deck needs a 9110 decoder. A common bug is treating 102.15 as 102.15° instead of 102.25°.
- GDM2000 RSO is not a simple re-datum of Kertau RSO. The azimuth differs (323°01'32.86728" vs 323°01'32.8458") and FE differs (804671 vs 804670.24 m). Tests must use the code-specific values.
- An EPSG-only datum path from Kertau to GDM2000 would go through WGS 84 (1158 + inverse 10543), with about 15 m accuracy. That is unsuitable for cadastral or mining-lease work, so JUPEM parameters are needed (Q3).

### Gaps
- I could not open the live epsg.org registry, so v12.029 (2025-10-02) is the latest version I verified. Later EPSG releases may add GDM2000 transformations or GDM2020 CRSs.
- I did not record EPSG remarks or source citations for the CRS records.
- I did not dump parameters for Kertau 1968 grids 4391 and 4393-4398, but the same query can do it (`/tmp/q.py`-style SQL on proj.db).

---

## Q3. JUPEM transformation parameters, circulars, and GDM2000 vs GDM2020 status

### Takeaway
I could not get primary JUPEM documents. jupem.gov.my and the UTM mirrors of the Pekeliling PDFs were blocked or returned nothing usable. **No JUPEM Kertau/Cassini to GDM2000 parameters or worked examples were verified**, so all such values are UNVERIFIED. GDM2000 was launched 26 Aug 2003 (ITRF2000, epoch 2000.0). A successor, GDM2020 aligned to ITRF2014, is described in secondary sources, but I could not confirm its official adoption status as of Dec 2026.

### Cited Findings
- JUPEM presentation "The Revision of Geocentric Datum of Malaysia 2000 (GDM2000)", Dr. Azhari bin Mohamed, 20th UNRCC-AP, Jeju, 5-9 Oct 2015:
  - Slide 8 gives the GDM2000 launch: **26 August 2003, GRS80, ITRF2000, epoch 1 Jan 2000**.
  - Slide 4 lists the older systems MRT48 (Malayan Revised Triangulation 1948) and BT68 (Borneo Triangulation 1968).
  - Slides 11-14 give co-seismic displacements (2004-2007 earthquakes): accumulated MyRTKnet displacement of 1.0-25.8 cm from 26 Dec 2004 to 30 Apr 2009.
  - Slide 15 says a roadmap for another revision was being prepared.
  - Source: [UNSD RCC-AP20 presentation](https://unstats.un.org/unsd/geoinfo/RCC/docs/rccap20/11_Presentation_Malaysia_Azhari%20bin%20Mohamed.pdf)
- A blog post by Shahabuddin Amerudin (UTM), dated 28 Apr 2022, titled "GDM2000, GDM2000 (Rev2006), GDM2000 (Rev2009), GDM2000 (Rev2016) and GDM2020", says GDM2020 "is fully aligned to ITRF2014" with velocity and post-seismic deformation modelling (semi-kinematic). The post gives no epoch and no adoption date. — [people.utm.my/shahabuddin/?p=5460](https://people.utm.my/shahabuddin/?p=5460)
- Academic background: "Semi-kinematic geodetic reference frame based on the ITRF2014 for Malaysia", Journal of Geodetic Science (Dec 2020). I found it by search title only; the DOAJ page failed to load. — [TU Delft repository record](https://repository.tudelft.nl/record/uuid:f18bbb60-1470-46ef-81ae-db6d63b2199d)
- Candidate primary circulars found by search but **not opened** (proxy 403, or the fetch returned the host blog page instead of the PDF):
  - [PEK 1 2009](https://people.utm.my/tlchoon/wp-content/uploads/sites/891/2015/09/PEK-1-2009.pdf)
  - [PEK 3 2009](https://people.utm.my/tlchoon/wp-content/uploads/sites/891/2015/09/PEK-3-2009.pdf)
  - [PKPUP 12/2021 Peraturan Ukur Geomatik 2021](https://people.utm.my/tlchoon/wp-content/uploads/sites/891/2022/10/pkpup-12_2021-peraturan-ukur-geomatik-2021.pdf)
  - [JUPEM2021.pdf](https://people.utm.my/shahabuddin/wp-content/uploads/sites/890/2022/04/JUPEM2021.pdf). The fetch returned only the blog homepage, which lists a 2 Aug 2025 post "Malaysian Coordinate Transformation & Projection" (a web calculator).
  - [FIG 2016 JUPEM paper](https://fig.net:443/resources/proceedings/2016/2016_10_AP_CDN/3.2_%20S_binRasidi_JUPEM.pdf)

### Inferences
- The GDM2000 Cassini origins in EPSG (3377-3385) are clearly JUPEM-derived (non-round FE/FN such as -7368.228 / 6485.858 for Pahang). That suggests JUPEM re-based the old Cassini grids onto GDM2000 so that old and new grid coordinates nearly coincide. This is an inference, not verified.
- Mining-lease boundaries in Malaysia are likely held in the state Cassini grid, in either old (Kertau/MRT) or GDM2000 form. Mine-deck should treat the old-to-GDM2000 datum shift as an external, configurable parameter set until JUPEM values are verified.

### Gaps
- **UNVERIFIED:** JUPEM 7-parameter (or other) transformation values for Kertau/MRT48 to GDM2000, Timbalai/BT68 to GDM2000, and old Cassini to GDM2000 Cassini, along with any worked examples. The likely sources are the PEK 1/2009 and PEK 3/2009 circulars and JUPEM's GDM2000 technical manual. Someone needs to obtain these PDFs manually.
- **UNVERIFIED:** whether GDM2020 is officially adopted and gazetted as of December 2026, its reference epoch, and whether EPSG has registered it. It is absent from EPSG v12.029 (2025-10-02).
- I found no information on JUPEM distortion grids.

---

## Q4. Independent implementation test vectors (PROJ)

### Takeaway
PROJ's `.gie` files contain **no Malaysian-specific omerc or cass tests**. The usable secondary vectors are the GN7-2 Cassini and hyperbolic-Cassini points in builtins.gie, plus the RSO Borneo cs2cs CLI test (ticket 62).

### Cited Findings
- I grepped test/gie and test/cli of PROJ master (commit 4f4929049efe, 2026-12-04) for timbalai, kertau, malays, 3375, 3376, 29873 and borneo. The only Malaysian hit is test_cs2cs_various.yaml, "Test RSO Borneo projection (re: ticket 62)": 116d2'11.12630 E, 5d54'19.90183 N -> 704570.40, 653979.68. Parameters are in Q1. — [PROJ test_cs2cs_various.yaml](https://github.com/OSGeo/PROJ/blob/master/test/cli/test_cs2cs_various.yaml)
- builtins.gie: Cassini GN7-2 (Trinidad) point -> 66644.94040882, 82536.21873655; hyperbolic Cassini point -> 16015.28901692, 13369.66005367. Both have 0.1 mm tolerance and roundtrip. — [PROJ builtins.gie](https://github.com/OSGeo/PROJ/blob/master/test/gie/builtins.gie)
- builtins.gie omerc tests (around lines 5440-5531) are generic: GRS80 two-point form, sphere, edge cases. None uses Malaysian parameters. — [PROJ builtins.gie](https://github.com/OSGeo/PROJ/blob/master/test/gie/builtins.gie)

### Inferences
- A practical test set for mine-deck:
  1. GN7-2 HOM-B (Timbalai): 679245.73 / 596562.78.
  2. The same point as HOM-A with FE = FN = 0.
  3. The PROJ ticket-62 point: 704570.40 / 653979.68.
  4. GN7-2 Cassini (Trinidad, links): 66644.94 / 82536.22.
  5. PROJ-derived regression points for 3375, 3376, 3379, 3168 and 4392 (Q2). Mark these as "PROJ 9.8.1 computed".
  6. Roundtrip tests for all of the above.

### Gaps
- PROJ has no authoritative Malaysian test vectors from JUPEM. A JUPEM worked example (from a Pekeliling) for RSO and Cassini on GDM2000 would be the best primary check, but I could not obtain one.
