# Onshore Exploration Workflow and Remote Sensing / Geophysical Methods for Gold and REE Discovery

Notes compiled 2026-12-06. Method: about 18 web searches and fetches. Several primary hosts (ga.gov.au, ncbi.nlm.nih.gov, farmonaut.com) **could not be fetched** from this session because of network allowlist limits, so some figures rest on search-result excerpts rather than full-text reads. Each bullet is labelled to show how far it can be trusted. In the Inferences sections, **[DK]** marks general domain knowledge from standard geophysics practice that was *not* checked against a source this session. The report writer should treat [DK] items as background and verify them before stating them as fact.

Marine and sonar methods are out of scope. In one sentence: sonar or acoustic methods work only through water and say nothing about mineral grades in onshore rock.

---

## Q1. What are the standard exploration stages, how long do they take, and what data is collected at each?

### Takeaway
Exploration runs as a funnel. Stages are ground selection and regional targeting, then target generation (reconnaissance), then target testing (drilling), then resource definition, then PEA or scoping study, then PFS, then FS, then permits. Each stage cuts the area and raises the confidence. Reserves can be declared only at PFS or FS. From discovery to production the average is about 16–18 years, with a range of 6–32 years. No geophysical or remote-sensing survey replaces drilling: drilling is the only way to measure grade.

### Cited Findings
- The four main exploration phases are ground selection, target generation or reconnaissance, and target testing or investigation. Target generation "selects prospective locations and narrows a broad search to areas most likely to host economic mineralization." (Search-excerpt summary.) — [GEUS MICA fact sheet](https://data.geus.dk/MICASheetsEditor/document/163b11a7-d944-494e-a21e-a8f81ce8b175)
- The Quebec government describes six phases: geoscientific surveys, exploration, deposit appraisal, construction, extraction, and reclamation. In that scheme the preliminary economic assessment (PEA) comes before the feasibility study and permits, and the feasibility study is the highest-confidence stage. — [Québec, Mineral development process](https://cdn-contenu.quebec.ca/cdn-contenu/ressources-naturelles/mines/Documents/FI_Mineral-development-process.pdf)
- A mineral reserve may be reported only after a pre-feasibility or feasibility study. A PFS decides whether some or all of the resources can be classed as reserves. — [Québec, Mineral development process](https://mrnf.gouv.qc.ca/wp-content/uploads/mineral-development-process.pdf)
- A PEA may include Inferred resources, with cautionary language, but it cannot declare reserves. This comes from a secondary source. — [Farmonaut guide (secondary)](https://farmonaut.com/mining/agricultural-feasibility-study-mining-sample-guide-2026)
- Proposed regulatory change: in June 2025 the Canadian Securities Administrators proposed replacing NI 43-101. The term "preliminary economic assessment" would give way to the CIM "scoping study" definition, and "exploration target" would replace "target for further exploration". I did not confirm whether the proposal had been adopted by late 2026. — [CSA Staff Notice, June 2025 (FCNB copy)](https://fcnb.ca/sites/default/files/2025-06/2025-06-12-CSAN-43-101-E.pdf); [NSSC copy](https://nssc.novascotia.ca/sites/default/files/docs/2025-06-12%20Staff%20Notice%20and%20Request%20for%20Comment%20-%20%28NI%2043-101%29.pdf)
- An S&P Global study of 127 precious- and base-metal mines found an average of **15.7 years** from discovery to commercial production, with a range of **6–32 years**. The mines started production between 2002 and 2023 and were discovered from 1980 onward. — [S&P Global](https://www.spglobal.com/marketintelligence/en/news-insights/research/discovery-to-production-averages-15-7-years-for-127-mines)
- Mines that started production in 2020–2023 or 2020–2024 averaged about **17.8 years**. A 2026 S&P update put the average at **16 years** across 232 operating and non-operating assets. — [S&P Global, ~18 yrs](https://www.spglobal.com/marketintelligence/en/news-insights/research/average-lead-time-almost-18-years-for-mines-started-in-2020-23); [S&P Global 2026](https://www.spglobal.com/market-intelligence/en/news-insights/research/2026/07/mine-permitting-delays-discovery-to-production-timeline)
- For gold mines the global figure is about 15.2 years. In the S&P 2024 study for the NMA, the US ranks second-longest for mine development time. — [S&P/NMA 2024 PDF](https://cdn.ihsmarkit.com/www/pdf/0724/SPGlobal_NMA_DevelopmentTimesUSinPerspective_June_2024.pdf); [Mining.com](https://www.mining.com/?p=1155725)
- In late 2026 S&P reported that major gold discoveries remain scarce even at record gold prices. I saw only the headline. — [S&P Global, Sep/Oct 2026](https://www.spglobal.com/market-intelligence/en/news-insights/research/2026/10/major-gold-discoveries-remain-scarce-despite-record-prices)

### Inferences
- **[DK] Typical data collected at each stage:**
  - **Regional/grassroots (about 1–3 years):** government open-file aeromagnetic, radiometric and gravity grids; geological maps; satellite multispectral data (ASTER, Landsat, Sentinel-2); DEMs; historic mine and occurrence databases; stream-sediment geochemistry. Used for area selection and tenure application.
  - **Target generation (about 1–2 years):** company-flown detailed airborne mag/rad at 50–200 m line spacing, airborne EM or gravity gradiometry, LiDAR DTM, hyperspectral, geological mapping, soil and rock-chip geochemistry, ground follow-up such as IP, ground gravity or MT. Output is a ranked list of targets.
  - **Target testing (about 1–3 years):** RC, aircore, auger and diamond drilling; downhole geophysics; assays. Discovery hole(s).
  - **Resource definition (about 2–5 years):** infill drilling on grids, QA/QC, density, metallurgical sampling, 3D geological and block models. Output is Inferred, then Indicated, then Measured resources.
  - **PEA/scoping → PFS → FS (about 3–7+ years combined, including permitting and environmental baseline):** geotechnical, hydrogeological and metallurgical testwork, mine plan, capex and opex. Output is reserves (PFS/FS only).
  - These stage durations are my estimates, not sourced. The sourced fact is the 6–32 year, about 16–18 year average total.
- The industry-wide discovery funnel is often quoted as roughly 1 in 1,000 prospects becoming a mine [DK, unverified]. Treat it as an order of magnitude only.
- For a software tool, every stage produces **georeferenced layers with very different confidence**. Survey grids are interpretive. Assays from drill core are the only "ground truth" of grade.

### Gaps
- No primary source found that gives typical durations *per stage*. Only the total lead time is sourced.
- Discovery-to-PEA timing and exploration spending per stage (for example S&P exploration budget splits by stage) were not retrieved.
- Whether the CSA's NI 43-101 replacement had been finalised by late 2026 is unconfirmed.

---

## Q2. Which deposit types matter for gold and REE, and what geophysical signature does each have?

### Takeaway
No method finds gold directly. Gold is rarely more than a few grams per tonne, about parts per million, so it has no measurable geophysical contrast. Geophysics maps the **host system**: structures, alteration, associated sulphides, magnetite or hematite, or intrusions. REE deposits are easier targets for direct detection because they are often associated with thorium (radiometrics), with magnetic or dense carbonatite intrusions, and with Nd-bearing minerals that show diagnostic VNIR absorption (hyperspectral).

### Cited Findings
- **IOCG (Olympic Dam, Cu-U-Au-Ag-REE):** The deposit coincides with a **17 mGal gravity anomaly caused by hematite-rich breccias**. The magnetic anomaly is broader and comes from several sources, including magnetite in the deposit and in the host granite. — [Olympic Dam geophysical case history, Exploration Geophysics (CSIRO)](https://publish.csiro.au/EG/EG987047); [ASEG Special Publication 12](https://publish.csiro.au/EX/ASEGSpec12_13)
- **Carlin-type gold:** These deposits are "characterized by microscopic gold in arsenic-rich pyrite", which is invisible gold. Carlin itself was found by systematic rock sampling and geological reasoning in 1961, not by geophysics. — [Wikipedia, Gold mining in Nevada](https://wikipedia.com/wiki/Gold_mining_in_Nevada); [Northern Miner archives](https://www.northernminer.com/news/from-the-archives-carlin-made-mining-majors/1003894663/)
- **Porphyry Cu-Au:** These deposits "typically lack a discrete conductivity response". ZTEM maps broad resistivity gradients, including resistive potassic alteration at Copaquire. — [ASEG 2012, ZTEM in porphyry Cu-Au exploration](https://publish.csiro.au/EX/ASEG2012ab329)
- **Disseminated sulphides (porphyry, Carlin, orogenic halos):** IP detects disseminated sulphides that EM can miss, and chargeability is the target parameter. — [Farmonaut IP guide (secondary)](https://farmonaut.com/?p=217354); [Yukon IP inversion report](https://yma.gov.yk.ca/yma/094898.pdf)
- **Carbonatite REE (Mount Weld):** Mount Weld appeared as a "pronounced circular magnetic anomaly" in a 1966 airborne magnetic survey flown to look for nickel. It sits under about 25 m of alluvial sediments. — [MRIWA 2024 presentation (Kinny)](https://mriwa.wa.gov.au/wp-content/uploads/2024/09/MRIWA2024_PeteKinny-pete-kinny.pdf); [Australian Mineral Deposits blog](https://australian-mineral-deposits.blogspot.com/2025/06/mount-weld-rare-earth-element-deposit.html)
- **Carbonatite REE (Mountain Pass):** The deposit was found in April 1949 by prospectors using a **Geiger counter** while looking for uranium. Thorium in the bastnäsite ore produced the radioactivity. — [USGS Professional Paper 261](https://pubs.usgs.gov/pp/0261/report.pdf); [USGS OF 1952-110](https://pubs.usgs.gov/of/1952/0110/report.pdf); [Science News](https://www.sciencenews.org/article/rare-earth-mining-renewable-energy-future)
- **Ion-adsorption clay REE (Brazil):** Explorers use radiometric peaks plus auger drilling. At Pelé South, diamond rigs drill beneath "the strongest radiometric peaks and TREO auger zones". — [Smallcaps, Brazilian Rare Earths](https://smallcaps.com.au/article/brazilian-rare-earths-confirms-high-grade-pele-south-rare-earths-discovery)
- **Stratiform sediment-hosted Cu (Kamoa-Kakula):** This is not gold or REE, but it is a key "under cover" example. Airborne magnetics defined a structural corridor, and soil geochemistry found subtle Cu anomalies over domes under Kalahari sand. — [Northern Miner](https://northernminer.com/news/lateral-thinking-pays-off-for-ivanhoe-at-kamoa/1003496103)

### Inferences
- **[DK] Signature summary by deposit type** (unverified this session; verify against USGS deposit models or SEG literature):
  - **Orogenic gold** (e.g., Fosterville, Kalgoorlie): magnetics maps shear zones, folds and magnetite-destructive alteration, often seen as mag lows along structures. IP or resistivity picks up sulphide and silica halos. Gravity maps the host greenstone. Radiometric K highs can mark sericite alteration. LiDAR and structural geology are important.
  - **Carlin-type:** gravity and magnetics map basement and structural architecture, including intrusions at depth. Resistivity and IP pick up silicification (jasperoid, resistive) and decalcification. ASTER and hyperspectral map jasperoid, clays and argillic alteration. Geochemistry (Au-As-Sb-Hg-Tl) is decisive.
  - **Epithermal (high- and low-sulphidation):** resistivity highs over silicified ledges and veins, conductive clay caps, magnetic lows from magnetite destruction. Hyperspectral and ASTER detect alunite, kaolinite, dickite, pyrophyllite (HS) and illite, smectite, adularia proxies (LS).
  - **Porphyry Cu-Au:** a magnetic high from the potassic core (magnetite) with a magnetite-destructive phyllic halo, an IP chargeability shell from the pyrite halo, ZTEM and MT resistivity contrasts, a K radiometric high, and ASTER/SWIR zoning of sericite, kaolinite and alunite.
  - **IOCG:** coincident gravity highs (hematite or magnetite) and magnetic highs, the Olympic Dam model. Can be found under hundreds of metres of cover.
  - **Placer gold:** paleochannels under cover. Mapped with LiDAR (terraces), GPR (shallow), resistivity and passive seismic for bedrock depth, and AEM for paleochannels. Gold itself is invisible to all of these.
  - **Carbonatite REE:** a circular magnetic high (or low if remanent), a gravity high, a strong eTh radiometric anomaly, and Nd absorption in hyperspectral data where exposed.
  - **Alkaline intrusion REE** (e.g., Nechalacho, Kvanefjeld): radiometric Th/U highs, magnetic ring structures.
  - **Ion-adsorption clays:** radiometric Th highs over weathered granites; the regolith profile is mapped by auger drilling and AEM or resistivity. The REE are adsorbed on clay, so there is no mineral-specific geophysical signature.
  - **Heavy mineral sands and monazite placers:** radiometric Th highs (monazite), magnetics (ilmenite and magnetite), LiDAR for strandlines.
- The pattern is that **REE are more "directly detectable" than gold**. Thorium co-occurs in monazite, bastnäsite and carbonatites, and Nd has VNIR absorption bands. Gold has no remote signature at all.

### Gaps
- Bayan Obo, Lynas (beyond Mount Weld), Fosterville and Côté discovery histories were not retrieved this session. Search returned nothing on Fosterville's Swan Zone or Côté.
- USGS deposit-model geophysical signature tables were not fetched.

---

## Q3. Is airborne LiDAR used in mineral exploration, and can it detect ore directly?

### Takeaway
Yes, LiDAR is widely used, but **only as a surface-topography tool**. It produces a bare-earth DTM, often at 0.5 m resolution, after filtering vegetation returns. Geologists use it to map lineaments, faults, vein traces, regolith landforms, placer terraces and historic shafts, pits and adits under forest canopy. **LiDAR cannot see below the ground surface, and it cannot detect gold, REE or any ore mineral.** Laser pulses reflect off vegetation and the ground surface. They do not penetrate soil or rock. Any claim that LiDAR "pinpoints gold" is a misconception: it finds *surface clues*, such as structures and old workings, that geologists then test by sampling and drilling.

### Cited Findings
- In a British Columbia gold district, airborne LiDAR revealed surface lineaments that aerial photography and satellite imagery had missed under dense cover. A high pulse rate ensures returns get through gaps in vegetation. Geologists use the lineaments to pick targets "since many gold deposits are associated with geological structures". This is a vendor case study. — [Leica Geosystems, "Going for gold with LiDAR"](https://leica-geosystems.com/case-studies/mining/going-for-gold-with-lidar)
- At Gold Springs (Nevada/Utah), a bare-earth LiDAR model allowed detailed structural interpretation and vein-trace outlines, and identified "all historic shafts, adits and even small isolated pits". — [LiDAR Magazine, "Lidar finds gold"](https://lidarmag.com/wp-content/uploads/PDF/LiDARMagazine_Mangold-LidarFindsGold_Vol5No6.pdf)
- Vertex Minerals' 2022 LiDAR over Hargraves and Hill End (NSW) produced a **50 cm ground DTM**. Mapped historic workings helped define the extent of mineralisation and gave targets for field follow-up before drill prioritisation. — [MarketScreener / Vertex ASX release](https://ca.marketscreener.com/quote/stock/VERTEX-MINERALS-LIMITED-129052303/news/Vertex-Minerals-Limited-Announces-LIDAR-Survey-Provides-Enhanced-Targeting-Data-42768926)
- Resources Victoria used LiDAR to identify **more than 75,000 previously unrecorded mining features** in the Golden Plains region. — [Resources Victoria, "Shedding light on historic mining"](https://resources.vic.gov.au/about-us/news/shedding-light-on-historic-mining)
- The USGS Mineral Resources External Research Program funded a study of LiDAR in historic mining districts in Oregon and Utah. Only the existence of the study was confirmed; findings were not read. — [Jewell, USGS MRERP report](https://webarchive.library.unt.edu/web/20130215215826/http:/minerals.usgs.gov/mrerp/reports/Jewell-G11AP20050rev.pdf)
- Where ground points are sparse under canopy, small features should be treated as unproven. This is a secondary source. — [Farmonaut (secondary)](https://farmonaut.com/?p=294290)

### Inferences
- **[DK]** LiDAR products: classified point clouds (LAS/LAZ), DTM/DSM rasters (GeoTIFF), hillshades and slope maps. Typical point densities are about 2–20+ points/m² for exploration work. Near-infrared lasers (about 1064 nm) do not penetrate soil. Bathymetric green lasers penetrate only clear water and are irrelevant onshore.
- **[DK]** Exploration uses of LiDAR: structural mapping, regolith-landform mapping to guide where soil sampling works, drainage for stream-sediment planning, placer terraces and paleochannels (surface expression only), historic workings (often the best pointer to known mineralised trends), and survey planning (EM/mag terrain clearance, drill-pad access).
- **The correct mental model for a software builder:** LiDAR is a *context layer* that improves interpretation of other data. It is never an ore detector. Sensing anything below the surface takes geophysics (physical-property contrasts at depth) or drilling.

### Gaps
- No independent peer-reviewed quantification of LiDAR's contribution to a gold discovery was found. Evidence is mostly vendor case studies.
- LiDAR acquisition costs per km² were not retrieved.

---

## Q4. What can multispectral and hyperspectral imaging (ASTER, Landsat, Sentinel-2, WorldView-3, EnMAP, PRISMA, HyMap, AVIRIS) do for alteration and REE mapping, and where are its limits?

### Takeaway
Spectral imaging maps **surface minerals only**, in roughly the top millimetres to tens of micrometres of exposed rock or soil. Multispectral sensors such as ASTER, which has 6 SWIR bands, map broad alteration classes such as Al-OH clays, sericite, alunite, carbonate and iron oxides. Hyperspectral sensors such as EnMAP, PRISMA and AVIRIS can resolve the narrow **Nd³⁺ absorption features near 580, 740–745, 800 and 865–880 nm**. That makes REE one of the few commodities spectrometers can partly detect "directly", but only in high-grade, exposed, vegetation-free outcrop. Gold is never detected spectrally. Only its alteration halo is.

### Cited Findings
- Nd is identified by absorption features at about **580, 740, 800 and 865 nm**. Some papers give 580, 745, 800 and 880 nm. — [Remote Sensing 2026, Bayan Obo (MDPI)](https://mdpi-res.com/d_attachment/remotesensing/remotesensing-18-01110/article_deploy/remotesensing-18-01110.pdf); [GFZ publication](https://gfzpublic.gfz-potsdam.de/pubman/item/item_5027885_1/component/file_5027937/5027885.pdf)
- In carbonatite samples, the most reliable correlations with Nd content come from the **~744 and ~802 nm** features. These are visible at about **1,000 ppm Nd**. Under laboratory conditions, absorption depth and area correlate positively with whole-rock Nd. — [Neave et al. 2016, "On the feasibility of imaging carbonatite-hosted REE deposits using remote sensing", Economic Geology (Cambridge repository)](https://www.repository.cam.ac.uk/handle/1810/253219)
- The same study found that AVIRIS and EnMAP have the spectral resolution to detect Nd features, "especially in high-grade samples". — [Cambridge repository](https://www.repository.cam.ac.uk/handle/1810/253219?show=full); [NERC NORA](https://nora.nerc.ac.uk/id/eprint/511454)
- Host mineralogy shifts the absorption positions by about **10 nm** in the VNIR and changes their intensity. — [GFZ publication](https://gfzpublic.gfz-potsdam.de/pubman/item/item_5027885_1/component/file_5027937/5027885.pdf)
- A 2024 Scientific Reports study used **EnMAP satellite data at 30 m resolution** at Mountain Pass, California, to map Nd via its ~740 and ~800 nm features. I could not fetch the full text, so validation numbers were not extracted. — [Scientific Reports 2024 (DOAJ)](https://doaj.org/article/6c309291940a4701a4624bd2490a1700); [PMC11377752](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11377752/)
- In outcrop-scale hyperspectral REE mapping with a HySpex camera, **iron oxides decrease the applicability** of Nd detection. — [Boesche et al. 2015, Remote Sensing (DOAJ)](https://doaj.org/article/1567d78ab67d45e3964ad36a3a6030ca); [FAO AGRIS record](https://agris.fao.org/search/en/records/6474ad5df2e6fe92b362a723)

### Inferences
- **[DK] Sensor reference** (verify specs before publishing):
  - ASTER: 3 VNIR bands at 15 m, 6 SWIR bands at 30 m, 5 TIR bands at 90 m. The SWIR detector failed in 2008, so SWIR data are archive-only from 2000–2008.
  - Landsat 8/9 OLI: 30 m, 2 SWIR bands. Useful for iron oxide and clay *ratios* only.
  - Sentinel-2 MSI: 10–20 m, 13 bands, 2 SWIR bands. Free. Iron oxides and broad clay.
  - WorldView-3: 8 SWIR bands at about 3.7 m (commercially resampled to 7.5 m). Best commercial multispectral sensor for alteration.
  - EnMAP (2022–) and PRISMA (2019–): about 230–240 bands across 420–2450 nm at 30 m. Free or for research.
  - Airborne HyMap and AVIRIS / AVIRIS-NG: about 126–425 bands at 1–20 m depending on altitude.
- **[DK] Alteration features:** Al-OH at about 2200 nm (sericite/muscovite/illite, kaolinite doublet about 2165/2205, alunite about 2165/1760). Mg-OH and carbonate at about 2300–2350 nm. Fe³⁺ oxides (hematite, goethite, jarosite) at about 480–900 nm. Silica (jasperoid) is detected in thermal IR (8–12 µm, ASTER TIR).
- **Limits** (all from physics, consistent with the cited findings):
  1. Surface only. No depth penetration.
  2. Vegetation, lichen, soil and transported cover mask the rock signal. Practical use needs well-exposed, arid terrain.
  3. 30 m pixels mix many materials, so a small, high-grade outcrop is diluted.
  4. The Nd threshold of about 1,000 ppm in lab spectra means only ore-grade REE is detectable, and only where exposed.
  5. Ion-adsorption clay REE are not spectrally active in a useful way, because the REE are adsorbed on kaolinite and halloysite rather than in Nd-bearing minerals [DK].
  6. Atmosphere and illumination corrections are needed.
- **Outputs:** reflectance cubes (ENVI .hdr/.img, HDF5 for EnMAP and PRISMA, GeoTIFF), band-ratio and mineral-index maps, spectral-angle or matched-filter classification maps.

### Gaps
- Full text of the EnMAP Mountain Pass study was not obtained, so accuracy and false-positive figures are missing.
- No review paper with a full sensor-capability table was fetched.
- Costs for commercial WorldView-3 SWIR tasking and airborne HyMap per km² were not retrieved.

---

## Q5. What does each airborne and ground geophysical method measure, how deep does it see, what does it cost and what does it output?

### Takeaway
Each method measures a **physical property contrast** and never "gold" or "REE" as such. Magnetics measures magnetic susceptibility and remanence. Gravity measures density. EM, MT and resistivity measure electrical conductivity. IP measures chargeability. Radiometrics measures K, Th and U gamma rays from **only the top few centimetres** of the ground. Seismic measures acoustic impedance and is rarely used in hard rock because of cost and complex geology.

Depth of investigation ranges from centimetres (radiometrics) to hundreds of metres (TEM, IP) to kilometres (ZTEM, MT, gravity, magnetics), with resolution degrading as depth increases. Sourced costs are scarce and mostly old. Airborne mag/rad is the cheapest per line-km, helicopter EM costs several times more, and ground IP is roughly an order of magnitude more expensive again.

### Cited Findings

**Magnetics**
- Mount Weld's carbonatite showed as a circular aeromagnetic anomaly in a 1966 survey flown for nickel. Drilling in 1969 confirmed the carbonatite, which lies under about 25 m of alluvium. — [MRIWA 2024](https://mriwa.wa.gov.au/wp-content/uploads/2024/09/MRIWA2024_PeteKinny-pete-kinny.pdf); [Mount Weld blog](https://australian-mineral-deposits.blogspot.com/2025/06/mount-weld-rare-earth-element-deposit.html)
- Discovery and confirmation dates conflict across sources: 1966 or 1967 discovery, 1969 drilling. An AI-generated podcast says 1967 and is the least reliable. — [Audioscrape podcast summary](https://www.audioscrape.com/podcast/australian-mines-and-mineral-deposits/episode/mount-weld-rare-earth-element-deposit-western-australia-9626)
- Kamoa: Ivanplats' "pioneering, high-resolution airborne magnetic survey" defined a NE–SW structural corridor in which soil geochemistry later found Cu anomalies. Discovery drilling came in mid-2008 and the discovery was announced on 1 April 2009. — [Northern Miner](https://northernminer.com/news/lateral-thinking-pays-off-for-ivanhoe-at-kamoa/1003496103); [Ivanhoe news release](https://www.ivanhoemines.com/?p=2082)

**Gravity and gravity gradiometry**
- Olympic Dam was found in 1975 by Western Mining Corporation, by drilling **coincident magnetic and gravity highs** chosen with a conceptual geological model. RDD1 was drilled in June–July 1975. Detailed ground gravity in December 1975 showed a **20 mGal** anomaly, compared with 8 mGal in regional data. — [SARIG catalogue](https://catalog.sarig.sa.gov.au/document/mesac24890); [OSTI](https://www.osti.gov/biblio/6913044)
- Economic confirmation came in November 1976, when RD10 cored **170 m at 2.12% Cu and 0.06% U₃O₈** after eight marginal holes. This shows how many holes even a "geophysics discovery" needed. — [SARIG](https://catalog.sarig.sa.gov.au/document/rb7900149)
- Cover thickness over Olympic Dam is reported as about 260 m in a 2003 paper and about 330 m in a 1987 paper. — [CSIRO Exploration Geophysics](https://publish.csiro.au/EG/EG987047)
- FALCON airborne gravity gradiometer: at the Kauring test site the vertical gravity gradient error was **±5.6 Eö**, and terrain-correction error was under 2 Eö at 60 m clearance. 1 Eötvös = 10⁻⁹ s⁻². Flying height and system noise set the fundamental resolution limit. — [ASEG 2013, Kauring](https://publish.csiro.au/ex/ASEG2013ab300); [BHP FALCON abstract](https://www.bhp.com/-/media/bhp/documents/investors/reports/2001/mining2001abstractfalcon8november0.pdf)
- Airborne gradiometer systems have "come of age" for targets within about 2 km of the surface. — [SGL / Fairhead et al.](https://www.sgl.com/technicalpapers/Fairhead%20et%20al%20Advances%20in%20Airborne%20Gravity%20and%20Magnetics.pdf)

**Radiometrics (gamma-ray spectrometry)**
- Measured radioactivity comes from **the top few centimetres of the ground**, so the method has limited ability to see into the subsurface. — [Geoscience Australia eCat metadata](https://ecat.ga.gov.au/geonetwork/eng/api/records/5fe536aa-d5d4-4c4b-907f-525be99bf019)
- Gamma-ray spectrometry estimates K, eTh and eU at the surface from low-flying aircraft. It can detect deposits directly and maps lithology and soil changes. Australia's AWAGS-levelled national grids are at **100 m** resolution. — [GA radiometrics page](https://www.ga.gov.au/scientific-topics/disciplines/geophysics/radiometrics); [data.gov.au national collection](https://data.gov.au/data/dataset/c2096fe0-f557-4ef8-af15-01476f1f2b7d); [AWAGS paper](https://www.publish.csiro.au/EG/EG09025)
- Mountain Pass was found with a Geiger counter in 1949 because thorium in the REE ore was radioactive. This is the classic "Th as REE pathfinder" case. — [USGS PP 261](https://pubs.usgs.gov/pp/0261/report.pdf); [Science News](https://www.sciencenews.org/article/rare-earth-mining-renewable-energy-future)
- Brazilian ionic-clay explorers drill beneath "the strongest radiometric peaks". — [Smallcaps](https://smallcaps.com.au/article/brazilian-rare-earths-confirms-high-grade-pele-south-rare-earths-discovery)

**Electromagnetics (VTEM, HeliTEM, ZTEM)**
- ZTEM measures natural (AFMAG) EM fields in the **25–720 Hz** range, whose source is global thunderstorm activity. It is useful for porphyry systems that lack a discrete conductor. — [ASEG 2012](https://publish.csiro.au/EX/ASEG2012ab329)
- Depth of ZTEM:
  - One study found the ZTEM model lacked resolution **below about 1 km**.
  - A thesis recommends ground MT follow-up for targets **deeper than about 2 km**.
  - At Nuqrah, ZTEM defined a down-dip extension **below 750 m** that time-domain EM did not resolve as well.

  — [University of Alberta thesis (ERA)](https://era.library.ualberta.ca/items/7a47555c-b88f-4ae7-9ebf-fac405d0d3da/download/22d1ee40-e4b1-4443-a2f8-c35ab7565551); [ASEG 2013](https://publish.csiro.au/ex/ASEG2013AB182)
- VTEM and MegaTEM are "traditional inductive source EM systems", in contrast to ZTEM's natural-source fields. — [ASEG 2013 (Witherly & Sattel)](https://www.publish.csiro.au/EX/ASEG2013ab290)

**Induced polarization and resistivity**
- IP detects disseminated sulphides that EM can miss. 2D inversion yields chargeability and resistivity sections along each line. — [Yukon assessment report](https://yma.gov.yk.ca/yma/094898.pdf); [Farmonaut IP guide (secondary)](https://farmonaut.com/?p=217354)
- Rule of thumb from US EPA guidance (cited by a secondary source): depth is about **30% of the current-electrode separation for Wenner and about 25% for dipole-dipole** in uniform ground. — [Farmonaut IP guide (secondary)](https://farmonaut.com/?p=217354)
- A Malaysian gold ERI/IP study with pole-dipole arrays reached a maximum depth of **150 m on a 400 m line**. — [Data in Brief, PMC6362863](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC6362863/)
- In a Western Australian Cu-Au project, dipole-dipole and pole-dipole IP were used as cost-effective ways to rank 16 targets. Gradient-array IP was cost-effective for one structural corridor. — [ASEG 2018](https://www.publish.csiro.au/EX/ASEG2018abM3_4F)

**Seismic**
- Seismic is standard in oil, gas and coal but has rarely been applied in minerals because of interpretation problems and cost. Orebodies have limited lateral extent, steep boundaries and complex shapes. They lie in high-velocity rock and give small reflection signatures. — [Malehmir et al. / ProQuest intro](https://proquest.com/docview/2311990188/9FDAF7BD8EA0411CPQ/3); [BGU, "Seismic reflection for hardrock mineral exploration"](https://cris.bgu.ac.il/en/publications/seismic-reflection-for-hardrock-mineral-exploration-lessons-from-/)
- Heterogeneous regolith degrades seismic data. Cost is especially steep for shallow targets and falls relative to value as target depth increases. — [Urosevic, UNCOVER active seismic (AAS)](https://www.science.org.au/files/userfiles/support/reports-and-plans/2012/uncover/geophysics/6-Active_Seismic_Urosevic-lowres.pdf)

**Costs (sparse, mostly historical; flagged)**
- Two British Columbia assessment reports, cited secondarily, give about **75 per line-km for airborne magnetics (2017)** and **125 per line-km for magnetics plus EM (2006)**, with mobilisation extra. The currency, probably CAD, is not stated. — [Farmonaut airborne guide (secondary, citing BC ARIS)](https://farmonaut.com/mining/airborne-geophysical-survey-helicopter-fixed-wing-drone-companies)
- A 2004 BC Fugro helicopter mag-EM survey of **217 line-km cost about $69,000, roughly $318/line-km**. The source is an OCR'd report with possible errors, and the exact report URL was not confirmed. — [BC ARIS reports](https://apps.nrs.gov.bc.ca/pub/aris/Report/27918.pdf/); [USGS OF 2011-1240 Fugro appendix](https://pubs.usgs.gov/of/2011/1240/downloads/REPORT/Appendix_1/FugroReport.pdf)
- The Tanzania Geological Survey price list sells **VTEM raw data at 20,000 per line-km** and mag/rad/gravity data at **2,500 per line-km**. These are data-purchase prices, not acquisition costs, and the currency is unstated (likely TZS). — [GST Tanzania](https://www.gst.go.tz/uploads/documents/sw-1781528068-GHARAMA%20ZA%20JIOFIZIKIA.pdf)
- Ground IP cost about **C$2,000–9,750 per line-km** across three historic BC assessment filings of unstated years. Treat this as a rough historical benchmark. — [Farmonaut IP guide (secondary)](https://farmonaut.com/?p=217354)
- No clean current (2025–2026) contractor rate for helicopter VTEM or HeliTEM was found. Costs depend on mobilisation, line spacing and contractor. — Search outcome (no source)

### Inferences
- **[DK] Method reference table** (physical property, depth, resolution, output). All [DK] unless cross-referenced above. Verify before publishing.

| Method | Property measured | What it actually detects (gold / REE) | Typical depth of investigation | Typical resolution / spacing | Output formats |
|---|---|---|---|---|---|
| Airborne magnetics | Magnetic susceptibility, remanence (nT) | Gold: faults, shears, magnetite-destructive alteration, intrusions, BIF. REE: carbonatite and alkaline intrusion ring/plug anomalies | Surface to several km. Resolution falls with depth: source width must be comparable to or larger than its depth to be resolved | 50–400 m line spacing; ~30–80 m terrain clearance (fixed wing), lower for heli/drone; ~10 Hz sampling, i.e. a few metres along line | Geosoft .gdb/.grd, XYZ ASCII line data, ERMapper .ers, GeoTIFF grids (TMI, RTP, 1VD, analytic signal); 3D susceptibility inversions |
| Radiometrics | K-40 (1.46 MeV), Bi-214 for eU (1.76 MeV), Tl-208 for eTh (2.61 MeV) gamma rays | Gold: K alteration (sericite, adularia) at surface. REE: Th (monazite, bastnäsite, carbonatite, heavy mineral sands, weathered REE granites) | **Top few cm (GA) to ~30–50 cm** in common texts; water, cover and vegetation biomass attenuate | Flown with magnetics; same line spacing | K%, eTh ppm, eU ppm grids, ternary RGB images |
| Ground gravity | Density (mGal) | Gold: host lithology, basins, intrusions. IOCG: hematite/magnetite bodies. REE: dense carbonatites | 100s of m to km; inherent non-uniqueness | Stations at 50 m–several km | Bouguer and residual grids; station CSV |
| Airborne gravity gradiometry (FALCON, HeliFALCON) | Gravity gradient tensor (Eö) | As ground gravity, with better short-wavelength resolution from the air | Best within ~2 km of surface (sourced above) | ~100–200 m line spacing; ±5–6 Eö noise (sourced above) | GDD, gD grids; full tensor |
| Time-domain helicopter EM (VTEM, HeliTEM, SkyTEM) | Conductivity (dB/dt decays) | Gold: rarely the gold itself. Maps graphitic shears, massive sulphides, conductive cover and paleochannels. REE: regolith and clay thickness | Typically ~200–500 m, highly dependent on cover conductivity; conductive overburden reduces depth | 100–200 m lines; ~30–40 m loop clearance | Decay channels in XYZ/GDB; conductivity-depth images (CDI); 1D/3D inversions |
| ZTEM (natural-field AFMAG) | Resistivity contrast (tipper) | Porphyry and epithermal alteration systems, large structures | ~1–2 km (sourced: resolution loss below ~1 km in one study; MT recommended beyond ~2 km) | 200–500 m lines | Tipper In-Phase/Quadrature grids; 2D/3D resistivity inversions |
| IP / resistivity (ground) | Chargeability (mV/V, ms), resistivity (Ω·m) | Gold: disseminated sulphides (pyrite, arsenopyrite) around ore, silicification (resistive). **Cannot distinguish auriferous from barren pyrite** | ~25–30% of array length; typically 100–500 m; distributed 3D IP deeper | Electrode spacing 25–100 m | Pseudosections, 2D/3D inversion models (UBC/VOXI) |
| Magnetotellurics (MT/AMT) | Resistivity from natural EM fields | Deep crustal architecture, large alteration systems, cover thickness | 100s of m to 10s of km | Stations 100 m–km | EDI files; 2D/3D resistivity models |
| Seismic reflection | Acoustic impedance | Rarely ore. Used for deep structure, cover thickness, mine planning (sourced limitations above) | km | 10s of m | SEG-Y |
| Passive seismic (HVSR) | Resonant frequency to cover depth | Depth to bedrock for placer or paleochannels | 10s–100s of m | Stations | Point depth estimates |
| GPR | Dielectric contrasts | Very shallow stratigraphy, placer gravel–bedrock interface in resistive ground | **Typically < 10–30 m; only a few m in clay or conductive ground** | cm–dm | Radargrams (DZT, RD3 formats) |
| Muon tomography | Bulk density along muon paths | Density anomalies (massive sulphides) from underground or borehole detectors | 10s–~1,000 m but needs detectors **below** the target | 10s of m | 3D density models. Emerging and niche; vendors include Ideon Technologies [DK, unverified] |

- **[DK] Cost ballpark** (unsourced; flag as indicative only):
  - Fixed-wing mag/rad: roughly USD 5–15/line-km for large regional surveys, higher for small blocks or drone surveys.
  - Helicopter TEM: roughly USD 100–300+/line-km. The 2004 BC figure of about $318/line-km is consistent with this.
  - Gravity gradiometry: roughly USD 50–150/line-km.
  - Ground gravity: roughly USD 30–100+ per station.
  - Ground IP: thousands of dollars per line-km. The sourced C$2,000–9,750 range is consistent.
  - MT: roughly USD 1,000–3,000+ per station.
  - Mobilisation is a large fixed cost for any airborne job.
- **What these methods cannot do (the key correction for the user):**
  1. **No method images gold.** Gold at 1–10 g/t (1–10 ppm) gives no density, magnetic, electrical or spectral contrast. Even a "spectacular" 30 g/t is 0.003% of the rock. Geophysics finds the *system* (structures, alteration, sulphides), and most anomalies drilled are barren. Olympic Dam took about 9 holes, Kamoa needed soil geochemistry, and Carlin was found by rock sampling.
  2. **Non-uniqueness.** Potential-field data (mag, gravity) have infinitely many source geometries that fit the same data. Inversions need geological constraints.
  3. **Resolution falls with depth.** A body much smaller than its depth is invisible.
  4. **Conductive cover** (saline clays, regolith) limits EM, IP and GPR penetration.
  5. **Radiometrics sees only the top few cm.** Transported cover hides bedrock signatures completely.
  6. **Anomaly ≠ ore.** Graphite and barren pyrite produce the same EM and IP responses as ore sulphides. Magnetite occurs in many barren rocks.
- **For a data platform:** the common interchange formats are Geosoft GDB/GRD, ASEG-GDF2, XYZ ASCII, GeoTIFF, LAS/LAZ (LiDAR), SEG-Y (seismic), EDI (MT), ENVI or HDF5 (hyperspectral), plus drillhole collar, survey and assay tables in CSV.

### Gaps
- No current (2025–2026) contractor-published per-line-km prices were obtained for VTEM, HeliTEM, FALCON or mag/rad. Contractors (Xcalibur, CGG, Geotech, New Resolution, SGL) do not publish rates publicly, and fetches to several domains were blocked.
- No sourced depth-of-investigation figure for VTEM or HeliTEM. The 200–500 m figure is [DK].
- A numeric radiometric penetration depth (e.g., IAEA-TECDOC-1363's figure of about 30 cm for 90% of the signal) was not confirmed. GA says only "top few centimetres".
- MT costs, GPR depth, ground gravity cost per station and muon tomography case studies were not retrieved with sources.
- No sourced cost for LiDAR or hyperspectral acquisition per km².

---

## Q6. Which case studies show a method being decisive, including recent REE discoveries?

### Takeaway
Geophysics or radiometrics was decisive in the targeting step at Olympic Dam (coincident gravity and magnetics under about 300 m of cover), Mount Weld (aeromagnetic circular anomaly) and Mountain Pass (radioactivity). Even then, drilling and assays confirmed every discovery. Carlin was found by rock geochemistry and geological insight. Kamoa used aeromagnetics for structure plus soil geochemistry. Recent Brazilian ionic-clay REE discoveries rely on radiometrics plus cheap auger drilling, because the REE sit in the shallow weathered profile.

### Cited Findings
- **Olympic Dam (1975, WMC):** coincident gravity, magnetic and tectonic targets from a conceptual model. Confirmed by RD10 in November 1976 (170 m at 2.12% Cu). Holds Cu-U-Au-Ag-REE. — [SARIG](https://catalog.sarig.sa.gov.au/document/rb7900149); [ASEG Spec. Pub. 12](https://publish.csiro.au/EX/ASEGSpec12_13); [Stuart Shelf interpretation](https://www.publish.csiro.au/eg/EG980115)
- **Mount Weld (1966 aeromagnetics, 1969 drilling):** found incidentally in a nickel-focused survey. Initially targeted for Nb, U and phosphate. REE interest began in 1988, according to a lower-reliability source. Lynas now mines it. — [MRIWA 2024](https://mriwa.wa.gov.au/wp-content/uploads/2024/09/MRIWA2024_PeteKinny-pete-kinny.pdf); [Wikipedia, Mount Weld mine](https://en.wikipedia.org/wiki/Mount_Weld_mine)
- **Mountain Pass (23 April 1949):** found with a Geiger counter. Bastnäsite was identified spectroscopically. Molycorp (Molybdenum Corp. of America) bought the claims around 1950. — [USGS PP 261](https://pubs.usgs.gov/pp/0261/report.pdf); [GSA 2024 abstract](https://gsa.confex.com/gsa/2024CD/webprogram/Paper399343.html)
- **Mountain Pass (2024 remote sensing):** EnMAP mapped Nd at 30 m, a proof of concept over a *known* deposit rather than a discovery. — [Scientific Reports 2024](https://doaj.org/article/6c309291940a4701a4624bd2490a1700)
- **Carlin (1961, Newmont):** John Livermore built on Ralph Roberts' 1960 report on windows in the Roberts Mountains thrust. Systematic rock sampling found anomalous gold, claims were staked in October 1961, drilling followed in 1962, and the first gold pour was in May 1965. The trend is about 50 miles × 5 miles and holds more than 20 major deposits. — [Northern Miner archives](https://www.northernminer.com/news/from-the-archives-carlin-made-mining-majors/1003894663/); [Nevada Mining Association](https://nevadamining.org/?p=561488); [OneMine](https://onemine.org/documents/carlin-nevada-the-exploration-and-discovery-of-the-carlin-gold-deposit)
- **Kamoa-Kakula (2008):** airborne magnetics corridor, then soil and stream-sediment geochemistry (2006 programme), then RC and diamond drilling at Kamoa Centrale. The discovery won the Thayer Lindsley award. — [Northern Miner](https://northernminer.com/news/lateral-thinking-pays-off-for-ivanhoe-at-kamoa/1003496103); [Mining.com](https://www.mining.com/web/on-an-african-dog-and-pony-show-with-mining-mogul-robert-friedland/)
- **Brazil ionic clays:**
  - Brazil holds the world's **2nd-largest REE reserves (15.2%)**. Its 2025 output came from the **Serra Verde** ionic clay deposit at Minaçu, Goiás. — [ANM Brazilian Mineral Summary 2026](https://www.gov.br/anm/en/brazilian-mineral-summary-2026/rare-earths.pdf)
  - Meteoric's Caldeira project: more than 13,000 m of auger drilling across six prospects, to a maximum depth of 20 m. Auger drilling cannot test the full depth of the weathering profile. — [ASX release (Dec 2022)](https://announcements.asx.com.au/asxpdf/20221216/pdf/45jwjl4rcqkv69.pdf)
  - Viridis' Colossus: an ionic clay body up to 20 m thick averaging **2,938 ppm TREO** at Fazenda. — [Smallcaps, Viridis](https://smallcaps.com.au/article/viridis-mining-and-minerals-major-ionic-clay-discovery-colossus-project)
  - Brazilian Rare Earths' Pelé South: discovery led by radiometrics, with diamond drilling beneath radiometric peaks. — [Smallcaps](https://smallcaps.com.au/article/brazilian-rare-earths-confirms-high-grade-pele-south-rare-earths-discovery)
  - Caveat: at Jequié, observations point to physical concentration of monazite rather than true ion adsorption. Company claims are preliminary. — [Australian Mines, Jequié](https://australianmines.com.au/projects/jequie)

### Inferences
- **Pattern:** the "decisive" geophysical role is almost always **target selection under cover**. Discovery itself is always drilling and assays. A software product should present geophysics as *prospectivity and probability layers*, not ore locations.
- **[DK, unverified this session]** Other cases worth verifying:
  - **Bayan Obo:** found in 1927 as an iron deposit, with REE recognised later.
  - **Fosterville:** the high-grade Swan Zone was discovered around 2016 by deep drilling below existing workings, not by surface geophysics.
  - **Côté Gold (IAMGOLD/Trelawney):** a low-grade bulk-tonnage deposit whose 2010-era discovery involved drilling in a historically explored district. IP has been cited.
  - **Western Australian REE:** Yangibana, Browns Range, and the 2023 Brockman/Wa1 Minerals **Luni carbonatite (West Arunta)**, found by drilling magnetic and gravity anomalies under cover.

### Gaps
- Bayan Obo, Fosterville, Côté and West Arunta (WA1 Luni) discovery histories could not be retrieved and sourced within this session's tool budget.
- No independent (non-company) verification of Brazilian ionic clay discovery claims.

