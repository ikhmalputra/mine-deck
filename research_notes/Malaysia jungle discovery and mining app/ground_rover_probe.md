# Ground Robots (Rovers/UGVs/Legged) and Ground-Penetrating Probes for Mineral Exploration in Dense Tropical Jungle (Malaysia focus)

Research date: 2026-12-06. Scope: (a) robotic platforms able to move through rainforest; (b) probe/penetration and portable ground-sensing tools a rover could carry; with emphasis on shallow targets (ionic-adsorption-clay REE in weathered granite regolith ~5-30 m; gold soil/saprolite geochemistry).

Method note: ~17 search/fetch calls. Several primary pages (godelius.com, canadianminingjournal.com) could not be fetched from this environment (network allowlist), so claims about those come from search-result excerpts and are flagged. Items marked "UNVERIFIED (background knowledge)" were not confirmed by a source in this session and are placed in Gaps.

---

## 1. Robotic mobility in rainforest: what platforms exist, how they perform, payload, battery, navigation under canopy

### Takeaway
Legged robots (ANYmal, Spot) are the only commercial ground platforms with documented field performance in mud, creeks, thick vegetation and forest plots, but their payload is small (~10-14 kg) and endurance short (~60-90 min), which is far below what is needed to push a probe or carry a drill. The flagship "rainforest robotics" competition (XPRIZE Rainforest, finals July 2024, Brazil) was won with drones and canopy rafts, not ground robots — a strong signal that ground mobility under tropical canopy remains the hard part.

### Cited Findings
**XPRIZE Rainforest (finals July 2024, Amazonas, Brazil)**
- Finals task: teams had 24 h to survey 100 ha (1 km²) of rainforest and 48 h to deliver results; finals held in Amazonas, Brazil, July 2024; winners announced Nov 2024 at the G20 Social Summit, Rio. — [XPRIZE](https://www.xprize.org/news/xprize-rainforest-names-limelight-rainforest-winner-of-biodiversity-tech-competition); [Mongabay, Nov 2024](https://news.mongabay.com/2024/11/five-year-rainforest-tech-competition-culminates-with-four-winners/)
- Winner Limelight Rainforest (US$5M; Colorado Mesa University-led) deployed drone-delivered canopy "rafts" with cameras plus AI; "We sent out 10 Limelight rafts with our drones"; identified >250 species / 700 taxa and auto-classified ~250,000 insect images in 24 h. — [Mongabay](https://news.mongabay.com/2024/11/five-year-rainforest-tech-competition-culminates-with-four-winners/); [Colorado Mesa University](https://www.coloradomesa.edu/now/2025/04/spotlight-on-team-limelight.html); [NJIT](https://news.njit.edu/njit-biologist-among-10m-xprize-competition-winners-rainforest-biodiversity-sampling-tech)
- Map of Life placed second (US$2M); a Brazilian team including DFKI/Oldenburg researchers placed third. — [FAPESP Pesquisa](https://revistapesquisa.fapesp.br/en/quickly-mapping-the-rainforest/); [DFKI](https://dfki.de/en/web/news/dritter-platz-xprize-rainforest)
- Sources disagree on the number of "winners" (Mongabay headline says four; others list three placings). — [Mongabay](https://news.mongabay.com/2024/11/five-year-rainforest-tech-competition-culminates-with-four-winners/)

**Legged robots (ANYbotics ANYmal / ETH Zurich; Boston Dynamics Spot)**
- ETH's learning-based ("blind") ANYmal locomotion controller was deployed in natural environments including steep mountain trails, creeks with running water, mud and thick vegetation; it also carried an untrained-for 10 kg payload (22.7% of robot weight). — [ETH RSL rl-blindloco (Lee et al., Science Robotics 2020)](https://leggedrobotics.github.io/rl-blindloco); [IEEE Spectrum](https://spectrum.ieee.org/legged-robots-anymal)
- Autonomous forest inventory with ANYmal D (Forest of Dean, UK, 2024): surveyed a 0.96 ha plot in 20 min, mapped >100 trees with ~2 cm DBH accuracy using onboard lidar (i.e., GNSS-free navigation under canopy). Temperate forest, not tropical. — [arXiv 2404.14157 (2024)](https://arxiv.org/html/2404.14157v1)
- A 2025 follow-up on under-canopy legged inventory argues drones are limited by <30 min battery under canopy. — [arXiv 2506.20315 (2025)](https://arxiv.org/html/2506.20315v1)
- ANYmal C (as used in an ESA lunar-prospecting trial): mass 50 kg, payload 10 kg, ~80 min continuous walking. — [ESA ASTRA 2022 paper](https://robotics.estec.esa.int/ASTRA/Astra2022/43_arm-43-9-Arm-Philip.pdf)
- Boston Dynamics Spot: max payload 14 kg; ~90 min typical runtime (~60 min when powering payloads); battery 564 Wh (support KB) vs 605 Wh (dev docs) — sources conflict; IP54; operating range -20 to 45 °C; performance degrades as mass is added. — [Spot specifications, BD support](https://support.bostondynamics.com/articles/Knowledge/Spot-Specifications-49916); [BD dev docs](https://dev.bostondynamics.com/docs/concepts/about_spot)
- A Flinders University/IMCRC guide exists on implementing Spot in harsh (mining) environments. — [Flinders/IMCRC guide](https://www.flinders.edu.au/content/dam/documents/research/aiti/imcrc-human-factors/spot_implementation_guide_in_harsh_environments_webversion.pdf)

### Inferences
- A 10-14 kg payload and ~1-1.5 h endurance rule out legged robots as probe-pushing platforms (see Section 3 — push forces of tonnes). They are plausible carriers for light geophysical sensors (magnetometer, small gamma spectrometer, HVSR seismometer) or for collecting surface/grab samples.
- IP54 (splash, not immersion) means Spot is not rated for river crossings or prolonged tropical downpours; deep creek wading would be a risk. ETH demonstrated running-water creeks but not river crossings.
- Lidar SLAM under canopy is demonstrated in temperate forest (ANYmal D, Forest of Dean); dense tropical understorey (rattan, lianas, buttress roots, steep wet clay slopes) is a harder, largely undocumented case.
- The XPRIZE outcome (drones + canopy rafts won; ground robots did not feature among winners in the sources found) suggests ground robotic access in tropical rainforest is not yet mature.

### Gaps
- No peer-reviewed tropical-rainforest field trial of ANYmal, Spot, Unitree or tracked UGVs with quantified performance on steep, muddy, root-covered slopes was found.
- Unitree B2/B2-W specs (payload, IP rating, runtime) not retrieved. UNVERIFIED (background knowledge): Unitree B2 marketed ~40 kg standing payload / ~120 kg standing load, IP67, ~4-5 h; treat as unconfirmed.
- Spot/ANYmal purchase prices not sourced. UNVERIFIED (background knowledge): Spot base ~US$75k (2020 list) and fully equipped >US$150k; ANYmal reportedly in the low-to-mid six figures (USD).
- Whether ETH's team (BiodivX) or others used ground robots in the XPRIZE finals was not confirmed.
- No Malaysian or Indonesian military/forestry UGV jungle trial data was found in this session.

---

## 2. Robotic soil sampling: agricultural and exploration samplers vs exploration depth needs

### Takeaway
Commercial robotic soil samplers are built for agriculture and take cores of ~15 cm (6 in), with mining-specific rovers reaching ~0.9 m at best. Exploration needs are B-horizon soil (~0.3-2 m; Malaysian IAC-REE work samples at ~2 m) and, for ionic clay or saprolite gold, auger holes of several to ~20 m. Existing robotic samplers therefore cover only the shallowest part of the requirement.

### Cited Findings
- Rogo Ag "SmartCore" (Purdue spin-out, 2019-2020): autonomous Bobcat skid-steer chassis with lidar + RTK GPS; hydraulic self-cleaning auger; claimed depth accuracy within 1/8 in; ~110 acres/h on 2.5-acre grid with eight 6-inch cores; priced US$3.50-4.50/acre; Beck's Hybrids 2019 comparison: 10% more accurate (location/depth) and twice as fast as humans. Mostly company-sourced claims. — [Purdue news, 2019](https://www.purdue.edu/newsroom/releases/2019/Q3/autonomous-robots-enter-fields-to-collect-precise-soil-samples,-help-farmers-improve-yields,-reduce-environmental-impact,-save-money.html); [DTN Progressive Farmer, 2020](https://www.dtnpf.com/agriculture/web/ag/news/article/2020/10/15/robots-help-make-sampling-soils-way); [Western Producer, 2020](https://www.producer.com/2020/01/robotic-soil-sampler-is-slow-but-consistent/)
- ERG + Godelius "NOMAD" (unveiled Future Minerals Forum, Riyadh; field-tested in Saudi Arabia): remotely operated/autonomous rover that drills, samples, stores and analyses soil for geological exploration; percussion drill reaches ~90 cm; ERG claims 4x speedup vs manual collection. Company claims; desert setting. — [ERG press release (PDF)](https://www.ergafrica.com/wp-content/uploads/PRESS-RELEASE-World-first-smart-exploration-rover-NOMAD-unveiled-at-the-Future-Minerals-Forum-in-Riyadh.pdf); [Godelius case study (search excerpt only; page not fetchable)](https://godelius.com/en/cases-godelius/nomads-autonomous-soil-sampling-revolutionizing-geological-exploration-in-saudi-arabia/)
- Deepvein Mining "DeepSight": presented as robotics-first exploration workflow where quadruped robots perform autonomous sampling incl. drilling and rock-sample collection with GPS-tagged locations. Unverified company claims; no field data found. — [Canadian Mining Journal (search excerpt only)](https://www.canadianminingjournal.com/news/company-launches-autonomous-mineral-exploration-robotics-at-silicon-valley-event/)
- Research prototypes (e.g., Agrobot Lala, in-field nitrate sampling UGV; 2025 large-scale agricultural in-situ sampling work) are farm-focused. — [Agrobot Lala, Sensors/PMC](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9185546/); [arXiv 2506.05653](https://arxiv.org/pdf/2506.05653)
- Malaysian IAC-REE practice (JMG, Bukit Enggang granite, Sik, Kedah): where no cut slopes existed, hand-auger soil samples were taken at ~2 m depth in the B horizon, plus C-horizon and bedrock (D) samples. — [GSM / Fauzi et al.](https://gsm.org.my/wp-content/uploads/2023/11/Final-3-Fauzi.pdf)
- JMG REE Exploration Guidelines (2nd ed., 2023) cover sampling methods, analytics and resource estimation for IAC-REE; summarised in Warta Geologi 52(2). — [GSM Warta Geologi](https://gsm.org.my/articles/warta-geologi-52-2-geological-notes-1/); [GSM Geological Note PDF (2026)](https://gsm.org.my/wp-content/uploads/2026/08/GN-1-5.8.2026.pdf)
- Gold saprolite analogue (Bankan, Guinea, Predictive Discovery): power-auger holes drilled to ~20 m with 2 m sample intervals, penetrating laterite into mottled clay and saprolite; outlined >0.25 g/t Au saprolite anomaly over 12.8 ha (e.g., 7.83 g/t over 15-22 m composite) and was followed by RC drilling; Bankan later reached 5.38 Moz resource (Dec 2024). — [The Assay](https://www.theassay.com/news/shallow-drilling-extends-predictive-guinea-gold-discovery/); [ASX announcement, Jul 2020](https://announcements.asx.com.au/asxpdf/20200717/pdf/44km424vb754vq.pdf); [ASX announcement, Dec 2024](https://announcements.asx.com.au/asxpdf/20241216/pdf/06cnwynj6xlxjs.pdf)

### Inferences
- Depth mismatch: ag robots ~0.15 m; NOMAD ~0.9 m; exploration soil target ~0.3-2 m; IAC-REE profile sampling needs the full ~5-30 m regolith (auger/aircore); saprolite gold power auger ~20 m. A robot reaching the B horizon (~1-2 m) is plausible; a robot reaching saprolite is a drill rig, not a rover attachment.
- The Bankan example shows the "discovery workhorse" in tropical saprolite was a power auger to ~20 m, not a soil probe — any robotic proposal should be benchmarked against that.

### Gaps
- Specs for AgriProbe, Wintex, Amity soil samplers not retrieved. UNVERIFIED (background knowledge): Wintex hydraulic probes typically 0-30 cm (some to 60-90 cm); Amity/AutoProbe similar; all truck/ATV-mounted for open fields.
- JMG guideline specifics (required sample depths, auger vs core drill, hole spacing for IAC-REE) were not extracted.
- No current (2025-2026) status/pricing found for Rogo, NOMAD, or Deepvein; no independent validation of Deepvein.

---

## 3. Direct-push / penetration technologies (CPT, Geoprobe, sensors), depth limits, and the reaction-force problem

### Takeaway
Direct-push and CPT need large static force (thousands to tens of thousands of lbf) supplied by vehicle mass or anchors; CPT trucks weigh 10-30 t and a Geoprobe geotechnical rig delivers ~36,000 lbf push. A 50-100 kg robot cannot provide this reaction force without anchoring, so a "rover that pushes a stick into the ground" is physically limited to very shallow depths (sub-metre to ~1-2 m in soft soil) unless it becomes a heavy tracked rig.

### Cited Findings
- CPT systems are usually mounted on 10-30 ton trucks; drive-down force ranges ~250 to 35,000 lb; extraction force 13,000-70,000 lb; CPT can exceed 100 ft (~30 m) depth in suitable soils. — [US EPA CLU-IN, Direct-Push Platforms](https://clu-in.org/char/technologies/dpp.cfm); [EPA Expedited Site Assessment ch.5](https://www.epa.gov/sites/default/files/2014-03/documents/esa-ch5.pdf)
- Percussion direct-push uses vehicle weight plus hydraulic hammer; percussion often required to penetrate hard-packed near-surface soil; static push used until resistance, then percussion reapplied. — [EPA ESA ch.5](https://www.epa.gov/sites/default/files/2014-03/documents/esa-ch5.pdf); [CLU-IN](https://clu-in.org/char/technologies/dpp.cfm)
- Geoprobe 3135GT geotechnical rig: 36,000 lbf push / 48,000 lbf pull. — [Geoprobe 3135GT](https://geoprobe.com/drilling-rigs/3135gt-geotechnical-drill-rig)
- CPT standard: cone advanced at constant 2 cm/s. — [USGS Fact Sheet 028-03](https://pubs.usgs.gov/fs/old.2003/fs028-03/fs028-03.pdf)
- Direct-push geotechnical/chemical sensors (CPT, EC, MIP, etc.) catalogued by EPA. — [CLU-IN Geotechnical Sensors](https://clu-in.org/char/technologies/dpgeotech.cfm)
- Man-portable core drill: Winkie GW-15 (JKS-Boyles), 10 hp two-stroke; drill 85 lb + feed 100 lb; seller-quoted depth ~130-145 m (E-core) / 105-120 m (A-core). Seller listing, unverified. — [Surplus Record listing](https://surplusrecord.com/listing/jks-boyles-winkie-gw-15-diamond-core-drill-man-portable-10-hp-2-cycle-gas-with-spare-engine-1078101/)

### Inferences
- Reaction-force arithmetic: a 50 kg ANYmal (~0.5 kN weight) or 32 kg Spot can push at most ~0.3-0.5 kN without anchors; even a 1 t tracked carrier provides only ~10 kN (~2,200 lbf) vs 36,000 lbf (~160 kN) for a geotechnical rig. Small rovers would need helical screw anchors, a rotary auger (torque reaction rather than thrust), or percussion to go deeper than ~1 m in stiff lateritic clay.
- Rotary augering is a better fit for small robots than static push: thrust needs are low and torque can be reacted by the platform/anchors — consistent with Rogo's hydraulic auger approach.
- Lateritic duricrust/ferricrete caps and quartz veins/corestones in weathered granite are likely refusal points for direct push.

### Gaps
- No source found on XRF-CPT, magnetic-susceptibility or gamma probes in mineral exploration, nor on CPT refusal depths specifically in tropical saprolite. UNVERIFIED (background knowledge): XRF-CPT probes were developed for environmental heavy-metal work (US Navy SCAPS era, 1990s) with ppm-to-hundreds-ppm detection limits, poor for low-grade REE; lightweight track-mounted Geoprobe units (e.g., 54LT/6620DT class) weigh ~1-3 t.
- Shaw backpack drill specs (depth typically a few metres to ~10+ m in rock) not retrieved.
- No robotic/remote-controlled auger drill purpose-built for jungle exploration found.

---

## 4. Planetary analogs: penetrators and drills — lessons on push force and soil behaviour

### Takeaway
NASA InSight's HP3 "mole" (target 3-5 m) stalled at ~0.4 m because a cohesive duricrust failed to provide the friction needed to counter hammer recoil — a direct lesson for lightweight self-hammering probes: low-mass systems depend on soil friction/reaction that real regolith may not supply.

### Cited Findings
- Root cause of HP3 failure (after ~2 years of attempts): lack of friction in an unexpectedly thick cohesive duricrust (a few tens of cm); mole did not penetrate more than ~40 cm (about one mole length); final depth ~37 cm even with lander-scoop assistance. — [Spohn et al. 2022, Space Science Reviews](https://link.springer.com/10.1007/s11214-022-00941-z); [Spohn et al., arXiv 2112.03234 (Adv. Space Res.)](https://arxiv.org/pdf/2112.03234)
- Duricrust cohesion estimated at 2-15 kPa via cone penetration theory; penetration-resistance estimates differ between versions (0.3-0.7 MPa vs 0.5-1.2 MPa). — [Space Science Reviews](https://link.springer.com/content/pdf/10.1007/s11214-022-00941-z.pdf); [arXiv 2112.03234](https://arxiv.org/pdf/2112.03234)
- Authors' design lessons: minimal recoil, more hammer energy, a more massive support structure, and support of the mole to ~2 mole lengths. — [arXiv 2112.03234](https://arxiv.org/pdf/2112.03234)
- NASA is developing geochemical/mineralogical instruments (PIXL heritage XRF) for crewed lunar rovers. — [NASA NTRS 20250001748 (LSSW 2025)](https://ntrs.nasa.gov/api/citations/20250001748/downloads/Rampe_etal_LSSW2025_PR_5017.pdf)

### Inferences
- Wet tropical clays are cohesive and plastic; a mole/self-hammering probe in wet clay would face high skin friction (opposite of HP3) — likely jamming rather than recoil, but still a mass/energy problem.
- Planetary drills are optimised for low thrust (tens to hundreds of N) and very slow progress — acceptable on Mars, uneconomic for metre-scale sampling on an exploration grid.

### Gaps
- ExoMars Rosalind Franklin 2 m drill and Mars 2020 coring specs (weight-on-bit, power) not retrieved in this session. UNVERIFIED (background knowledge): ExoMars drill designed for 2 m with low weight-on-bit and extension rods; Perseverance cores ~6 cm long. Lunar penetrator programmes (e.g., UK MoonLITE) were never flown.

---

## 5. Portable ground geophysics a rover could carry (GPR, HVSR, ERT, magnetics, gamma, ambient-noise nodes)

### Takeaway
GPR is essentially useless for 5-30 m regolith in wet tropical clay (signal lost in ~0.4-2.6 m). Passive seismic HVSR, with a single 3-component sensor, is the most promising rover-portable tool for mapping regolith/saprolite thickness (and hence ionic-clay profile thickness), validated in lateritic/saprolitic settings against boreholes, but it needs local calibration and is non-unique.

### Cited Findings
**GPR**
- Modelled clay with some water saturation (σ = 100 mS/m, ε = 20): attenuation ~38 dB/m, signal lost within ~2.6 m for a 100 dB system; dry sediment 3.8 dB/m allows ~26-27 m. — [US EPA archive, GPR](https://archive.epa.gov/esd/archive-geophysics/web/html/ground-penetrating_radar.html)
- Rule of thumb: max depth ≈ 40/σ (σ in mS/m), best case → ~0.4 m at 100 mS/m; clay-rich soils are poor for GPR. — [Sensors & Software, Estimating GPR Penetration](https://www.sensoft.ca/?p=13407)
- In moist or clay-laden, conductive soils penetration may be only a few centimetres. — [Wikipedia, GPR](https://Www.wikipedia.org/wiki/Georadar)

**HVSR (passive seismic)**
- Single 3-component seismometer recording ambient noise; f0 = Vs/4h in a two-layer model; thickness from f0 via local power-law regression calibrated at known-thickness sites; assumes laterally similar velocities. — [US EPA, Passive Seismic HVSR](https://epa.gov/environmental-geophysics/passive-seismic-hvsr)
- Lateritic hillslope, Western Australia (EGU25 abstract): HVSR bedrock depths 31 m and 39 m vs ERT 23 m and 32 m; ERT underestimated due to conductive saline conditions. — [EGU25-1401](https://meetingorganizer.copernicus.org/EGU25/EGU25-1401.html)
- Tropical saprolite (>30 m average) over igneous basement, Ecuador: HVSR calibrated against boreholes; empirical equation for weathered-layer thickness. — [ISSMGE paper](https://www.issmge.org/uploads/publications/1/141/2181.pdf)
- Hawaii basalt laterite weathering profiles: HVSR thicknesses agreed with MASW, well logs and outcrop (Nelson & McBride 2019). — [AMiner record](https://www.aminer.org/pub/5ce2d106ced107d4c63e25f1/application-of-hvsr-to-estimating-thickness-of-laterite-weathering-profiles-in-basalt)
- Granite weathering zones (Chile, 2023-2024): 3D HVSR + Bayesian inversion imaged fractured granite at 30-40 m and bedrock at 10-50 m (arid site) and weathering front ~90 m (wetter site); inversion is highly non-unique; interpretation of a ~100 Hz secondary peak debated. — [Earth Surface Dynamics 12, 747 (2024)](https://esurf.copernicus.org/articles/12/747/2024/); [Journal of Applied Geophysics (FU Berlin repository)](https://refubium.fu-berlin.de/bitstream/fub188/41524/1/1-s2.0-S0926985123002690-main.pdf)

**Ambient noise tomography nodes (Fleet Space ExoSphere)**
- Passive ANT with satellite-connected "Geode" nodes, real-time 3D shear-velocity models; depth claims vary by Fleet source: 2 km (Australian Space Agency), 2.5-4 km, up to 4 km, and up to 7 km (May 2025 blog). Company claims, no independent validation of 7 km found. — [Fleet Space technology](https://www.fleetspace.com/technology); [Fleet Space ANT resource (Dec 2023)](https://www.fleetspace.com/resources/real-time-ambient-noise-tomography-for-mineral-exploration); [Australian Space Agency](https://www.space.gov.au/node/453); [Sensors 2022 paper on Geode](https://api.crossref.org/works/10.3390%2FS22218372)

### Inferences
- Malaysian weathered granite regolith is wet, clay-rich and conductive; GPR should be excluded for anything beyond ~1-2 m (inference from EPA/Sensoft physics; no Malaysian measurement found).
- HVSR is the best fit for the "how thick is the ionic-clay profile" question: lightweight (a sensor of a few kg), passive, ~10-30 min per station, and the Vs contrast between soft clay/saprolite and granite bedrock is large. Calibration against a handful of auger/drill holes is mandatory. A legged robot or a person could place stations; robot benefit is modest because the sensor must be still and coupled to the ground.
- ERT may underestimate depth in conductive regolith (EGU25 example) but still maps clay vs saprolite vs corestones; it needs electrodes inserted along lines — awkward for a robot in dense understorey.
- Fleet ExoSphere is aimed at km-scale structure; it is not the right resolution for a 5-30 m ionic-clay profile, though it is relevant to hard-rock gold targets.

### Gaps
- No HVSR study on Malaysian/SE Asian tropical granite or on ion-adsorption clay deposits specifically was found.
- Walking magnetometer and portable gamma spectrometer specs (e.g., GEM GSM-19W, RS-230) not retrieved in this session. UNVERIFIED (background knowledge): gamma-ray spectrometry senses only the top ~30-50 cm, so it detects surface Th/U/K (REE-associated Th) but not profile depth.
- Rover-mounted magnetometers suffer from platform magnetic noise (motors); no sourced quantification found.

---

## 6. Existing companies/projects using robots for exploration sampling (2023-2026) and jungle UGV trials

### Takeaway
Only a handful of commercial efforts exist (ERG/Godelius NOMAD in Saudi desert; Deepvein quadruped claims; Fleet Space passive seismic nodes), none documented in tropical rainforest. No Malaysian or Indonesian jungle UGV trials for exploration were found.

### Cited Findings
- NOMAD (ERG + Godelius): Mars-rover-inspired exploration soil-sampling rover, ~90 cm percussion drill, 4x faster than manual in Saudi field tests (company claim). — [ERG press release](https://www.ergafrica.com/wp-content/uploads/PRESS-RELEASE-World-first-smart-exploration-rover-NOMAD-unveiled-at-the-Future-Minerals-Forum-in-Riyadh.pdf)
- Deepvein "DeepSight": quadruped robots for autonomous sampling/drilling (company claim, no field data). — [Canadian Mining Journal](https://www.canadianminingjournal.com/news/company-launches-autonomous-mineral-exploration-robotics-at-silicon-valley-event/)
- Fleet Space: satellite-connected passive seismic nodes for exploration (Chile copper, Athabasca uranium, Australian lithium trials). — [Fleet Space Chile](https://www.fleetspace.com/exploration-in-chile); [Satnews 2022 lithium trial](https://satnews.com/2022/08/15/fleet-spaces-exosphere-earth-scanning-technologys-success-at-australian-lithium-exploration-project-trial/)
- SMP Robotics markets a lunar geological rover concept (company materials). — [SMP Robotics](https://smprobotics.com/moon_robot/)

### Inferences
- The robotic exploration-sampling market is nascent and desert/open-terrain focused; tropical forest deployment would be a first-of-kind trial.

### Gaps
- Military UGV jungle trials (Malaysian Army, Indonesian TNI, Singapore, US Army Pacific / JRTC jungle exercises) not found in this session.
- Forestry robots in tropical plantations (e.g., oil palm harvesting robots in Malaysia) not researched; these may be the closest local mobility analog.

---

## 7. Realistic assessment: robot + probe vs local field technicians with hand augers in Malaysia

### Takeaway
On cost alone, robots cannot compete with Malaysian field crews: the statutory minimum wage is RM1,700/month (from Feb 2025), so a 4-6 person auger crew costs a small fraction of a legged robot's purchase price, and humans can auger to ~2 m (hand) or ~20 m (power auger) in clay where small robots cannot. Robots plausibly add value only in narrow roles: carrying light passive sensors (HVSR, magnetometer, gamma) on repetitive grids, hazardous/unstable ground, and digital chain-of-custody/QA.

### Cited Findings
- Malaysia minimum wage raised to RM1,700/month effective 1 Feb 2025 (small employers by 1 Aug 2025), ~RM8.17/h. — [Bernama](https://www.bernama.com/en/news.php?id=2388340); [The Edge Malaysia](https://theedgemalaysia.com/node/742927); [Jibble](https://www.jibble.io/news/malaysia-minimum-wage-2025)
- Ag robot benchmark: SmartCore ~2x faster than humans in flat fields, US$3.50-4.50/acre service pricing. — [Western Producer](https://www.producer.com/2020/01/robotic-soil-sampler-is-slow-but-consistent/); [DTN](https://www.dtnpf.com/agriculture/web/ag/news/article/2020/10/15/robots-help-make-sampling-soils-way)
- NOMAD 4x faster than manual (desert, company claim). — [ERG press release](https://www.ergafrica.com/wp-content/uploads/PRESS-RELEASE-World-first-smart-exploration-rover-NOMAD-unveiled-at-the-Future-Minerals-Forum-in-Riyadh.pdf)
- Spot runtime ~60 min with payloads; payload 14 kg. — [BD Spot specs](https://support.bostondynamics.com/articles/Knowledge/Spot-Specifications-49916)
- Malaysian IAC-REE sampling already uses hand augers to ~2 m in B horizon. — [GSM / Fauzi et al.](https://gsm.org.my/wp-content/uploads/2023/11/Final-3-Fauzi.pdf)

### Inferences
- Labour arithmetic (inference): RM1,700/month ≈ US$360-400/month at ~RM4.3-4.7/USD (exchange rate not sourced); skilled field technicians earn above the floor, but even at 2-3x minimum wage a 5-person crew for a year costs on the order of US$50-100k — comparable to or below the purchase of a single legged robot before payload, spares, support engineers and battery logistics.
- Productivity: speedups of 2-4x were achieved on flat farmland or open desert; in jungle, cutting lines, carrying batteries (no grid power; ~1 h runtime) and recovering stuck robots would erode or reverse those gains.
- Depth: humans + power auger reach ~20 m saprolite (Bankan); robots documented to ~0.9 m. For IAC-REE (5-30 m profile) and saprolite gold, a robot does not replace augering/aircore.
- Where robots could genuinely help:
  1. Passive geophysics on grids — HVSR stations for regolith thickness, magnetics, gamma — low payload, repeatable placement, auto-logged GNSS/SLAM coordinates.
  2. Hazardous ground — unstable slopes, old mine workings, illegal-mining/ wildlife-risk areas, flood-prone ground.
  3. Data quality & chain of custody — automatic geotagging, photo of every sample, barcoded bags, tamper-evident logs; this can also be achieved with a phone app carried by humans at far lower cost.
  4. Cleared/plantation terrain (oil palm, rubber) — many Malaysian IAC-REE prospects are in plantation or secondary forest rather than primary jungle; wheeled/tracked carriers with augers are more feasible there.
- Most cost-effective near-term architecture (inference): human crews with hand/power augers + digital logging app + HVSR sensors + drone/LiDAR for terrain, with robots as an optional pilot in specific hazardous or repetitive tasks.

### Gaps
- No published cost-per-sample comparison of robotic vs manual sampling in tropical exploration.
- Actual Malaysian field-technician day rates and contractor auger-hole costs (RM/m) not found.
- Robot maintenance/failure rates in high humidity, heat and rain not quantified.
