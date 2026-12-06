# Drone, Airborne and Satellite Sensing for Mineral Exploration Under Dense Tropical Canopy (Malaysia focus)

Research date: 6 Dec 2026. Scope: drones (UAVs), crewed aircraft and satellites over 30-60 m+ tropical rainforest canopy. Earlier reports in `/home/user/subsurface-workbench/reports/` cover general airborne methods; these notes focus on drones and canopy-specific limits.

How sourced this is: about 18 web searches and fetches. Two primary pages could not be opened because the session's network blocks their hosts: the Sentinel Drones French Guiana LiDAR post and the EGU24-15904 abstract page (meetingorganizer.copernicus.org). For both, details come from search-result summaries only. A lot of the drone pricing and performance material comes from vendors and is marked as such. Anything without a source is in "Gaps" or flagged as an unverified inference.

---

## 1. UAV LiDAR under tropical canopy: ground penetration, DTM quality, sensors, uses

### Takeaway
LiDAR is the one airborne method that can map the bare ground under rainforest, and it does so by finding gaps in the canopy. Ground-point density, not range or terrain, is the main control on DTM accuracy in dense tropical forest. Under multi-layer dipterocarp canopy, only a small fraction of pulses reach the ground (no reliable % found for UAV systems). Several things limit drone LiDAR: canopy over 70 m, incised terrain that needs good terrain-following, dark wet ground that absorbs pulses, and short drone endurance. A 2024 French Guiana gold-mining study used a helicopter-mounted RIEGL VUX-1LR because the drones it tested were not yet good enough. Photogrammetry (structure-from-motion) cannot produce a usable bare-earth DTM under closed canopy.

### Cited Findings
- **Ground-point density drives DTM accuracy.** A study of dense forest in complex tropical terrain found that "the accuracy of the lidar-derived ground elevations was more strongly influenced by sampling point density than either the ranging distance or complexity of the terrain." It recommends at least **4 pts/m²** (total pulse density) for dense forest in complex terrain — [Leitold et al., Carbon Balance & Management 2015](https://cbmjournal.biomedcentral.com/articles/10.1186/s13021-015-0013-x); [PMC copy](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC4320300/)
- **Malaysian tropical forest DTM study.** Areas of dense canopy had fewer LiDAR ground points, which "will probably produce an error to the DTM". The study assessed DTM accuracy against slope and canopy cover classes — [Accuracy assessment of LiDAR-derived DTM with different slope and canopy cover in tropical forest region, ISPRS Annals II-2/W2, 2015](https://isprs-annals.copernicus.org/articles/II-2-W2/183/2015/isprsannals-II-2-W2-183-2015.pdf); related University of Twente MSc thesis supervised with a Malaysian co-advisor: [Berhanu thesis](https://essay.utwente.nl/fileshare/file/83622/berhanu.pdf)
- **French Guiana gold mining (helicopter LiDAR, 2024).** Dewez et al. mapped gold mines under rainforest at Dorlin, central French Guiana, with a **RIEGL VUX-1LR on a helicopter**. They name three challenges: trees "some exceed 70 m in height"; incised topography that "requires performant terrain following capabilities"; and "dark and wet ground surface largely absorbs lidar pulses requiring powerful sources". The tested UAVs "did not yet meet all of the flying autonomy, terrain-following capability, lidar range and on-board decision systems" — [EGU24-15904 abstract](https://meetingorganizer.copernicus.org/EGU24/EGU24-15904.html) (taken from the search summary; the page itself could not be fetched)
- **Drone LiDAR in dense forest, French Guiana (vendor claim).** A DJI Matrice 400 carrying a **Zenmuse L3** surveyed 96 ha of dense forest and reported **11 ground points per m² beneath the canopy**. This is the vendor's own figure, not peer-reviewed — [Sentinel Drones post](https://www.sentinel-drones.com/en/post/lidar-survey-of-dense-forest-in-french-guiana-ground-beneath-the-canopy/) (title and summary only; fetch blocked)
- **Scan angle under dense canopy (Paracou, French Guiana).** A test of two UAV laser-scanning systems found that "off-nadir scanning angles up to 20° were found to result in similar occlusions, suggesting a practical FOV of 40° in the investigated dense forest". Multi-return capability helps — ["Peering through the thicket", GFZ repository](https://gfzpublic.gfz.de/rest/items/item_5013987_3/component/file_5014014/content)
- **Paracou with a YellowScan UAV scanner.** "The particular challenge was the high foliage density of the forest itself, which limited the ease of ground identification" — [GIM International, Airborne Lidar in Rainforest](https://gim-international.com/content/article/airborne-lidar-in-rainforest)
- **Photogrammetry (SfM) fails under canopy.** UAV image point clouds "can capture only a fraction of the ground points over a dense forest cover". In a Sumatran study, SfM's failure to detect ground points "leads to an overestimation of the DTM" despite higher point densities — [Mapping canopy heights in dense tropical forests using low-cost UAV photogrammetry (ResearchGate)](https://www.researchgate.net/publication/354702834_Mapping_Canopy_Heights_in_Dense_Tropical_Forests_Using_Low-Cost_UAV-Derived_Photogrammetric_Point_Clouds_and_Machine_Learning_Approaches). In Guyana, UAV canopy models overestimated canopy height in gaps and missed small gaps; those flights were at 50-70 m AGL — [PMC5829181](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5829181/)
- **Sensors (DJI).**
  - The Zenmuse L2 records up to 5 returns; the L3 records up to 16. A Ferntech/Interpine comparison found that "in areas of moderate to dense vegetation, the L2 sensor demonstrated limitations in its ability to consistently penetrate the canopy" — [Ferntech L2 vs L3](https://www.ferntech.co.nz/blog/Analysis-of-LiDAR-DJI-L2-vs-L3-LiDAR-Sensors); [Interpine](https://interpine.nz/analysis-of-lidar-dji-l2-vs-l3-lidar-sensors/)
  - A Sphere Drones test reported that the L2's five returns reached down to ground level in vegetation — [Sphere Drones](https://www.spheredrones.com.au/resources/blog/dji-zenmuse-l2-l1-comparison-workflow-data); see also [Heliguy, vegetation penetration with L2](https://www.heliguy.com/blogs/posts/vegetation-penetration-and-dem-dji-zenmuse-l2/)
  - L3 payload price: about **US$17,400** (third-party, 2025-26) — [The Drone U](https://www.thedroneu.com/blog/best-drone-lidar-dji-l3/). L2 launch-price article: [DroneDJ, Oct 2023](https://dronedj.com/2023/10/10/dji-zenmuse-l2-lidar-price/) (figure not extracted)
- **Sensors (RIEGL).** RIEGL does not publish an MSRP for the VUX-120-23. No public price was found for the miniVUX either — [search results incl. ISPRS Annals X-G-2025](https://isprs-annals.copernicus.org/articles/X-G-2025/871/2025/isprs-annals-X-G-2025-871-2025.pdf)
- **Malaysian forestry LiDAR.**
  - FRIM airborne LiDAR over about 12,000 ha of dipterocarp forest in Terengganu showed LiDAR can estimate above-ground biomass — [Airborne LiDAR for AGB in dipterocarp forests of Malaysia](https://www.researchgate.net/publication/295814209_AIRBORNE_LIDAR_FOR_ESTIMATING_ABOVEGROUND_BIOMASS_IN_DIPTEROCARP_FORESTS_OF_MALAYSIA); [tree height and crown mapping from LiDAR in Malaysia](https://www.researchgate.net/publication/339433692_HIGH_RESOLUTION_TREE_HEIGHT_AND_CROWN_MAPPING_FROM_LIDAR_IN_MALAYSIA_PRELIMINARY_RESULTS)
  - Helicopter LiDAR + RGB over Sepilok and Danum Valley, Sabah, Feb 2020 (open dataset) — [CEDA catalogue](https://catalogue.ceda.ac.uk/uuid/dd4d20c8626f4b9d99bc14358b1b50fe/)
- **Malaysian commercial drone LiDAR.** Local firms advertise drone LiDAR for landslide-prone terrain, citing Kundasang, Sabah (marketing) — [Geotechnica Malaysia](https://geotechnica.com.my/services/lidar/lidar-drone/)
- **Illegal gold-mining monitoring.** In French Guiana, illegal gold-mining deforestation is mainly tracked by satellite. "Dense forests and remote regions make traditional surveillance from the ground or from the air not only difficult, but often impossible" — [Space Climate Observatory / TropiSCO](https://www.spaceclimateobservatory.org/quantifying-illegal-deforestation-french-guiana-tropiscos-invaluable-help)

### Inferences
- Based on Leitold (density drives accuracy) and Dewez (tall trees, wet ground, terrain-following): for Malaysian hill dipterocarp forest, a drone LiDAR DTM good enough for structural lineaments, shear-zone topographic expression, old alluvial/lode workings and illegal-mining pits needs high pulse density. That means low altitude, slow speed, overlapping cross-lines, and a long-range multi-return sensor (L3, RIEGL miniVUX/VUX class rather than L2/Livox). Expect sparse ground coverage under the densest primary forest and better results in logged or secondary forest.
- The Paracou finding (a practical 40° FOV) means narrower swaths and more flight lines than over open ground, which raises cost per km².
- Helicopter or fixed-wing crewed LiDAR remains the realistic tool for district-scale (100s-1000s km²) coverage of incised Malaysian terrain. Drones suit prospect-scale (1-20 km²) follow-up.

### Gaps
- No peer-reviewed figure was found for the **percentage of UAV LiDAR pulses reaching the ground** in SE Asian primary rainforest. Commonly cited figures in the industry (a few % or less) are **unverified** here.
- No published SE Asian (Malaysia, Indonesia, PNG, Philippines) **drone LiDAR mineral-exploration case study** was found. No Malaysian LiDAR archaeology study was found either (search returned none).
- miniVUX, VUX and Livox prices were not found. Indicative pricing would need vendor quotes.
- No vertical RMSE figures for UAV LiDAR DTMs under tropical canopy were extracted. The Malaysian ISPRS 2015 paper has numbers, but they were not retrieved.

---

## 2. UAV magnetometry: platforms, sensor height over canopy, payloads, costs, tropical case studies, gold/REE use

### Takeaway
Drone magnetometry is mature and commercially offered. Under rainforest the key limit is that the drone (and towed sensor) must clear the canopy plus a safety margin, so the sensor sits about 40-90 m above ground instead of 5-30 m. That loses much of the high-resolution advantage over helicopters. Vendor survey rates run about US$150-600 per line-km. No peer-reviewed tropical-rainforest drone-mag case study (Malaysia, Indonesia, PNG, Ghana) was found.

### Cited Findings
- **Flight heights.** Vendors quote 5-30 m AGL. One says it "routinely achieves average AGL heights of 15-30 m". A REE-focused provider describes terrain-following at 15-30 m **above the canopy** — [SPH Engineering](https://www.sphengineering.com/applications/drone-magnetic-survey-mineral-exploration); [Arkman Dynamics](https://www.arkmandynamics.com/magnetometer-survey.html); [EEX Geo](https://eexgeo.com/services/drone-geophysical-surveys); [SkyMineral](https://skymineral.com/knowledge/how_are_drone_magnetic_surveys_transforming_rare_earth_exploration_today.php); [SkyMineral flight-height guidelines](https://skymineral.com/knowledge/what_are_the_recommended_flight_height_guidelines_for_drone-mounted_magnetometer_surveys.php) (all vendor sources)
- **Line spacing.** 5-40 m; 10 m or tighter for target definition; canopy height is built into flight planning — [EEX Geo](https://eexgeo.com/services/drone-geophysical-surveys)
- **Rough, vegetated terrain** needs "careful flight planning based on a high-resolution surface model" (Germany/Switzerland study) — [Drones / MDPI 2021](https://www2.mdpi.com/2504-446X/5/4/151)
- **Gold example (Abitibi, Canada).** A hexacopter with a caesium-vapour magnetometer covered 5 km². The total magnetic intensity map showed the banded-iron-formation framework, and showed that gold zones follow steep faults rather than magnetic highs — [Pure Appl. Geophys. 2021](https://link.springer.com/10.1007/s00024-021-02664-8)
- **Gold, Guinea (West Africa, industry article).** Drone mag was used because the quartz veins are non-magnetic but sit in slightly more magnetic host rock — [AOPA 2020, Unmanned aerial prospecting](https://aopa.org/news-and-media/all-news/2020/october/26/unmanned-aerial-prospecting)
- **Mine-site drone mag** — [Drones 2025, 9(1):24](https://www.mdpi.com/2504-446X/9/1/24)
- **Fixed-wing / VTOL.** The SuMag VTOL fixed-wing with a suspended magnetometer was modelled at about US$500/day operating cost, covering **5.9 km² per flight versus 60 km² for a crewed fixed-wing** — [Saeedi et al., IROS 2025](https://discovery.ucl.ac.uk/id/eprint/10218083/1/Saeedi_IROS_2025.pdf); [arXiv 2402.11797](https://arxiv.org/pdf/2402.11797)
- **Payload: Geometrics MagArrow II.**
  - About 1.2 kg, self-contained (GPS, storage, Wi-Fi)
  - 1,000 Hz sampling (about 1 cm samples at 10 m/s)
  - Noise 0.005 nT/√Hz typical, 0.01 nT/√Hz guaranteed (export-restricted SX version 0.02)
  - Suspended 2-3 m below the drone; no dead zones
  - Sources: [Geometrics spec sheet (Jul 2023)](https://www.geometrics.com/wp-content/uploads/2023/08/MagArrow_II_UAS_SpecSheet_07212023.pdf); [Geometrics product page](https://www.geometrics.com/product/magarrow/)
- **Other payloads.** SENSYS MagDrone and GEM Systems drone mags exist, but their specs were not retrieved this session (see Gaps). A review of UAV magnetics covers platforms and sensors — [Drones review: UAVs for magnetic surveys](https://pdfs.semanticscholar.org/0fc0/1c1ac5668a1bc03014cc880ddb3707eb5933.pdf)
- **Drone mag price.** Vendors quote US$150-600/line-km, with most junior work at US$200-400 — [SkyMineral 2026 pricing](https://skymineral.com/knowledge/how_much_does_a_drone_magnetometer_survey_cost_per_km_in_2026.php); [SkyMineral REE pricing](https://skymineral.com/knowledge/what_is_the_current_drone_magnetic_survey_pricing_for_2026_and_how_does_it_impact_rare_earth_mineral_exploration.php); [Farmonaut](https://farmonaut.com/mining/airborne-geophysical-survey-helicopter-fixed-wing-drone-companies) (vendor/marketing; Farmonaut's tables contradict themselves, see Section 6)
- **Where crewed aircraft still win.** "Steep, forested, or restricted airspace sites still favor manned platforms" — [Farmonaut](https://farmonaut.com/mining/airborne-geophysical-survey-helicopter-fixed-wing-drone-companies) (secondary)

### Inferences
- **The canopy penalty.**
  - If canopy is 40-60 m and a vendor's 15-30 m canopy clearance is added, the drone flies at 55-90 m AGL. A suspended sensor 2-3 m below sits about 50-85 m above ground. That is comparable to or higher than a helicopter bird, which typically flies around 30-60 m AGL over open ground (helicopter height figure is unverified here).
  - Magnetic anomaly amplitude from a near-surface source falls steeply with distance, and resolution scales with sensor-to-source distance. So over tall rainforest, drone mag's resolution edge over helicopter mag is largely lost.
  - Its remaining advantages are low mobilisation cost, tight line spacing, and flexible small-area coverage.
- **Gold.** The Abitibi result (gold on faults, not on magnetic highs) carries over to orogenic gold in Malaysia's Central Gold Belt (Bentong-Raub suture, Penjom, Selinsing, Raub). Mag maps structure and magnetite-destructive alteration lows. This is an inference: no Malaysian drone-mag paper was found.
- **REE.** For granite-hosted ion-adsorption clay REE (e.g., Main Range and Eastern Belt granites in Peninsular Malaysia), mag mainly maps granite contacts and intrusive phases, plus deeply weathered regolith that may be magnetically muted. Radiometrics (Section 3) is more diagnostic but is hurt more by canopy and moisture.
- **Fixed-wing VTOL vs multirotor.** Fixed-wing gives about 10x the coverage per flight (SuMag numbers) but needs a higher, constant altitude. Multirotors are better for terrain-following in steep, incised jungle valleys but have short endurance.

### Gaps
- No peer-reviewed drone-mag **tropical rainforest** case study (Malaysia, Indonesia, PNG, Philippines, Guyana, Brazil, Ghana) was found in this session.
- SENSYS MagDrone R3/R4 and GEM Systems GSMP-35U specs and prices were not retrieved. Prices of drone + MagArrow systems were not retrieved.
- No quantitative study of resolution loss at 50-90 m drone sensor height over canopy was found.

---

## 3. UAV gamma-ray spectrometry (radiometrics): payloads, sensitivity vs height, vegetation/moisture attenuation, REE relevance

### Takeaway
Gamma-ray counts fall off quickly with height, and the lateral footprint grows to about 2x flight height. Drone radiometrics is designed for 5-30 m AGL, ideally about 15 m. Over 40-60 m rainforest the detector would sit well above that range, with fewer counts and a footprint 100 m or more across. Biomass and wet soils absorb further. Drone radiometrics under tall canopy is therefore marginal. It works best over clearings, logged or plantation land (oil palm, rubber) and along rivers and roads, where it can still map Th/U/K contrasts in granites relevant to ion-adsorption REE.

### Cited Findings
- **Height range.** Air attenuation within 0-40 m elevation is flagged as a key issue. Most drone surveys fly at 5-30 m, and higher flights mean fewer counts and lower accuracy — [Guidelines for Drone Geophysics: Radiometric UAV-borne guidelines](https://www.researchgate.net/publication/384836990_The_Guidelines_for_Drone_Geophysics_Radiometric_UAV-Borne_Guidelines); [JBUAS drone gamma page](https://jbuas.co.uk/drone-gamma-ray-spectroscopy/)
- **Lateral resolution** is "limited to the order of magnitude of the flight altitude". A rule of thumb puts the ground spot radius at about 2x elevation — [Footprint and height corrections for UAV-borne gamma-ray spectrometry](https://www.researchgate.net/publication/349345105_Footprint_and_height_corrections_for_UAV-borne_gamma-ray_spectrometry_studies); [JBUAS](https://jbuas.co.uk/drone-gamma-ray-spectroscopy/)
- **Vegetation.** "Vegetation layer and ground roughness … introduce the additional attenuation of the gamma radiation". One study over sparse scrub ignored biomass attenuation for that reason — [Unmanned Aerial Geophysical Remote Sensing: A Survey](https://www.researchgate.net/publication/385563768_Unmanned_Aerial_Geophysical_Remote_Sensing_A_Survey); [Remote Sensing 2022, 14(9):2147, UAV gamma at Central Asian uranium legacy sites](https://www.mdpi.com/2072-4292/14/9/2147)
- **Optimal height (RS-125).** A study with the small RS-125 spectrometer found about **15 m** ideal and said vegetation height must be considered — [Ground-based gamma-ray spectrometer on drone: suitability and height attenuation](https://www.researchgate.net/publication/386446487_Ground-Based_Gamma-Ray_Spectrometer_Application_on_Drone-Borne_Suitability_and_Height_Attenuation)
- **Compensating for lost counts.** Use a larger detector or fly slower — [Optimizing gamma-ray spectrometers for UAV-borne surveys](https://www.researchgate.net/publication/354022116_Optimizing_gamma-ray_spectrometers_for_UAV-borne_surveys_with_geophysical_applications)
- **Newest methods (2026).** Motion sensitivity and terrain correction for UAV gamma — [Nainwal et al., Geophysical Prospecting 2026](https://onlinelibrary.wiley.com/doi/full/10.1111/1365-2478.70232)

### Inferences
- **Footprint over canopy.** At 60-80 m above ground (canopy plus clearance), the 2x rule gives a footprint radius of about 120-160 m, and counts drop sharply. Small-crystal drone detectors (a few hundred cm³ CsI/NaI) would give noisy Th/U channels. This calculation applies the sourced 2x rule; the numbers are not measured.
- **Moisture.** Tropical soil moisture and dense biomass add attenuation. In general radiometric practice, every 10% increase in soil moisture lowers gamma flux by roughly 10% (**unverified**, not sourced this session).
- **REE use.** Even so, Th (and eTh/K ratios) can broadly separate granite phases and weathered profiles. Where canopy is broken (oil palm, rubber estates, logged areas common in Peninsular Malaysia) or along rivers, drone radiometrics remains useful. Over intact primary forest, crewed fixed-wing radiometric data with large crystals (e.g., national/state geological survey datasets), or ground/handheld spectrometry along traverses, may give better signal.
- **Alteration.** K enrichment (sericite/adularia) around epithermal/orogenic gold is mappable only where the detector is close to bare or thinly vegetated ground.

### Gaps
- Medusa, RadEye and Georadis D230A specs (crystal volume, sensitivity) were not retrieved.
- No study was found that quantifies gamma attenuation through **tropical rainforest biomass** specifically.
- No drone radiometric survey for ionic-clay REE in Malaysia, China or Myanmar was found.

---

## 4. UAV EM and other new payloads (status 2024-2026)

### Takeaway
Fully airborne drone EM is still "developing". The working systems are **semi-airborne**: a ground transmitter (grounded wire or loop) with a drone-carried or towed receiver/magnetometer (DESMEX, SATEM, LSATEM). Western Australia is funding a drone-deployed TEM project (2025-2027). Semi-airborne systems need ground crews to lay transmitter wire, which is a big logistical cost in jungle. Drone EM is not yet a practical replacement for helicopter TEM in rainforest.

### Cited Findings
- **Status.** An MDPI review classifies fully airborne UAV EM as developing, with capability system-dependent — [UAV Applications in Geophysical Exploration: A Review, Drones 2025/26](https://www.mdpi.com/2504-446x/10/10/753)
- **SATEM.** A drone-towed TEM receiver paired with a grounded-wire source, built for complex high-relief terrain — [Journal of Applied Geophysics 2025, vol. 241, 105848](https://www.sciencedirect.com/science/article/abs/pii/S0926985125002290)
- **LSATEM (East Tianshan, Xinjiang).** A loop-source semi-airborne TEM on a rotor UAV, used for concealed Cu-Ni deposits. The authors report good depth and cost-effectiveness — [Ore Geology Reviews 2025](https://www.sciencedirect.com/science/article/pii/S0169136825004135)
- **DESMEX (Namibia, deep sulfides).** Semi-airborne EM with UAV-towed magnetometers. A 2026 workshop summary notes that UAV-adapted systems reach shallower depths than helicopter-towed ones — [Geophysics 90(3) WA261, 2025](https://pubs.geoscienceworld.org/seg/geophysics/article/90/3/WA261/653824/Semi-airborne-electromagnetic-exploration-of-deep); [9th International AEM Workshop 2026](https://www.earthdoc.org/docserver/fulltext/2214-4609/2026/9th-international-airborne-electromagnetics-workshop/8.pdf?expires=1792756387&id=id&accname=guest&checksum=27DE41E21C7C0619EBECFF809A3E3B94)
- **Loupe Geophysics drone TEM (MRIWA, WA, 2025-2027).** Adapts a backpack TEM for drones. A cost advantage over helicopter TEM is a project aim, not yet shown — [MRIWA project page](https://www.mriwa.wa.gov.au/research-projects/project-portfolio/drone-deployed-transient-electromagnetic-tem-system-for-exploration-and-mining-applications/)
- **Other experimental sensing.** UAV-mounted radar has been trialled for through-canopy soil moisture (GreenScatter, 2026 preprint) — [arXiv 2604.09363](https://arxiv.org/pdf/2604.09363)

### Inferences
- Semi-airborne EM needs kilometre-long grounded transmitter wires and electrodes laid by ground crews. In Malaysian jungle that means cut lines, which removes much of the "no ground access" benefit. It also suits deep massive sulfides more than gold/REE targets in deep saprolite.
- Drone EM also has to fly above canopy, and EM sensitivity falls with height, as with mag and radiometrics.
- VLF drone payloads exist in vendor catalogues. No current evidence was gathered (see Gaps).

### Gaps
- Drone VLF-EM payload status and tropical use were not researched (no evidence collected).
- No drone EM case study in tropical rainforest was found.

---

## 5. Satellite: L-band SAR (ALOS-2, NISAR), InSAR, Sentinel-1, optical/hyperspectral and geobotany, GEDI, free data

### Takeaway
L-band SAR (about 24 cm wavelength) partly penetrates canopy and is the best free/low-cost satellite tool for regional structural (lineament) mapping under Malaysian rainforest. It has been demonstrated with PALSAR/PALSAR-2 in Kelantan and in Bau, Sarawak. NISAR launched 30 Jul 2025. Global L-band products became public from 20 Jul 2026 (provisional), with validated products from acquisitions after 21 Oct 2026, via ASF DAAC. Optical and hyperspectral imagery see only the canopy. Geobotanical/biogeochemical stress indices (e.g., VIGS) have shown anomalies over metal-rich soils in tropical forest, but species diversity often masks them. Cloud cover limits optical acquisitions in the tropics.

### Cited Findings
- **NISAR launch and phases.** Launched 30 Jul 2025; went through commissioning into the science phase — [NASA Earthdata news](https://www.earthdata.nasa.gov/news/nisar-l-band-data-released-expanding-record-surface-changes); [eoPortal](https://www.eoportal.org/satellite-missions/nisar)
- **NISAR data release dates.**
  - Jan 23, 2026: 25 beta sample products
  - Jul 20, 2026: global L-band *provisional* products released, covering observations from Jun 17, 2026
  - *Validated* collections cover acquisitions from Oct 21, 2026
  - Global L-band data is free via ASF DAAC; S-band and Indian regional data via ISRO Bhoonidhi
  - Sources: [NASA Earthdata: NISAR L-band data now publicly available](https://www.earthdata.nasa.gov/data/alerts-outages/nisar-l-band-data-now-publicly-available); [ASF NISAR Data User Guide](https://nisar-docs.asf.alaska.edu/availability-overview/)
- **Canopy penetration.** L-band's longer wavelength penetrates further through vegetation than C-band (Sentinel-1) and captures information from beneath the canopy — [CASRAI NISAR guide](https://casrai.org/guides/nisar). Geology-specific claims for NISAR come mainly from commercial blogs — [Farmonaut](https://farmonaut.com/mining/sar-imagery-clouds-mineral-exploration) (secondary)
- **PALSAR-2 in Peninsular Malaysia (Kelantan River basin).** L-band (about 24 cm) "has ability to penetrate vegetation … particularly useful for geological structural mapping in tropical environments". Lineaments were linked to the N-S **Bentong-Raub Suture Zone** and the **Lebir Fault Zone** — [Geological features mapping using PALSAR-2 data in Kelantan River Basin](https://www.researchgate.net/publication/308868901_GEOLOGICAL_FEATURES_MAPPING_USING_PALSAR-2_DATA_IN_KELANTAN_RIVER_BASIN_PENINSULAR_MALAYSIA)
- **Bau gold field, Sarawak.** PALSAR directional and sigma filters were used to detect structures in mineralisation concealed by rainforest. Earlier work used EO-1 Hyperion/ALI and JERS-1 SAR. These studies cite Borneo and the Central Gold Belt as showing PALSAR's use for tropical structural mapping (Pour & Hashim, UTM) — [Exploration of gold mineralization in a tropical region using EO-1 and JERS-1 SAR: Bau gold field, Sarawak](https://www.researchgate.net/publication/257187515_Exploration_of_gold_mineralization_in_a_tropical_region_using_Earth_Observing-1_EO1_and_JERS-1_SAR_data_A_case_study_from_Bau_gold_field_Sarawak_Malaysia)
- **Comparison of SAR sensors.** Radarsat-1, ALOS PALSAR and Sentinel-1 were compared for lineament mapping — [ResearchGate](https://www.researchgate.net/publication/362043954_Assessment_of_Radarsat-1_ALOS_PALSAR_and_Sentinel-1_SAR_satellite_images_for_geological_lineament_mapping). PALSAR-2 StripMap was used for lithofacies and lineaments in a vegetated fold-thrust belt (Nagaland, India) — [Advances in Space Research 2021](https://www.sciencedirect.com/science/article/abs/pii/S0273117721006992)
- **PALSAR-2 in Borneo forest biomass** — [IEEE: AGB mapping with ALOS-2/PALSAR-2 time series for Borneo](https://ieeexplore.ieee.org/document/8936897/); [ISPRS: ALOS PALSAR for tropical forest mapping](https://www.isprs.org/proceedings/xxxvii/congress/7_pdf/2_WG-VII-2/22.pdf)
- **Geobotany: the VIGS index.** VIGS uses green, NIR and SWIR bands and is "more sensitive to vegetation stress than NDVI". Applied to Landsat ETM+ over **dense tropical forest**, VIGS anomalies "generally correspond to high metal-content zones" (Cu, Pb, Zn) — [Hede et al., Remote Sensing of Environment 2015](https://www.sciencedirect.com/science/article/abs/pii/S0034425715301577); [academia.edu copy](https://www.academia.edu/86428287/A_new_vegetation_index_for_detecting_vegetation_anomalies_due_to_mineral_deposits_with_application_to_a_tropical_forest_area)
- **Geobotany: Tapajós, Brazil.** Landsat-5 TM geobotanical anomalies were sought over high-sulfidation epithermal gold under near-pristine Amazon forest — [SEG Special Publication chapter](https://pubs.geoscienceworld.org/segweb/books/edited-volume/1381/chapter-abstract/107035066/Application-of-Remote-Sensing-to-Geobotany-to)
- **Geobotany: New Guinea (counter-evidence).** "The heterogeneity of species in the forest produced a very complex reflectance response which masked the effects of the mineralization" — [Imperial College thesis: remote sensing and geochemical study in mineralized vegetated terrain](https://spiral.imperial.ac.uk/server/api/core/bitstreams/ce4b7a88-32d2-4b07-9f16-959e2bc57dcb/content)
- **Geobotany: temperate examples.**
  - New Brunswick: predicted stress zones matched anomalous Au in till 5.5x more often than random — [J. Geochem. Explor. 1989](https://www.sciencedirect.com/science/article/abs/pii/0375674289901179)
  - Seasonal effects can make geobotanical anomalies weak or absent in some months — [J. Geochem. Explor. 1989](https://www.sciencedirect.com/science/article/abs/pii/0375674289900058)
  - Arsenic-related vegetation stress at a Chinese gold mine — [PubMed 37555879](https://pubmed.ncbi.nlm.nih.gov/37555879/)
- **Cloud cover.** About 66% of global optical images are affected by cloud or shadow annually. Cloud cover "substantially impairs … optical remote sensing … particularly in the tropics" — [Geo-spatial Information Science 2026](https://www.tandfonline.com/doi/10.1080/10095020.2026.2668787). Malaysian monsoons: Northeast Monsoon (Nov-Mar, wettest on the east coast) and Southwest Monsoon (May-Sep, drier) — [Malaysian Met Department country report (JMA)](https://www.jma.go.jp/jma/jma-eng/satellite/ra2wigosproject/documents/joint_meeting_program_presentation/CountryReport/Malaysia.pdf)
- **GEDI.** Combined with other EO data for forest height/biomass mapping (it is a canopy-structure, not geology, instrument) — [arXiv 2311.11777](https://arxiv.org/pdf/2311.11777); [arXiv 2311.03067](https://arxiv.org/pdf/2311.03067)

### Inferences
- **Recommended free satellite stack for Malaysia:**
  - ALOS-2 PALSAR-2 mosaics plus NISAR L-band (free from mid-2026) for lineaments, fold and fault architecture, and alluvial terraces
  - Sentinel-1 C-band for InSAR (mostly surface/canopy) and change detection, e.g., new illegal-mining clearings and pits
  - Copernicus/SRTM/ALOS DEMs for drainage-based structure
  - Sentinel-2/Landsat only for vegetation-stress screening and land-use change, never direct rock mineralogy under closed canopy
- **L-band limits.** L-band partly penetrates canopy, but backscatter over primary forest is still dominated by volume scattering from trunks and branches. Lineaments are often seen through their topographic expression (slope, drainage) rather than true sub-canopy surface imaging. This is an inference consistent with the sources; not quantified.
- **InSAR.** L-band InSAR (NISAR's 12-day repeat) keeps coherence better than C-band over forest. That makes it useful for landslide and subsidence monitoring at mines and tailings, not for discovery.
- **Geobotany** is a weak, low-cost screening tool. The VIGS result is encouraging, but the New Guinea and Tapajós experience shows high species diversity masks the signal, so it needs ground follow-up.
- **Optical cloud.** Persistent cloud over Malaysia means optical time series need compositing over months.

### Gaps
- No Malaysia-specific clear-sky probability (% cloud-free Sentinel-2 or Landsat scenes by month) was found.
- GEDI mission facts (coverage roughly ±51.6° latitude, about 25 m footprints, 2023-2024 hibernation and later extension) are from general knowledge and **not verified** in this session. GEDI's sparse footprints give a ground elevation per shot but are too sparse for geological mapping (inference).
- No NISAR-specific geological or mineral-exploration study yet; mission data only became public in 2026.
- Whether the Bau PALSAR study used ALOS-1 or ALOS-2 is unconfirmed.
- No spaceborne hyperspectral (EnMAP, PRISMA, EMIT) tropical geobotany study was found in this session.

---

## 6. Helicopter-borne surveys vs drones in tropical terrain (cost per line-km)

### Takeaway
Published cost comparisons are unreliable and mostly come from vendors. Drone mag is about US$150-600/line-km. Helicopter mag ranges from about US$75/line-km (a documented 2017 BC invoice, excluding mobilisation) to a vendor-claimed US$1,000-3,000/line-km. Crewed aircraft cover about 10x more area per sortie. Under 40-60 m canopy, helicopters keep their advantage for district-scale mag/radiometrics/EM. Drones are best for small, tightly spaced prospect grids and LiDAR.

### Cited Findings
- **Vendor helicopter figure.** One vendor claims US$1,000-3,000/line-km for helicopter surveys but also lists crewed aeromag at US$30-80/line-km versus US$150-600 for drones, which contradicts itself — [Farmonaut, Airborne geophysical survey platforms](https://farmonaut.com/mining/airborne-geophysical-survey-helicopter-fixed-wing-drone-companies)
- **Documented helicopter rate (unverified).** A search summary mentioned a BC (Canada) assessment report: helicopter mag-only, about 160 line-km in June 2017, at about **$75 per line-km plus separate mobilisation and reporting**. The original report URL was not returned, so this figure is UNVERIFIED and listed under Gaps.
- **Throughput.** Crewed fixed-wing covered 60 km² per flight versus 5.9 km² for a VTOL drone — [Saeedi et al., IROS 2025](https://discovery.ucl.ac.uk/id/eprint/10218083/1/Saeedi_IROS_2025.pdf)
- **When crewed platforms win.** Steep, forested sites "still favor manned platforms" — [Farmonaut](https://farmonaut.com/mining/airborne-geophysical-survey-helicopter-fixed-wing-drone-companies)
- **Helicopter LiDAR in tropics.** Chosen for French Guiana gold-mine mapping because UAVs fell short on endurance, terrain-following and range — [EGU24-15904](https://meetingorganizer.copernicus.org/EGU24/EGU24-15904.html); Sabah helicopter LiDAR (Sepilok, Danum, 2020) — [CEDA](https://catalogue.ceda.ac.uk/uuid/dd4d20c8626f4b9d99bc14358b1b50fe/)

### Inferences
- For a typical Malaysian junior project:
  - Regional (500+ km²): use existing government aeromag/radiometrics, or commission helicopter/fixed-wing surveys
  - Prospect-scale (5-20 km², 25-50 m lines): drone mag (with the canopy height penalty) or ground mag along cut lines
- Mobilisation dominates small helicopter jobs in Malaysia. No regional helicopter contractor is known to be based in Malaysia (**unverified**), which raises mobilisation cost.

### Gaps
- No SE Asian helicopter EM/mag cost quotes (2024-2026) were found. Contractors such as Xcalibur, New Resolution and Expert Geophysics were not checked.
- No direct drone vs helicopter comparison over tropical rainforest was found.

---

## 7. Weather, operations and regulation in Malaysia (monsoon, cloud, endurance, clearings, BVLOS)

### Takeaway
Malaysia's Northeast Monsoon (Nov-Mar) brings the heaviest rain to the east coast (Kelantan, Terengganu, Pahang, Sabah, Sarawak). The Southwest Monsoon (May-Sep) is drier, so it is the better field window for drones. Persistent cloud limits optical satellite imagery. Drone operations need launch clearings (river bars, logging roads, plantations). Line-of-sight is quickly lost over hilly jungle, so most useful survey flights would be BVLOS. In Malaysia, BVLOS is treated as a **Special UAS Project (SUP)** under CAAM Civil Aviation Directive 6011 Part V, a separate approval from standard flight authorisation. Standard ATF applications reportedly need 14 working days (from 30 Mar 2026).

### Cited Findings
- **Monsoon seasons.** Northeast Monsoon (Nov-Mar) is the wet season; Southwest Monsoon (May-Sep) is drier — [Malaysian Met Department country report](https://www.jma.go.jp/jma/jma-eng/satellite/ra2wigosproject/documents/joint_meeting_program_presentation/CountryReport/Malaysia.pdf)
- **Tropical cloud** severely limits optical remote sensing; roughly 66% of global images are cloud-affected — [Geo-spatial Information Science 2026](https://www.tandfonline.com/doi/10.1080/10095020.2026.2668787)
- **CAAM framework.** All UAS flights fall under the Civil Aviation Regulations and Directives. **BVLOS goes through Special UAS Project (SUP) approval under CAD 6011 Part (V)**, which also covers carrying items and R&D. Domestic only — [CAAM UAS page](https://www.caam.gov.my/public/unmanned-aircraft-system-uas/); [CAD 6011 Part V (ISS01/REV01, 2022)](https://www.caam.gov.my/wp-content/uploads/2022/11/CAD-6011-V-Unmanned-Aircraft-System-SUP-ISS01_REV01.pdf); [CAD 6011 Part II (AGR)](https://www.caam.gov.my/wp-content/uploads/2022/04/CAD-6011-Part-II-AGR-ISS01_REV00.pdf)
- **ATF lead time.** As of 30 Mar 2026, standard ATF applications must reach CAAM at least 14 working days ahead (up from 10). This comes from a commercial guide, not checked against CAAM — [MarineCraft Global 2026](https://marinecraft.my/commercial-drone-operations-in-malaysia-what-caam-requires-in-2026/). Third-party guides cite fines up to RM50,000 and conflict with CAAM on recreational rules — [UAVwiki](https://uavwiki.com/malaysia-drone-laws-2026-complete-guide/); [drone-laws.com](https://drone-laws.com/drone-laws-in-malaysia/)
- **Terrain-following and endurance** are the main UAV gaps over 70 m trees and incised terrain (French Guiana) — [EGU24-15904](https://meetingorganizer.copernicus.org/EGU24/EGU24-15904.html). Terrain-aware UAV autonomy is an active research area — [AELF, arXiv 2611.27263](https://arxiv.org/pdf/2611.27263)
- **Canopy height** must be built into drone geophysics flight plans — [EEX Geo](https://eexgeo.com/services/drone-geophysical-surveys)

### Inferences
- **Drone terrain-following.** Over emergent dipterocarps (some 60-80 m), terrain-following needs a canopy surface model, from a prior LiDAR or photogrammetry flight or a GEDI/global canopy-height product. Without it, safe clearance has to follow the tallest emergents.
- **Batteries and access.**
  - Multirotor batteries give about 20-45 min per flight (general industry knowledge, **unverified** here).
  - With hilly jungle and few clearings, each sortie covers only a few line-km. Line-of-sight drops behind ridges, so VLOS-only operations badly limit coverage. Plan for SUP (BVLOS) approval or visual observers on ridges.
  - Heat, humidity and afternoon convective storms (common in Malaysia) shorten the daily flying window and stress electronics (general knowledge, **unverified**).
- **Land access.** Permanent Reserved Forests and protected areas fall under state forestry departments. Separate state approvals (and possibly JUPEM/defence clearance for aerial mapping data) may be needed on top of CAAM. This is not verified in this session.
- **Sarawak and Sabah** may have extra state-level requirements (unverified).

### Gaps
- No Malaysia-specific monthly cloud-free percentages were found.
- Whether aerial survey data (LiDAR/imagery) needs JUPEM or MAFI (National Security) approval in Malaysia was not verified.
- Current CAD 6011 revision numbers and SUP timelines/fees after 2022 were not verified.

---

## 8. What drones and aircraft CANNOT do under jungle canopy

### Takeaway
Under closed tropical canopy, all optical and spectral sensing (multispectral, hyperspectral, thermal) sees only leaves. None of these can identify rock or alteration minerals directly. Photogrammetry cannot give a bare-earth DTM. Radiometrics and mag lose resolution because sensors must fly above 40-80 m trees. EM is still experimental and needs ground crews. Sampling (soil, stream sediment, rock chips, drilling) still needs people on the ground. Drones mainly speed up *targeting* and *logistics*, not discovery itself.

### Cited Findings
- **Optical/hyperspectral sees only canopy.** In rainforest, species heterogeneity "masked the effects of the mineralization" (New Guinea) — [Imperial College thesis](https://spiral.imperial.ac.uk/server/api/core/bitstreams/ce4b7a88-32d2-4b07-9f16-959e2bc57dcb/content). Only indirect vegetation-stress indices work, with mixed success — [Hede et al. 2015](https://www.sciencedirect.com/science/article/abs/pii/S0034425715301577)
- **Photogrammetry cannot build a bare-earth DTM** under dense forest — [ResearchGate (Sumatra)](https://www.researchgate.net/publication/354702834_Mapping_Canopy_Heights_in_Dense_Tropical_Forests_Using_Low-Cost_UAV-Derived_Photogrammetric_Point_Clouds_and_Machine_Learning_Approaches)
- **UAV LiDAR is limited** by endurance, terrain-following, range and dark wet ground — [EGU24-15904](https://meetingorganizer.copernicus.org/EGU24/EGU24-15904.html)
- **Gamma resolution** is about the flight height; vegetation attenuates — [Footprint/height corrections](https://www.researchgate.net/publication/349345105_Footprint_and_height_corrections_for_UAV-borne_gamma-ray_spectrometry_studies); [UAV geophysics survey review](https://www.researchgate.net/publication/385563768_Unmanned_Aerial_Geophysical_Remote_Sensing_A_Survey)
- **Drone EM** is still developing and semi-airborne setups need ground transmitters — [MDPI review](https://www.mdpi.com/2504-446x/10/10/753); [SATEM](https://www.sciencedirect.com/science/article/abs/pii/S0926985125002290)
- **Even airborne surveillance struggles.** Dense forest makes ground and airborne surveillance of illegal mining "often impossible", so satellites are relied on — [TropiSCO](https://www.spaceclimateobservatory.org/quantifying-illegal-deforestation-french-guiana-tropiscos-invaluable-help)

### Inferences
- **What drones cannot do in jungle:**
  - Hyperspectral/SWIR mapping of clays, sericite or iron oxides (works only on exposed outcrop, landslide scars, river banks, road cuts or mine pits)
  - Thermal mapping of lithology
  - Geochemical sampling (soil, stream sediment, BLEG, rock chips)
  - Mapping structure orientation (dip, strike)
  - Drilling, trenching or assaying
  - Ionic-clay REE grade estimation (needs auger/pit sampling and desorption leach tests)
- **What drones can do in jungle:**
  - LiDAR bare-earth DTM for structure, old workings and illegal pits
  - Above-canopy mag (with the height penalty)
  - Radiometrics over clearings
  - Logistics: mapping access tracks, scouting helipads and clearings, delivering sample bags, relaying communications
- Integrating a mobile app with drone outputs makes most sense for LiDAR hillshades and DTMs, mag grids and satellite lineaments as base layers to guide ground teams.

### Gaps
- No quantitative "detectability matrix" from a peer-reviewed tropical study comparing all methods was found; the summary above is a synthesis.
- No published use of drones for sample transport in Malaysian exploration was found (not searched).
