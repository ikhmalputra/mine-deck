# Robot Fleet for Real Deep Sampling (10-30 m) in Tropical Clay and Weathered Granite: Drone + Scout Rover + Autonomous Augering/Probing Rig

Research date: 2026-12-06. Scope: an engineering path for a startup to build a fleet (drone scout, light scout rover, heavy autonomous sampling rig) that genuinely reaches 10-30 m in Malaysian residual clay and granite saprolite (ionic-adsorption-clay REE profiles, gold in saprolite). This builds on the earlier notes `Malaysia jungle discovery and mining app/ground_rover_probe.md` (reaction-force arithmetic, robot platforms, geophysics) and `Pahang Mining Corporation POC research/scout_rover_design.md` (scout BOM, Geoprobe 54LT/6712DT/7822DT specs, Pionjar/Winkie/Shaw man-portable kit, Lone Star LSGT). Those facts are not repeated here unless needed for a calculation.

Method note: web search worked, but direct page fetches to geoprobe.com, techcrunch.com and majordrilling.com were blocked by this session's network policy. Findings from those sites come from search-engine extracts of the pages. They should be re-checked against the primary page before being used in a pitch or design review. Statements marked **UNVERIFIED** are background engineering knowledge without a source found in this session. Statements under "Inferences" are engineering estimates made from the cited figures.

---

## 1. Reaction force: anchors, rig mass, and how much hold-down a light rig can really get in clay

### Takeaway
Reaction force is solvable for a 1-3 t robot rig. The industry already does it: Geoprobe CPT and direct-push rigs screw 10-inch helical earth anchors in with their own auger head and pin the mast foot to them through a bridge beam. With that setup Geoprobe quotes 15-20 t of push from tracked rigs weighing 3-4 t. The bigger design insight is that **rotary augering needs torque far more than thrust**. Torque can be reacted by track friction plus anchors, so the robot does not need to be heavy if it anchors itself before every hole.

### Cited Findings
- Geoprobe states a suitable reaction force must balance the rig's push capacity. The 3230DT gets part of it from its own weight and adds earth anchors. A second **10-inch-diameter anchor is installed ~30 in from the first**, an **anchor bridge beam** is placed over both anchors and onto the drill mast foot, and two anchor pinning brackets secure the mast for pushing. — [Geoprobe 3230DT CPT](https://geoprobe.com/3230dt-cpt); [Geoprobe anchoring systems](https://geoprobe.com/anchoring-systems) (search extract; page fetch blocked)
- On the Geoprobe 7822DT, anchors are installed **with the augerhead** to provide reaction for the **up to 15 tons of push** typical of that platform. The 2060CPT uses a hydraulic push clamp/press with **up to 20 tons** of downforce. CPT is advanced at the **2 cm/s** rate of ASTM D5778 under automatic feed control. — [Geoprobe 7822DT CPT video page](https://geoprobe.com/videos/geoprobe-7822dt-cone-penetration-testing-cpt); [Geoprobe CPT platforms](https://geoprobe.com/videos/geoprobe-cpt-platforms) (search extracts)
- The torque-to-capacity relation for helical anchors, Q_ult = K_t × installation torque, was published by **Hoyt & Clemence (1989)** from nearly **100 tests at 24 sites** on shafts of **1.5-3.5 in**, all in tension. K_t is empirical and mainly a function of shaft diameter, falling as the shaft gets larger. — [Hubbell/Chance: origin of K_t](https://blog.hubbell.com/en/chancefoundationsolutions/origin-and-development-of-the-torque-correlation-kt-factor); [Geoengineer: history of K_t](https://geoengineer.org/news/history-of-torque-correlation-kt-factor)
- Later studies found **compression capacity sometimes >30% higher than tension**, although practice applies one factor to both. Published ICC-ES AC358 K_t values **underestimate capacity at low torque and overestimate it at high torque**. — [Geoengineer](https://geoengineer.org/news/history-of-torque-correlation-kt-factor); [Capacity-to-torque from full-scale tests (CiNii record)](https://cir.nii.ac.jp/crid/1360302869440461696)
- The principle that larger installation torque implies larger capacity is used as a field check (NSF-funded study). — [par.nsf.gov 10161619](https://par.nsf.gov/servlets/purl/10161619)
- Helical uplift in clay can need **displacement up to ~0.2 × helix diameter** to mobilise full capacity. — [Uplift behaviour of helical anchors in clay (ResearchGate)](https://www.researchgate.net/publication/262563436_Uplift_behaviour_of_helical_anchors_in_clay)
- Capacity rises with embedment depth, helix diameter and closer helix spacing (FE/centrifuge). — [Multiplate helical anchors in clay (ResearchGate)](https://www.researchgate.net/publication/269825217_Ultimate_Uplift_Capacity_of_Multiplate_Helical_Type_Anchors_in_Clay)
- Under inclined load, capacity depends on where the load is applied, with an optimum at ~0.625 of anchor length. — [ASCE JGGE 2022, 10.1061/(ASCE)GT.1943-5606.0002870](https://ascelibrary.org/doi/abs/10.1061/(ASCE)GT.1943-5606.0002870)
- Design methods are cylindrical shear and individual bearing, and CPT correlations for clay/silty clay exist for design. — [Perko, Helical Piles: A Practical Guide (excerpt PDF)](https://istasazeh-co.com/wp-content/uploads/2022/10/Helical-piles-A-Practical-Guide-to-Design-and-Installation-part1.pdf)

### Inferences
- **Order-of-magnitude anchor capacity in Malaysian residual clay** (individual-bearing estimate, Q ≈ A_helix × N_c × s_u, with N_c ≈ 9): a 250 mm (10 in) helix has A ≈ 0.049 m². With undrained strength s_u ≈ 50-100 kPa (stiff residual clay; **UNVERIFIED** typical range), one helix gives ≈ 22-44 kN. Two anchors, each with one or two helices at 1.5-2.5 m depth, therefore give **~45-150 kN of hold-down**. That is comparable to Geoprobe's quoted 15-20 t (147-196 kN) push range. Very soft wet topsoil or loose sandy saprolite will be at the low end, so measure installation torque on every anchor and use it as an on-line capacity check (K_t logic).
- **Self-anchoring robot design:** the rig's own rotary head installs 2-4 helical anchors (1.5-2.5 m) through outrigger feet or a bridge beam, then drills between them. This copies the Geoprobe procedure and is easy to automate because anchor installation is just a short augering job with a torque-limit stop. Allow 10-20 min of anchoring per hole (inference).
- **Torque reaction without anchors:** a tracked rig resists yaw roughly like μ·W·(track length/4). For W = 25 kN (2.5 t), μ ≈ 0.4-0.5 on wet clay and track length ≈ 2 m, the result is ~5-6 kN·m before it slews. For W = 10 kN (1 t), it is ~2-2.5 kN·m. Anchors pinned to the mast foot also resist torque through their lateral capacity, so a 1-1.5 t robot with anchors can credibly run a 3-5 kN·m auger head.
- **Pull-back is the hidden design load.** Retrieving 20-30 m of auger flight or rods stuck in sticky clay needs pull ≥ push. Geoprobe rigs are rated 48,000 lbf pull vs 36,000 lbf push (earlier notes). The anchors carry this load as compression on the mast foot, which suits helical anchors (compression ≥ tension).
- **Saprolite-specific risk (UNVERIFIED background):** weathered granite profiles contain **corestones** (unweathered granite boulders) and quartz veins that cause refusal in direct push and augers. The rig needs a fallback mode (percussion, sonic, or short diamond-core run) or must accept "refusal depth" as a logged outcome.

### Gaps
- No rated reaction capacity for Geoprobe anchors was obtained (page fetch blocked). Ask Geoprobe directly, or run pull tests.
- No published s_u / SPT-N profiles for Pahang residual granite soils were found in this session. These are needed to size anchors; local SI reports (JKR, consultants) are the likely source.
- The commonly quoted K_t ≈ 33 m⁻¹ (10 ft⁻¹) for small square shafts could **not** be confirmed in this session. Use AC358 tables or manufacturer data.

---

## 2. Which penetration method to 10-30 m: rotary auger vs direct push vs sonic vs percussion vs aircore, and torque/power needs

### Takeaway
Use different methods for different depths. (a) **0-10/15 m:** solid-stem or hollow-stem augering, or dual-tube direct push, in clay, on a 1-2.5 t anchored robot rig with 3-5 kN·m. (b) **15-30 m:** standard hollow-stem auger rigs use 12-16 kN·m and 100-130 hp (CME-55, Diedrich D-50 class). A compact **sonic** rig (Boart Longyear LS250 MiniSonic: 61-78 m depth, 0.28-0.3 bar ground pressure, container-portable) gives the best continuous core through clay, saprolite and corestones. **Aircore** is the industry's standard cheap regolith-geochemistry method (USD 12-30/m base) but needs a large compressor. For a startup aiming at 30 m, the most credible path is auger-plus-direct-push to ~15 m on its own robot, then a robotised mini-sonic or a contractor rig for 15-30 m.

### Cited Findings
- **CME-55LC:** 130 hp diesel, up to **12,100 ft·lb (~16.4 kN·m)** rotary torque. A low-clearance version is listed at 11,950 ft·lb with feed/retract working in 12 ft headroom. — [The Driller: CME-55LC](https://www.thedriller.com/articles/90792-central-mine-equipment-cme-55lc); [DMT low-clearance listing](https://read.dmtmag.com/i/1471257/1)
- **Diedrich D-50:** 2024+ models give **8,800 ft·lb (~11.9 kN·m)** and 790 rpm max, with a 5-speed transmission. Older articles say 9,100 ft·lb. The brochure snippet mentions a 125-250 ft (38-76 m) rating, context truncated. — [Diedrich D-50 brochure (Environmental Expert)](https://www.environmental-expert.com/downloads/diedrich-model-d-50-all-purpose-drill-rig-brochure-1151522); [The Driller: D-50](https://www.thedriller.com/articles/90584-diedrich-drill-d-50)
- **Small auger torque rule of thumb (blog, not a standard):** a 6-in auger in damp loam needs ~400-800 ft·lb (0.5-1.1 kN·m). A 12-in flight in firm sandy clay loam needs ~2,347 ft·lb (3.2 kN·m). — [Firgelli: post auger torque](https://www.firgelliauto.com/blogs/mechanisms/post-augur)
- Dense clay needs more torque and high-torque planetary drives are recommended. Wet clay "is very gummy and clogs flutes" (forum anecdote). — [Compact Equipment: auger buying tips](https://compactequip.com/attachments/eight-auger-manufacturers-offer-tips-on-buying-operation-and-maintenance/); [TractorByNet forum](https://www.tractorbynet.com/forums/threads/how-much-pto-hp-is-needed-for-an-18-auger.542022/latest)
- **Boart Longyear LS250 MiniSonic:** 61 m / 200 ft with 6-in casing, up to 250 ft (78 m) with 4.75-in (121 mm) casing. Wide tracks with **0.3 bar (4 psi)** ground pressure (0.28 bar in another listing). Fits in a shipping container, with a short-mast option for low overhead. Weight not found. — [Boart Longyear LS250](https://www.boartlongyear.com/?p=19314); [The Driller](https://www.thedriller.com/articles/89990-boart-longyear-introduces-ls250-minisonic); [E&MJ](https://www.e-mj.com/equipmentgallery/sonic-rig-has-small-footprint-superior-flexibility/); [Sigma Plant Finder](https://www.sigmaplantfinder.com/equipment/piling-and-drilling/geotechnical-drilling-rigs/boart-longyear-ls250-mini-sonic/)
- **Aircore:** standard first-pass method for unconsolidated ground and regolith/saprolite. Optimal depth 50-120 m, usually limited to 50-100 m by air pressure, and generally cannot penetrate fresh rock without a hammer. Base rate **USD 12-20/m** (Novo glossary) or **18-30/m** (Novo table). All-in costs with consumables, standby, mobilisation and water cartage often reach **double the base rate**. A 2026 article gives USD 12-25/m. — [Novo Resources: Aircore drilling explained (2023)](https://novoresources.com/wp-content/uploads/2023/06/230616_Aircore-Drilling-explained.pdf); [Discovery Alert 2026](https://discoveryalert.com.au/mineral-exploration-drilling-budgets-2026-critical-minerals/)
- Direct-push CPT pushes need 15-20 t of reaction (Section 1). The earlier notes record Geoprobe 6712DT/7822DT at 160 kN push on 2.8-4.3 t chassis.

### Inferences
- **Why torque scales badly with depth:** flight-auger resisting torque grows roughly with (diameter²) × (length of flight in contact with clay). A crude upper bound using adhesion ≈ 0.5·s_u on the flight periphery gives ~0.5-1 kN·m per metre of 150 mm auger in stiff clay, i.e. 10-20 kN·m at 20 m. Real rigs do better because cuttings are not fully sheared along the whole string, but this matches the fact that 30 m hollow-stem work is done with 12-16 kN·m rigs. **Practical consequence:** a 100-110 mm solid-stem auger to 10 m fits a 3-5 kN·m robot. Going deeper needs either a large torque head or a method whose torque does not accumulate with depth (sonic, direct-push dual tube, aircore, wireline core).
- **Method choice for IAC REE + saprolite gold:**
  - *Hollow-stem auger (HSA) + split-spoon/thin-wall sampler through the stem:* depth-registered samples, the hole stays open for downhole probes, and it is well understood by geotechnical contractors in Malaysia. Torque-limited beyond ~20 m in stiff saprolite on small rigs.
  - *Dual-tube direct push (macro-core):* continuous liners, very automatable (no rotation, just push/pull and rod adds). Limited by push force and refusal on dense saprolite/corestones. Realistically ~10-20 m in soft to firm residual clay (inference).
  - *Sonic:* continuous core through clay, saprolite and boulders, with little smear. Best sample quality for REE profiles where the 1-3 m-thick enriched B-horizon matters. Higher capex.
  - *Aircore:* cheapest per metre, but chips mix over each 1 m interval, and the compressor and cyclone make it hard to robotise compactly.
  - *Percussion window sampler (Pionjar class):* cheap, man-portable, ≤6-8 m (earlier notes).
- **Recommended path:** robot rig v1 = anchored rotary + direct-push hybrid, 3-5 kN·m, 60-100 kN push/pull, reaching 10-15 m. v2 = robotise a mini-sonic or HSA head (8-12 kN·m) on a 3-5 t tracked chassis for 30 m on tracks/clearings.

### Gaps
- No published torque-vs-depth data for small augers in tropical residual soils was found. This must be measured; logging it is itself a product (MWD module).
- No price for LS250 MiniSonic or for Malaysian sonic/HSA contractor day rates was found.

---

## 3. Existing autonomous and remote drilling: what the industry already automates (rod handling, multi-rig control, planetary drills, startups)

### Takeaway
Autonomy in drilling is real but concentrated in (a) open-pit blasthole drilling (Sandvik AutoMine Surface Fleet: one operator for >15 rigs, May 2025; cabinless battery-electric concept, Sept 2026) and (b) **rod handling** on exploration rigs (Titeline's autonomous ULT-R68 core rig, Major Drilling's semi-autonomous robotic arm). Earth AI has proved the vertical-integration business model with its own rigs and labs, and NASA/Honeybee have shown autonomous fault-detecting 1 m drills on a rover in the Atacama. No one sells an autonomous 10-30 m regolith sampling robot for jungle. That gap is the startup's opening, and the component technologies exist.

### Cited Findings
- **Sandvik AutoMine Surface Fleet (May 2025):** one operator oversees **>15 i-series surface drill rigs**. "FleetFlex" allows simultaneous control of multiple rigs. Field tests at Boliden Kevitsa (Finland). Rio Tinto multi-site trials via its Perth Operations Centre. Vale Base Metals pathway with **16 AutoMine-ready** drills in Brazil. — [Sandvik news, May 2025](https://www.mining.sandvik/en/news-and-media/news-archive/2025/05/sandvik-introduces-future-of-autonomous-drill-rig-operation-with-automine-surface-fleet); [Mining.com](https://www.mining.com/web/sandvik-introduces-future-of-autonomous-drill-rig-operation-with-automine-surface-fleet)
- **Sandvik autonomous battery-electric concept drill (Sept 2026):** no operator cabin, with the technology meant to scale across the surface portfolio. A DR410i rotary rig was delivered to Mariana Minerals' Copper One (Utah) in early 2026 with AutoMine surface commissioning under way. — [Sandvik news, Sept 2026](https://www.mining.sandvik/en/news-and-media/news-archive/2026/09/sandvik-introduces-autonomous-electric-concept-drill-for-the-future-of-surface-mining/); [Canadian Mining Journal](https://www.canadianminingjournal.com/?p=1003786599)
- **Epiroc:** pursuing "Deep Automation", expanded in 2026 to underground drilling and bolting. No public evidence was found of an Epiroc multi-rig surface equivalent. — [Skillings](https://www.skillings.net/?p=100508)
- **Titeline Drilling (Australia, 2025):** a robotics partnership produced rod handling that can run with or without people present, centred on the **ULT-R68 autonomous core drilling rig**. Its underground rigs drill to 1,200 m NQ. — [Australian Mining Review, Sept 2025](https://australianminingreview.com.au/issue/2025/09/titeline-drilling-automating-the-future-2/); [Titeline technology](https://www.titelinedrilling.com.au/services/technology)
- **Major Drilling USA:** demonstrated a Smart 8 drill with a robotic arm using **magnetic hands-free rod lifting/loading**. Described as semi-autonomous, developed in Utah, and shown alongside drill analytics. — [Major Drilling](https://www.majordrilling.com/major-drilling-usa-demonstrates-new-robotic-rod-handler-and-drill-analytics/); [Mining Magazine](https://www.miningmagazine.com/surface/news-analysis/4403292/major-drillings-robotic-rod-handler-drill-analytics-demonstration)
- A US patent discloses a robotic arm plus rod magazine that grasps and couples drill rods. — [USPTO 12644348](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/12644348)
- **Earth AI:** uses AI targeting, drills with **its own rigs**, confirms metal, then sells proven projects. The company built rigs because it needed to test its predictions. It claims half the cost and a fraction of the time (company claim), and a 75% success rate (company claim). In April 2026 it was reported to be building in-house labs to cut assay turnaround from ~5 months to ~5 days. — [TechCrunch, 29 Apr 2026](https://techcrunch.com/2026/04/29/earth-ai-is-vertically-integrating-the-search-for-critical-minerals/); [TechCrunch, 25 Mar 2025](https://techcrunch.com/2025/03/25/earth-ais-algorithms-found-critical-minerals-in-places-everyone-else-ignored); [Univ. of Utah CMES](https://science.utah.edu/cmes/race-to-mine-minerals/)
- **NASA ARADS (Atacama):** a mobile platform with a **1 m rotary-percussive drill** and a sample-transfer arm (Honeybee Robotics partner). The drill logs and interprets pressure and motor signals to **course-correct on the fly**. A rover with a TRIDENT-lineage Honeybee drill **traversed 50 km and drilled 32 holes to 80 cm**. NASA notes autonomous drilling needs adaptive state estimation and anomaly detection without prior subsurface knowledge. — [NASA ARADS feature](https://www.nasa.gov/feature/ames/ARADS-drill); [Astrobiology paper (PMC10750310)](https://pmc.ncbi.nlm.nih.gov/articles/PMC10750310/); [NTRS ARADS 2022 abstract](https://ntrs.nasa.gov/citations/20220002136); [NTRS COSPAR 2024 Drill AI](https://ntrs.nasa.gov/api/citations/20240006092/downloads/COSPAR24%20Drill%20AI-oral.pdf)
- TRIDENT is a 1 m rotary-percussive Honeybee drill, and one flew on IM-2 (PRIME-1). — [NTRS LSIC 2025 abstract](https://ntrs.nasa.gov/api/citations/20250004164/downloads/LSIC25-Glass_abst2.docx) (search extract; mission outcome not verified here)
- **Oil & gas analog:** Precision Drilling rig PD 868 (ConocoPhillips Montney) was described as the first North American land rig with modular robotic pipe handling. — [ConocoPhillips](https://www.conocophillips.com/spiritnow/story/enhancing-safety-and-efficiency-montneys-automated-drilling-rig/)
- Remote-controlled tracked geotechnical rigs exist: Lone Star LSGT (earlier notes). Chinese and European mini crawlers offer RC walking (Section 7).

### Inferences
- **Copy the automation stack in this order: (1) rod/auger-section handling, (2) automated feed/torque control with stall detection, (3) remote supervision, (4) autonomous tramming between holes.** Rod handling is where industry spent its effort because it is the main injury source and a big time sink. For 1-1.5 m auger sections or 1 m direct-push rods, a carousel magazine of 20-30 pieces on the rig plus a 2-axis gripper is much simpler than Titeline's or Major's arms. Steel rods suit electromagnet grippers, as Major Drilling's magnetic handling shows.
- **Planetary drills supply the control logic, not the hardware.** ARADS-style fault detection (stall, binding, refusal, jamming) from motor current, thrust and rate of penetration (ROP) transfers directly. The 80 cm depth and kg-class masses do not.
- **Business model evidence:** Earth AI shows a startup can own rigs and capture value by proving ground. Its claims are self-reported and should be framed that way.

### Gaps
- No independent data on Earth AI rig design, depth, cost per metre or automation level was found (TechCrunch page fetch blocked).
- No commercially sold autonomous geotechnical/exploration *auger* rig was found. "DrillGPT" was not found in any result, and nothing was found under that name.
- Honeybee's LISTER and other deeper (10 m-class) planetary drill concepts were not retrieved.

---

## 4. Downhole and in-hole sensors, and measurement-while-drilling (MWD)

### Takeaway
Off-the-shelf slim logging probes (~42-45 mm OD) for natural/spectral gamma and magnetic susceptibility fit inside a 100-150 mm auger hole or PVC-lined hole and are designed for mining. XRF and LIBS have been put inside cone penetrometers (US Navy SCAPS, 1990s-2000s), reaching few-ppm heavy-metal limits and ~92-97% agreement with lab ICP. MWD plus ML (torque, ROP, thrust, rpm) now classifies lithology with very high accuracy in mine blastholes. **The rig's own drilling telemetry is the cheapest "downhole sensor"** and should be logged from day one.

### Cited Findings
- **Mount Sopris QL40-GR natural gamma:** 22 × 73 mm Na(Tl)I crystal, for lithology and uranium, ~4.23 cm diameter. A spectral version (QL40-SGR) gives nuclide (K/U/Th) concentrations. — [Geomatrix QL40-GR](https://geomatrix.co.uk/land-products/borehole-logging/borehole-probes/quick-link-probes/q40gra-1000-natural-gamma); [Geomatrix QL40-SGR](https://www.geomatrix.co.uk/land-products/borehole-logging/borehole-probes/quick-link-probes/ql40-sgr/)
- **QL40-HM/MGS magnetic susceptibility:** range **1×10⁻⁵ to 0.5 SI**, resolves strata down to **25 mm**, ~4.5 cm diameter, typically used in mining. Usable in uncased or **PVC-cased** holes but **not steel casing**. — [Geomatrix QL40-MGS](https://geomatrix.co.uk/land-products/borehole-logging/borehole-probes/quick-link-probes/ql40-mgs); [Geostudi Astier](https://www.geostudiastier.it/en/strumento/magnetic-susceptibility-ql40-mgs-2/)
- USGS defines "slim-hole" probes as < 3 in diameter, for mineral and geotechnical use. — [USGS OFR 88-584](https://pubs.usgs.gov/of/1988/0584/report.pdf)
- **XRF cone penetrometer:** a miniature X-ray tube plus detector with apertures and filters in a custom penetrometer pipe section (NRL design). Projected **few-ppm** detection limits for heavy metals in soil, and results within ~10% of NIST certified soils. Limits are set by count rate and signal-to-background. — [Advances in X-ray Analysis: design](https://www.cambridge.org/core/journals/advances-in-x-ray-analysis/article/design-of-an-xray-fluorescence-sensor-for-the-cone-penetrometer/CD82093347091672A64915C21DE25D02); [demonstration](https://www.cambridge.org/core/journals/advances-in-x-ray-analysis/article/demonstration-of-an-xray-fluorescence-sensor-for-the-cone-penetrometer/F0B97BA44971AEC412C41DA894360183); [DTIC ADA278838](https://apps.dtic.mil/sti/tr/pdf/ADA278838.pdf); [US patent 6097785](https://patents.google.com/patent/US6097785)
- **SCAPS field evaluation:** mean accuracy vs lab ICP of **91.7% (XRF), 97% (fibre-optic LIBS), 97% (downhole laser LIBS)** over four site demonstrations. — [FRTR ITSR 319](https://www.frtr.gov/pdf/itsr319.pdf); [CLU-IN TR-1868](https://www.clu-in.org:443/characterization/technologies/pdf/tr1868.pdf)
- **MWD + ML (Mining, Mar 2026):** Random Forest reached **98.45% lithology accuracy**, and RF regression of penetration rate reached R² = 0.83. — [Addy, Anafo & Westman, Mining 2026 (DOAJ)](https://doaj.org/article/70859f40577a4c0a8737fc4e5d4bd4eb); [Virginia Tech thesis](https://vtechworks.lib.vt.edu/items/1a5e1dcd-080f-4d68-9d92-b95c261abea3)
- Adding hole coordinates to MWD inputs improved lithology F1 by **27.97%** (XGBoost, banded iron formation). Low penetration rate indicates harder rock or fracture zones. — [Mining, Metallurgy & Exploration 2025](https://link.springer.com/doi/10.1007/s42461-025-01286-1)
- Typical MWD feature set: ROP, torque, force on bit, bit air pressure, rpm. — [Geosciences 15(3):93 (MDPI)](https://www.mdpi.com/2076-3263/15/3/93)
- Adding drilling-mechanics features cut lithology classification error from 13.5% to 9% (oilfield logging-while-drilling (LWD) data). — [arXiv 1806.03218](https://arxiv.org/abs/1806.03218v1)

### Inferences
- **Sensor deployment pattern for an auger rig:**
  1. *MWD during drilling* (free): torque, thrust/pull, rpm, ROP, hydraulic pressure, vibration (accelerometer on the head) at 10-100 Hz, plus depth from a feed encoder. Train models to flag clay → saprolite → corestone transitions and "refusal ahead". Use these to decide sampling intervals on the fly.
  2. *Through-stem gamma:* spectral gamma works inside steel hollow stems, attenuated but usable (**UNVERIFIED**, a standard practice). K/Th/U ratios track weathering and granite type. Th correlates with monazite/REE-bearing phases in some granites (**UNVERIFIED** locally).
  3. *Open-hole or PVC-lined log after pulling augers:* magnetic susceptibility (not through steel per the vendor), borehole camera, resistivity/moisture. Residual clay holes often stand open briefly, and a 50 mm PVC liner can be dropped in if not.
  4. *XRF/LIBS:* rather than build a downhole XRF (1990s SCAPS shows feasibility but it is bespoke and slow), run **onboard pXRF on sample liners/bags** at the rig (Section 5). A downhole LIBS/XRF probe is a v3 R&D item.
- **Key physics limit for IAC REE:** XRF/LIBS measure *total* REE. The economically relevant *ion-exchangeable* fraction needs a leach (ammonium sulphate) test. A robot can do a field mini-leach plus pXRF/ICP later, but no in-hole sensor measures it (inference, consistent with the earlier notes' "total + leachable" point).
- Light REE (La, Ce, Nd) pXRF detection limits are typically tens of ppm with good counting times (**UNVERIFIED**). That suits screening at IAC grades of a few hundred to a few thousand ppm TREO, but not decision-grade assays.

### Gaps
- No current (2024-2026) commercial XRF-CPT or LIBS-CPT probe was found. The technology appears dormant since SCAPS.
- No published MWD-lithology study for *augers in tropical regolith* was found. All ML results are from blastholes or oilfield rigs.
- Prices for QL40 probes and the MATRIX logger were not found.

---

## 5. Sample retrieval and handling: liners, bagging, chain of custody, splitting, onboard pXRF

### Takeaway
Sample handling is where a robot rig most easily beats a manual crew on *data quality* rather than speed. Every interval can be auto-labelled with depth, GNSS pose and the MWD trace, sealed, photographed and scanned. Few sources specifically describe robotic sample-handling for exploration. This section is mostly engineering design and should be read as a proposal.

### Cited Findings
- Direct-push/CPT practice (Geoprobe dual-tube, macro-core) yields continuous liners. The ARADS rover used a robot arm to transfer drill samples to instruments, an existence proof of automated sample transfer on a mobile drill. — [NASA ARADS](https://www.nasa.gov/feature/ames/ARADS-drill)
- Earth AI built in-house labs to cut assay turnaround from ~5 months to ~5 days, which shows that lab latency, not drilling, is the bottleneck in startup exploration loops. — [TechCrunch, Apr 2026](https://techcrunch.com/2026/04/29/earth-ai-is-vertically-integrating-the-search-for-critical-minerals/)
- Sonic yields continuous core through mixed ground (LS250, Section 2).

### Inferences
- **Design for v1/v2 rig:**
  - Liner-based sampling (direct-push macro-core or a sonic/HSA core barrel with PET/PVC liners). Each 1-1.5 m liner is capped, laser-etched or labelled with a QR/RFID tag that encodes hole ID, from-to depth, pose and time, then photographed (RGB plus optional hyperspectral line scan) on a cradle.
  - Onboard pXRF spot readings every 0.25-0.5 m through a liner window or on a cut face. Store raw spectra, not just results.
  - Sub-sampling: a robotic splitter (rotary or riffle) for auger cuttings at fixed intervals into pre-tagged bags. Duplicates and blanks/CRMs are inserted at QA/QC rates set by PMC's geologists.
  - Chain of custody: tag scan → rig log → scout/drone data mule → field station → lab LIMS. Hash every record, which ties into the app's traceability module.
- The robot's comparative advantage is complete, consistent metadata plus MWD per sample. That makes data "decision-grade" faster and supports audit and royalty checks later in the lifecycle.

### Gaps
- No commercial robotic sample splitter or liner-handling module for small exploration rigs was found in this session.
- No source on RFID survival in wet clay or field-oven conditions was found.

---

## 6. Fleet autonomy: drone scouting, task allocation, adaptive sampling, fleet software

### Takeaway
The fleet logic exists in research: auction-based multi-robot task allocation driven by kriging variance (soil mapping, 2025), and budget-aware distributed informative path planning (IPP). The fleet plumbing exists in open source: Open-RMF fleet adapters on ROS 2. The novel part for this startup is coupling **adaptive sampling** (choose the next hole to maximise information about REE/gold grade and clay thickness) with **expensive, slow drill actions** (hours per hole) and **mobility costs under canopy**.

### Cited Findings
- **Kriging-variance-informed multi-robot task allocation for soil mapping (2025):** introduces a **"Distance Over Variance" (DOV)** bid for auction-based allocation that favours nearby, high-uncertainty sites. Low-variance tasks are thresholded out at creation. The authors note multi-robot soil sampling is **underexplored**, and a ROS simulation was released. — [Robotics 14(6):77, MDPI 2025](https://mdpi.com/2218-6581/14/6/77); [Preprint 202504.2480](https://www.preprints.org/manuscript/202504.2480)
- Multi-robot IPP is NP-hard. Task allocation aware of battery-limited travel distance is central. — [Shamshirgaran dissertation, UC Merced](https://robotics.ucmerced.edu/sites/robotics.ucmerced.edu/files/page/documents/shamshirgaran_dissertation.pdf)
- Distributed MCTS lets each robot choose its next sample location under a budget while communicating with teammates. — [arXiv 2407.18545](https://arxiv.org/pdf/2407.18545)
- A distributed multi-robot sampling planner was field-tested on reef bathymetry with 2-3 robots. — [arXiv 2105.10018](https://arxiv.org/pdf/2105.10018.pdf)
- A Gaussian-process formulation of multi-robot adaptive sampling (iMASP). — [Low, Dolan & Khosla, arXiv 1302.0723](https://arxiv.org/pdf/1302.0723)
- **Open-RMF:** `rmf_fleet_adapter` connects proprietary fleet managers over ROS 2 (`rmf_fleet_msgs`). It has moved to a dispatcher model (`rmf_task`), and idle robots go into a ResponsiveWait mode. Vendor adapters exist (e.g. LionsBot), and a Python `fleet_adapter_template` takes a config file and nav graph. Outdoor use is shown only in a demo indoor-outdoor delivery adapter. — [rmf_fleet_adapter](https://index.ros.org/p/rmf_fleet_adapter/); [rmf_demos_fleet_adapter](https://index.ros.org/p/rmf_demos_fleet_adapter/); [fleet_adapter_template](https://github.com/open-rmf/fleet_adapter_template); [LionsBot adapter](https://github.com/lionsbot-official/fleet_adapter_lionsbot)
- Sandvik's FleetFlex shows commercial "one operator, many rigs" supervision (Section 3).

### Inferences
- **Fleet roles:**
  - *Drone (scout):* LiDAR DTM under canopy, used for trafficability (slope, drainage, gaps) and to plan rig access tracks. Also multispectral imagery for disturbance and illegal-mining monitoring. See the earlier drone note for under-canopy specifics.
  - *Scout rover(s):* cheap, many. Run HVSR (clay thickness), gamma, magnetics and shallow 1 m auger/pXRF. Builds the prior map and carries consumables.
  - *Sampling rig(s):* few, expensive, slow. Execute 10-30 m holes chosen by the planner.
- **Planner design:** a two-level adaptive-sampling loop.
  1. A geostatistical/GP model of target variables (clay thickness from HVSR, TREO, Au pathfinders) with uncertainty.
  2. Utility = expected information gain or expected value of information on a go/no-go decision, divided by cost (tramming time from the DTM-based cost map, drilling time predicted from MWD/HVSR, risk of refusal).
  3. Scouts are cheap and allocated greedily with DOV-like bids. Rig holes are selected by a slower, human-approved batch planner because each hole costs hours. The geologist (PMC) approves the batch.
  This adds value at the "decision" level, which matches the user's "no mindless mining" goal.
- **Software plumbing:** use ROS 2 per robot. Open-RMF is designed for building-scale traffic (nav graphs, doors, lifts), so for an outdoor geo-fleet use only its task-dispatch/fleet-adapter concepts or write a thin custom dispatcher. Do not adopt its full traffic-schedule stack. The fleet links over intermittent comms (mesh radio, Starlink at the field station), so the dispatcher must tolerate disconnected operation: robots carry their task queue and safe-stop rules locally.

### Gaps
- No field deployments of multi-robot *drilling* fleets with adaptive sampling were found, only simulation and soil-surface studies.
- No source quantifying Open-RMF performance outdoors or over intermittent links was found.

---

## 7. Platform sizing, power and jungle transport for 10 m, 20 m and 30 m

### Takeaway
Three sizes cover the depth range. **10 m:** a 1-1.5 t anchored robot (15-30 kW, 3-4 kN·m, 50-60 kN pull), plausibly battery-electric. **20 m:** a 2-3 t rig (35-50 kW, 4-8 kN·m, ~60-100 kN, anchors), like the QualiSPT-LC/Emci-300 mini crawlers (1.5-2.5 t, 22-37 kW, RC tracks). **30 m:** a 3-5 t diesel-hydraulic or hybrid (60-100 kW, 8-16 kN·m) rig, or a mini-sonic. These are track/clearing machines. True off-track jungle access at 30 m means modular, helicopter- or winch-moved rigs, which is how man-portable diamond rigs already work.

### Cited Findings
- **Mini crawler SPT/auger rig (QualiSPT LC-type listing):** self-propelled crawler, rotary/auger plus SPT, **37 kW**, **6,000 daN (60 kN)** clamping force, **332 daN·m (3.32 kN·m)** break-out torque, **230 mm rubber tracks**, **2,500 kg**, optional remote-control walking. Depth and price not listed. — [World of Test listing (PDF)](https://www.worldoftest.com/print/pdf/node/5647) (attribution per search extract)
- **Emci 300:** 30 hp (~22 kW), **1,500 kg**, variable-width rubber-track crawler with remote control. — [DirectIndustry: Emci 300](https://directindustry.com/prod/emci/product-62831-404923.html)
- **HD-C20:** crawler rig, 20 m depth, 540 N·m swivel, remote or manual. — [TradeIndia HD-C20](https://www.tradeindia.com/products/hd-c20-crawler-drilling-rig-3044242.html)
- A Chinese SPT/soil-sampling rig marketplace listing shows a **USD 6,400 "reference price"**, 20 t lift, remote control, 0-30 m. Low reliability: a marketplace figure, not a quote. — [Bestsuppliers listing](https://bestsuppliers.com/products/fmvc3dl9sdpp/fully-automatic-hydraulic-drill-geotech-spt-test-soil-sampling-drilling-rig-for-sale)
- Larger "30 m" Chinese rotary rigs (SDLQ LQR-130, 100 kN·m) are piling-class, not mini rigs. — [Made-in-China LQR-130](https://shandongliqiang.en.made-in-china.com/product/GxepjsVOACRU/China-SDLQ-LQR-130-30m-Small-Rotary-Drilling-Rig-ndash-Geotechnical-Engineering-Projects.html)
- 30 m-class HSA rigs: CME-55LC 130 hp / 16.4 kN·m. D-50 8,800 ft·lb (Section 2). Geoprobe 6712DT 2.8 t / 160 kN push. 7822DT 3.7-4.3 t (earlier notes).
- LS250 MiniSonic: container-portable, 0.28-0.3 bar ground pressure (Section 2).
- Earlier notes: the Geoprobe 54LT is 1.1 t and 0.88 m wide. Man-portable Winkie/Shaw diamond drills reach 20-100+ m in rock with modest torque.

### Inferences
- **Sizing table (engineering estimate, to validate by test):**

| Target | Mass | Power | Rotary torque | Push / pull | Method | Anchors | Access |
|---|---|---|---|---|---|---|---|
| 10 m | 1.0-1.5 t | 15-30 kW | 3-4 kN·m | 40 / 60 kN | 100-110 mm solid-stem auger + dual-tube push | 2 × 250 mm helical | 1.0-1.2 m wide; skid trails, plantation rows |
| 20 m | 2-3 t | 35-50 kW | 5-8 kN·m | 80 / 100 kN | HSA 3.25" ID or push + auger hybrid | 2-4 helical | 1.3-1.6 m; logging tracks |
| 30 m | 3-5 t | 60-100 kW | 10-16 kN·m | 120 / 200 kN | HSA (CME-55 class) or mini-sonic | 4 helical or mass | 1.8-2.2 m; tracks/clearings, low-loader |

- **Battery-electric vs diesel-hydraulic:** a 10 m hole at ~15 kW average over ~1.5-2 h of rotation, push and rod handling needs ~25-30 kWh. With tramming and anchoring, plan ~40-60 kWh per hole. A 60-100 kWh LFP pack (~0.5-0.8 t) is feasible for one hole a day, with a diesel genset or hot-swap packs at camp. For 20-30 m (50-100 kW for hours), **diesel-hydraulic or series-hybrid** is the realistic choice in 2026. Electric-hydraulic with a small range-extender gives quiet, low-emission operation near villages and plantations.
- **Jungle transport:** (a) on-track: low-loader + self-tramming. (b) off-track 10 m rig: design it to **break into ≤250-350 kg modules** (power pack, mast/head, track units, rod carousel) that can be winched along a skyline/cableway, sling-loaded by helicopter, or carried by a rover convoy. (c) 30 m off-track: modular diamond/sonic rigs moved by helicopter are standard practice in remote exploration (**UNVERIFIED** for sonic specifically). Clearing a small pad also raises permit and environmental questions (see the regulation notes).
- **Ground pressure in wet clay:** keep below ~0.3 bar (LS250 benchmark) with wide rubber tracks. A 2.5 t rig on 2 × (0.35 m × 1.8 m) of track ≈ 0.19 bar.

### Gaps
- No verified prices for QualiSPT LC, Emci 300, Geoprobe compact rigs or the LS250 were found. Quotes are required.
- No published data on helicopter-portable sonic rigs or skyline transport of drill rigs in Malaysia was found.

---

## 8. Staged development roadmap, costs, test methods, safety standards, and Malaysian partners

### Takeaway
Do not invent the 30 m robot first. **Buy a mini crawler rig, instrument it (MWD), automate rod handling and remote operation, then add autonomy.** Meanwhile, contractors provide 20-30 m holes for calibration. Safety design should follow **ISO 17757:2019** (autonomous earth-moving/mining machines; confirmed 2024) plus ISO 15817 for remote control. Malaysian partners exist in plantation robotics (Meraque, EarthSense with SD Guthrie, UTM work with Sime Darby Plantation) and in the Penang/Kulim automation cluster (earlier notes).

### Cited Findings
- **ISO 17757:2019:** autonomous and semi-autonomous earth-moving machinery (ISO 6165) and mobile mining machines, surface or underground. Covers safety of machines, systems and infrastructure over the life cycle: stop systems, warnings, braking/steering, positioning (POSE), digital terrain maps and navigation. **Excludes remote control (ISO 15817)**. Edition 2 (2019) was reviewed and confirmed in 2024. Its principles can be applied to other autonomous machines on worksites. Price CHF 181. One AFNOR listing says "cancelled", which conflicts with ISO's page. — [ISO 17757](https://www.iso.org/standard/76126.html); [BSI](https://knowledge.bsigroup.com/products/earth-moving-machinery-and-mining-autonomous-and-semi-autonomous-machine-system-safety/tracked-changes); [AFNOR](https://www.boutique.afnor.org/en-gb/standard/iso-177572019/earthmoving-machinery-and-mining-autonomous-and-semiautonomous-machine-syst/xs133558/130937)
- General mobile machine safety is in ISO 20474 and ISO 19296 (related, per ISO abstract). — [ISO 17757 page](https://www.iso.org/standard/76126.html)
- **Malaysian plantation robotics:** Meraque's **RACE** AGV (Robotic Agro in Complex Environment, 2022) for fertiliser spraying in oil palm. **EarthSense** expanded to Malaysia in 2023, deployed with **SD Guthrie** (ex-Sime Darby Plantation), and targets Asia expansion by 2026. SD Guthrie runs an autonomous mechanical "buffalo" grabber (2024). UTM researchers worked with Sime Darby Plantation to test a device (date unclear). — [Business Today MY](https://www.businesstoday.com.my/2022/08/08/meraque-reveals-race-malaysias-first-plantation-autonomous-ground-vehicle-agv/); [AgTechNavigator, Apr 2025](https://www.agtechnavigator.com/Article/2025/04/02/earthsense-aims-to-transform-commercial-palm-oil-farming-with-ai-powered-bots); [Bloomberg, Jun 2024](https://www.bloomberg.com/news/articles/2024-06-29/farm-robots-help-plug-worker-shortage-in-malaysian-palm-oil); [Malaysiakini](https://www.malaysiakini.com/news/638677)
- Aircore contractor benchmark: USD 12-30/m base, ~2× all-in (Section 2).

### Inferences
- **Staged roadmap (costs are rough estimates, UNVERIFIED, for planning only):**
  - **Stage 0 (months 0-3): data and calibration.** Contractor HSA/aircore/sonic holes (10-30 m) at 5-10 sites chosen from HVSR/scout data. Log MWD manually or with a clip-on sensor kit (pressure transducers, encoder, IMU) on the contractor rig. Output: ground-truth profiles and first MWD dataset. Cost: contractor metres (aircore-class benchmark USD 12-30/m base ×2; sonic/HSA higher) plus a sensor kit of ~USD 5-15k.
  - **Stage 1 (months 3-9): "Rig-in-the-loop."** Buy a mini crawler rig (Chinese/European 1.5-2.5 t, RC walking, 3-5 kN·m) and retrofit: electro-hydraulic proportional valves on CAN, an MWD logger, a helical-anchor kit with bridge beam, e-stops, a geofence and remote supervision. The target is 10-15 m holes with a 2-person crew and automated feed. Cost: rig (very wide range, USD ~10k marketplace to ~100k+ European; quotes needed) plus ~USD 50-150k engineering.
  - **Stage 2 (months 9-18): automated rod/liner handling plus sample module.** Carousel magazine, gripper, liner capping/tagging, onboard pXRF cradle. Target: one operator supervising 2 rigs (Sandvik's model at small scale). Autonomous tramming between pegged holes on tracks using the scout's GNSS/LIO stack. Formal safety case referencing ISO 17757 (autonomy) and ISO 15817 (remote control). Cost: ~USD 0.3-0.8M including two rigs.
  - **Stage 3 (months 18-36): 30 m capability and fleet.** A 3-5 t HSA or mini-sonic robotic rig (partner with an OEM rather than design from scratch), adaptive batch planner, scout-rig fleet dispatch, modular transport for off-track sites. Cost: ~USD 1-3M.
- **Test methods (proposal):**
  - Anchor pull tests in local residual clay vs installation torque (build a site K_t).
  - Torque/thrust vs depth curves per method and soil grade.
  - Sample recovery % and depth registration error vs contractor holes.
  - Twin holes (robot vs contractor) with lab assays for bias.
  - Refusal-detection true/false-positive rates from MWD.
  - Rod-handling cycle time and failure rate over 1,000 cycles.
  - E-stop latency and comms-loss behaviour (per ISO 17757 stop-system themes).
  - Rain/IP and 35 °C endurance.
- **Safety architecture:** an exclusion zone around the rotating string (no humans within the mast radius during rotation), a safety PLC independent of autonomy compute, and dual-channel e-stops (local plus remote). Torque-limit and overpull interlocks. Wildlife and person detection before tramming. **UNVERIFIED:** EN 16228 (drilling and foundation equipment safety) is the likely European machine-safety reference for the rig itself and should be checked. ISO 13482 (personal care robots) is **not** applicable.
- **Partners (inference):** plantation robotics firms (Meraque, EarthSense/SD Guthrie) bring tropical ruggedisation and estate access, and plantation tracks are ideal test grounds. University labs (UTM's plantation robotics ties; USM not found in this session) for autonomy R&D. Local geotechnical SI contractors for rigs, crews and calibration holes. A drill OEM (Chinese mini-crawler maker for low cost, or Geoprobe/Boart Longyear for quality) for co-development.

### Gaps
- No USM robotics lab or Penang/Kulim firm specifically working on drilling automation was found.
- Malaysian regulations specific to autonomous machines (DOSH/JKKP) were not researched here. See the regulation notes, and check with DOSH.
- All roadmap costs are estimates. No verified quotes were obtained in this session.
- Open question flagged for the report writer: whether an ISO 17757 safety case is required or only best practice in Malaysian exploration (not mining production) settings. No source was found.
