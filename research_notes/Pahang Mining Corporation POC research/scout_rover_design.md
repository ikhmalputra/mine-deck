# Scout Rover Prototype for Mineral Exploration in Malaysian Tropical Terrain: Design, BOM, Build/Test Plan, and the Heavy Auger/Probe Rig Path

Research date: 2026-12-06. Prices are vendor or reseller listings found in search results on this date. Most are not official list prices, they often conflict, and they are marked as such. Several vendor sites (global.agilex.ai, cnx-software.com) could not be fetched from this session's network, so some figures come from search-result summaries of those pages rather than full-page reads. Earlier notes (`Malaysia jungle discovery and mining app/ground_rover_probe.md` and `field_sensing_ree_gold.md`) already cover sensor physics (GPR fails in wet clay, HVSR suits regolith thickness, pXRF limits, the push-force problem) and are not repeated here, except where a figure is needed for design or BOM.

Context from the session memory note (not a web source): the first client is Pahang Mining Corporation (PMC). It is a 6-month project with a proof-of-concept demo due in about 1 month. The team has software and hardware/robotics engineers but no geologist; PMC supplies geology expertise. The plan is a light scout rover plus a heavy rig. In v1 the heavy rig is limited to tracks and clearings, man-portable kit, or contractors.

---

## 1. Platforms: commercial UGV bases vs DIY tracked chassis for mud, roots and heavy rain

### Takeaway
For plantation edges, logging tracks and forest margins, an IP67 tracked base in the 120 kg payload class (AgileX Bunker Pro / Bunker Pro 2.0, roughly US$13k to US$29k depending on seller) is the best value starting point. It gives about 4-8x the payload of legged robots at a fraction of the price, and tracks suit saturated tropical soil. Legged robots (Unitree B2, Deep Robotics X30) are IP67 and handle slopes and roots better, but they cost US$60k-120k, carry 20-40 kg, and run 2.5-5 h. They make sense as a later "under-canopy" option, not for the 1-month demo. The Clearpath line (Husky A300, Warthog) is still sold after the Rockwell acquisition, but the Husky A300 is only IP54.

### Cited Findings
**Clearpath (Rockwell Automation) status**
- Rockwell Automation completed its acquisition of Clearpath Robotics and its industrial division OTTO Motors on 2 Oct 2023. At the time, management said there would be no consolidation of product lines. — [Rockwell press release](https://www.rockwellautomation.com/en-cz/company/news/press-releases/Rockwell-Automation-completes-acquisition-of-autonomous-robotics-leader-Clearpath-Robotics-and-its-industrial-offering-OTTO-Motors.html); [IEEE Spectrum](https://spectrum.ieee.org/clearpath-robotics-acquired)
- On 30 Oct 2025 Rockwell began building OTTO AMRs at its Milwaukee HQ. Clearpath/OTTO continue producing in Ontario. — [Rockwell press release](https://www.rockwellautomation.com/en-ca/company/news/press-releases/First-Autonomous-Mobile-Robots-Roll-Off-the-Line-at-Rockwell-Automations-Milwaukee-Headquarters.html)
- Husky A300 launched 15 Oct 2024 as the successor to Husky A200, aimed at agriculture, mining, inspection and academia. — [Robotics & Automation News](https://roboticsandautomationnews.com/2024/10/17/clearpath-robotics-launches-new-version-of-husky-mobile-robot/86379); [The Robot Report](https://www.therobotreport.com/a300-clearpath-robotics-discusses-development/)
- Husky A300 specs: 100 kg max payload (Husky AMP variant 81 kg), IP54, ~80 kg weight, 2.0 m/s, ROS 2 based. Runtime is 4 h standard / 8 h upgraded / 12 h extended per MyBotShop docs; other sources say up to 12, 18 or 24 h depending on battery. — [MyBotShop docs](https://docs.mybotshop.de/projects/robot_a300/html/overview.html); [Environmental Expert (Husky AMP)](https://www.environmental-expert.com/products/clearpath-model-husky-amp-autonomous-mobile-platform-device-1178737); [RoboticsCenter](https://www.roboticscenter.ai/ar/store/product/clearpath-robotics-clearpath-husky-a300)
- Husky A300 price: €27,000 incl. French VAT (one EU reseller). — [Generation Robots](https://www.generationrobots.com/en/404267-husky-a300-ugv-mobile-base-1809.html)
- Warthog: still in Clearpath's 2026 product navigation, with a Clearpath post dated 4 Mar 2026 ("Warthog: A Rugged Platform for Industrial Automation"). Resellers say "contact for availability". No end-of-life notice was found. — [Clearpath blog 2025](https://clearpathrobotics.com/blog/2025); [pulse.bot aggregator](https://www.pulse.bot/robotics/news/warthog-a-rugged-platform-for-industrial-automation-2b7d651a-1199-4a25-b019-47a286aebbb5); [RoboticsCenter](https://www.roboticscenter.ai/store/product/clearpath-robotics-clearpath-warthog-ugv)

**AgileX (tracked / wheeled)**
- Bunker Pro: IP67, 120 kg payload, 150 kg weight, 48 V 60 Ah battery, 1.5 m/s unloaded (Trossen docs). The AgileX Bunker Pro 2.0 page gives 120 kg payload and 1.5 m/s but 225 kg weight. One reseller says 110 kg payload. — [Trossen docs](https://docs.trossenrobotics.com/agilex_bunker_pro_docs/specifications.html); [AgileX (via search summary)](https://global.agilex.ai/products/bunker-pro); [RoboticsCenter](https://roboticscenter.ai/store/product/agilex-bunker-pro)
- Bunker Pro prices conflict widely: US$28,600 (RoboticsCenter, backorder); US$12,999 (2.0, aggregator listing); £15,136 sale / £18,163 list (RoboSavvy, 2.0); €22,200 incl. VAT (Generation Robots, 2.0). — [RoboticsCenter](https://roboticscenter.ai/store/product/agilex-bunker-pro); [theresanaiforthat](https://theresanaiforthat.com/robot/bunker-pro-2-0/); [RoboSavvy](https://robosavvy.co.uk/agilex-bunker-pro-2-0.html); [Generation Robots](https://www.generationrobots.com/en/403693-tracked-mobile-robot-bunker-ugv.html)
- Bunker Pro 2.0 was announced as a "reinforced tracked chassis for extreme terrain". — [ROS Discourse](https://discourse.openrobotics.org/t/new-release-bunker-pro-2-0-reinforced-tracked-chassis-for-extreme-terrain-and-developer-friendly-integration/49275)
- Bunker Mini 2.0: IP67, payload 25 kg or 35 kg (sources conflict), ~55 kg, 1-1.5 m/s, climbing <30° unloaded. Prices: US$6,500 (RobotLAB), US$6,280-8,280 (RoboticsCenter), €9,360 incl. VAT, £5,914. — [Trossen docs](https://docs.trossenrobotics.com/agilex_bunker_mini_docs/specifications.html); [RobotLAB](https://www.robotlab.com/store/bunker-mini/); [Generation Robots](https://www.generationrobots.com/en/403915-bunker-mini-tracked-mobile-robot.html); [RoboSavvy](https://robosavvy.co.uk/agilex-bunker-mini-2-0.html)
- Scout 2.0 (wheeled): 50 kg payload, IP22 (optional IP44/IP64), US$14,190 (RobotLAB). — [RobotLAB](https://www.robotlab.com/store/scout-2-0/); [Trossen](https://www.trossenrobotics.com/scout-2-0)

**Legged**
- Unitree B2 (official page): standing load ≥120 kg, continuous walking load >40 kg, IP67, slope >45°, 60 kg with battery. Endurance: 5 h unloaded / 4 h with 20 kg (The Robot Report); 4-6 h, 2,250 Wh (retailer). Weston Robot's guide is more conservative: <45° slope at low speed, <30° at high speed. — [Unitree B2](https://www.unitree.com/b2); [The Robot Report](https://www.therobotreport.com/unitree-b2-quadruped-industrial-inspection/); [Weston Robot](https://westonrobot.github.io/docs-legacy/robot_user_guide/unitree/b2.html)
- Unitree B2-W (wheel-legged): IP67, ~85 kg, 2,250 Wh/58 V, 225 mm pneumatic wheels, ~20 km/h. Payload is most consistently 40 kg walking. Retailer prices range from US$88,900 to US$118,800 (also £56,999; one out-of-stock listing at US$180,000). — [Unitree B2-W](https://unitree.com/mobile/b2-w); [RobotShop](https://www.robotshop.com/products/unitree-b2-w-wheeled-robotic-dog); [Stemfinity](https://stemfinity.com/collections/robotics-technology/products/b2-w-kit); [Top3DShop](https://top3dshop.com/product/unitree-b2-w-quadruped-robot); [Scan](https://www.scan.co.uk/products/unitree-b2-w)
- Deep Robotics X30 / X30 Pro: IP67, 56/59 kg, ≥4 m/s, slope ≤45°, step ≥20 cm, operating temperature -20 to 55 °C, endurance 2.5-4 h; X30 Pro payload 20 kg. Prices: US$63,000 list (X30 Pro, Maverick Drone), US$85,000 (AIFIT), €95,568 incl. VAT (Generation Robots). — [AIFIT spec table](https://aifitlab.com/products/deep-robotics-x30-robot); [Maverick Drone](https://www.maverickdrone.com/collections/land/products/deep-robotics-x30-robot-dog); [Generation Robots](https://www.generationrobots.com/en/404277-x30-quadruped-robot.html); [Deep Robotics](https://deeprobotics.cn/en/index/x30.html)
- Boston Dynamics Spot: commonly quoted base about US$75,000, though BD sells on quote only. IP54. — [Standard Bots](https://standardbots.com/articles/spot-robot); [RoboticsCenter comparison](https://www.roboticscenter.ai/blog/spot-vs-go2-price-comparison). Earlier notes: 14 kg payload, ~60-90 min runtime, -20 to 45 °C. — [BD Spot specs](https://support.bostondynamics.com/articles/Knowledge/Spot-Specifications-49916)
- Unitree Go2 EDU: US$3,790 (EDU+ US$5,490). IP rating is unclear: one comparison lists IP54 for Go2 Pro, and others say it has no formal rating. — [RoboticsCenter price guide](https://www.roboticscenter.ai/blog/robot-dog-price-guide); [Robozaps Go2 review](https://blog.robozaps.com/b/unitree-go2-review)
- ANYmal C (earlier notes): 50 kg, 10 kg payload, ~80 min walking. — [ESA ASTRA 2022](https://robotics.estec.esa.int/ASTRA/Astra2022/43_arm-43-9-Arm-Philip.pdf)

**Tracks vs wheels in tropical mud**
- Bekker-style terramechanics: low ground pressure matters mainly in soft soil, and tracks cross soft terrain with less slip. Wheels are more agile but have higher ground pressure. — [DTIC ADA460934](https://apps.dtic.mil/sti/pdfs/ADA460934.pdf)
- Defence trade press (2026) says wheeled UGVs "bog down and spin out in saturated tropical soils and deep mud", while tracked platforms spread weight. Drawbacks of tracks are cost, speed and maintenance. Not peer-reviewed. — [Defence Connect 2026](https://defenceconnect.com.au/digital-magazine/2026/dc-land-2026/ed1-choosing-the-right-uncrewed-ground-vehicle-for-the-job)
- Malaysian researchers converted an ATV into a wheeled UGV because "existing commercially available robots are unsuitable" for oil palm environments. — [Malaysiakini / MPOB-related coverage (search summary)](https://www.malaysiakini.com/news/631279); [MPOB POEB](https://palmoilis.mpob.gov.my/publications/POEB/poeb142-athif.pdf)

**DIY tracked chassis**
- A generic Chinese "mini rubber track carrier crawler transporter dumper" is listed on Alibaba at US$5,500 (1-2 sets) / US$4,000 (3+). Payload and drive type are unstated. A Merlo M500 tracked carrier is rated 500 kg load, 230 kg unladen (no price). A used tracked mini-dumper is listed at €18,500 EXW. — [Alibaba listing](https://www.alibaba.com/product-introduction/Mini-rubber-track-carrier-crawler-transporter_60745867593.html); [ArchiExpo Merlo](https://www.archiexpo.com/prod/merlo/product-3886-2574029.html); [Machineseeker](https://www.machineseeker.nz/crawler-dumpers/ci-1704)

### Inferences
- **Recommended Month-1 base: AgileX Bunker Pro (2.0).** It is IP67 (the only sub-US$30k tracked base in this set with immersion-grade sealing), has a 120 kg payload, a 48 V/60 Ah (~2.9 kWh) battery, and a ROS driver ecosystem. Budget US$15-29k landed. The battery energy is computed from the cited 48 V × 60 Ah; runtime under jungle load is not sourced.
- **Bunker Mini 2.0 (~US$6-9k)** makes a cheap second unit or a software/simulation twin. Its <30° unloaded climb and 25-35 kg payload are marginal for a full sensor mast plus auger.
- **Husky A300 (IP54)** is splash-rated only. Heavy tropical rain and puddle fording are a risk without extra sealing, so prefer Bunker for the field.
- **Legged (B2 / X30)** is the right tool for steep (>30°) root-covered slopes under canopy, where tracks lose traction or tip. At US$63-120k it should be a Month 4-6+ add-on, rented or loaned if possible. Go2 EDU (US$3.8k) is useful for demos and software but not for field payloads or rain.
- **DIY tracked carrier** (Alibaba rubber-track dumper, ~US$4-5.5k) is the route to a 300-500 kg "mule" for the heavy rig path (Section 7). Expect to replace the controls with drive-by-wire (motor controllers + CAN + e-stop), which is real engineering effort.
- Tracks over wheels for laterite tracks and plantation edges: clay mud packs into wheel treads, and tracks keep ground pressure low on soft fill. This is consistent with the Bekker and defence-press sources. Tracks shed less well on rattan and vines, so add front deflectors and track guards.

### Gaps
- Deep Robotics Lite3 specs and price were not found in this session.
- No source gave measured endurance for Bunker Pro under payload in mud or heat, or its wading depth or slope rating. The AgileX page could not be fetched (network blocked).
- No peer-reviewed tropical-rainforest field trial of any of these platforms was found (also noted as a gap in earlier notes).
- No Warthog price or IP rating was retrieved. UNVERIFIED (background knowledge): Warthog is amphibious, ~280 kg payload class, six-figure USD.

---

## 2. Sensor payloads: what to carry, prices, and integration constraints (HVSR, gamma, magnetics, XRF/sampling, soil sensors, cameras, small auger)

### Takeaway
The scout's main payloads should be (a) a 3-component HVSR seismometer that the rover places on or into the ground and leaves still for about 15-40 min per station, (b) a gamma spectrometer for Th/U/K context, (c) a magnetometer on a non-magnetic boom or tower at least ~1.2 m from motors, (d) cameras plus lidar, and (e) a 0-1 m hand or mini auger for sample collection, done by people in v1. pXRF runs on collected and dried samples, not on the move. The cheapest credible HVSR sensor is the Raspberry Shake RS3D (~US$955-1,405). The Tromino is the reference instrument, but its price was not found. SmartSolo 3C nodes allow "drop and leave" stations with about 30-day batteries.

### Cited Findings
**HVSR (passive seismic)**
- HVSR station recording time: 10-15 min (30-50 windows) for stratigraphic work per the 2009 Tromino user guide; 20-40 min per station in a commercial consultancy's practice (Tromino, 30 min single station); "tens of minutes to an hour" in a COSMOS-based review. — [Ballarat consultancy](https://ballarat-geotechnicalengineering1-vip.pages.dev/hvsr-microtremor-survey); [Tromino Grilla guide (Scribd)](https://www.scribd.com/document/722430777/SEISMOLOG-MT-EN-1); [J Seismology 2021](https://link.springer.com/article/10.1007/s10950-021-10062-9)
- Coupling: poor coupling makes the sensor rock and produces spurious HVSR peaks. Burial is best; otherwise use long tapered spikes. Wind shields made no difference unless coupling was poor, in which case they added noise. Another study buried sensors 2-4 in (5-10 cm) and covered them with a 19 L plastic bucket. — [CSIRO/ASEG 2018](https://publish.csiro.au/ex/ASEG2018ABW8_2A); [PMC8926454](https://pmc.ncbi.nlm.nih.gov/articles/PMC8926454)
- Commercial single-station HVSR service in Australia: AU$2,310-3,700 per survey (indicative service benchmark, not instrument price). — [Ballarat consultancy](https://ballarat-geotechnicalengineering1-vip.pages.dev/hvsr-microtremor-survey)
- BGS uses Tromino for passive seismic surveying. — [BGS Tromino](https://www.bgs.ac.uk/geology-projects/geophysical-tomography/technologies/tromino/)
- Raspberry Shake RS3D: three orthogonal 4.5 Hz geophones, 24-bit, Raspberry Pi based. DIY kit US$954.99, turnkey US$1,134.99, professional/outdoor up to US$1,404.99 (IP67 outdoor version reported at up to US$1,499 in 2023). The shop has an "HVSR, Vs30" category. — [Raspberry Shake shop](https://shop.raspberryshake.org/product-category/rs-3d/); [Professional solutions](https://raspberryshake.org/professional-solutions/); [CNX Software 2023](https://www.cnx-software.com/2023/08/25/raspberry-shake-hat-brings-earthquake-monitoring-to-the-raspberry-pi-sbc/); [HVSR category](https://shop.raspberryshake.org/category/hvsr-vs30)
- SmartSolo IGU-16HR 3C: 5 Hz corner, 24-bit, Li-ion ~30 days at 250 Hz (GPS on, Bluetooth off), 60 days if run overnight only. Can run from 9-36 V external battery (~3.5 days per Ah at 12 V). ~3 GB miniSEED per 30 days. A 2026 note says lithium freight rules are changing and may affect node supply. — [AuSPASS SmartSolo wiki](https://auspass.edu.au/xwiki/bin/view/Instrumentation/SmartSolo%20Nodes); [EarthScope EPIC](https://epic.earthscope.org/content/instrumentation/all-one-systems/smart-solo)

**Gamma spectrometry**
- RS-125/RS-230 are a Radiation Solutions Inc (Mississauga) / Georadis (Czech) joint product. The Georadis GT-32 is sold as the RS-230 in America. No public price; quotes come from RSI or distributors (e.g., Geomatrix). — [RS-125/230 manual (ASEG)](https://www.aseg.org.au/public/200/files/digital-library-files/RS-125%20RS-230_User_Manual%20(GR).pdf); [Geomatrix GT-32](https://www.geomatrix.co.uk/land-products/radiometric/gt-32/)
- Kromek GR1 (CZT): <2.5% FWHM at 662 keV (GR1+ <2.0%), USB output, price on request. — [Kromek GR1](https://www.kromek.com/gr1-gr1a-gamma-ray-spectrometer/); [Mirion GR1 spec](https://www.mirion.com/products/gr1-compact-czt-spectrometer)
- Medusa MS-350: 3×3" (350 mL) CsI crystal, drone-oriented; price behind dealer login. — [SPH Engineering shop](https://shop.sphengineering.com/products/medusa-radiometrics-ms-350-gamma-ray-spectrometer); [Berkeley Nucleonics](https://berkeleynucleonics.com/node/836)

**Magnetometers and rover noise**
- Hay et al. (2018), Husky A200 UGV + GSMP-35U magnetometer: platform noise ±1.97 nT (fourth difference) at 121 cm separation with wheels at full speed (1 m/s). The fix was a raised tower mount away from magnetically susceptible parts. — [J Unmanned Vehicle Systems (sciencegate)](https://www.sciencegate.app/document/10.1139/juvs-2018-0013); [Carleton magnetic surveying](https://carleton.ca/ceser/wp-content/uploads/Magnetic-Surveying.pdf)
- USGS built ATV-towed/mounted magnetometer systems for efficient ground surveys. — [USGS](https://www.usgs.gov/publications/atv-magnetometer-systems-efficient-ground-magnetic-surveying)
- QuSpin QTFM Gen-2 (scalar total-field OPM, <5 pT/√Hz): US$10,000 each (qty 1-3), US$8,500 (4-7), US$8,000 (8+); vector add-on +US$1,500. QuSpin "Magpie" integrated survey package ~US$14,500 guide price. — [QuSpin QTFM Gen-2](https://quspin.com/qtfm-gen-2); [QuSpin Magpie](https://quspin.com/magpie/)
- Bartington Mag690 3-axis fluxgate (analogue, to 1 mT): US$1,140 at reseller GMW. — [GMW](https://gmw.com/?p=1624); [Mag690 datasheet](https://gmw.com/wp-content/uploads/2020/11/Mag690_DS2604-New.pdf)
- Geometrics MagArrow II: 1,000 Hz, GPS-PPS synced, ~1.15-1.2 kg without battery. One reseller lists US$52,999; others say "quote only". — [MagArrow II spec sheet](https://www.geometrics.com/wp-content/uploads/2023/08/MagArrow_II_UAS_SpecSheet_07212023.pdf); [Maverick Drone](https://maverickdrone.com/products/geometrics-magarrow-mk2-magnetometer)
- On drones, motor and electronics EM noise sets the QuSpin SNR. — [Memphis/SPIE](https://digitalcommons.memphis.edu/facpubs/20263)

**XRF, sampling, augers** (sensor limits are in earlier notes)
- pXRF needs soil moisture ≤20% for in-situ analysis (EPA Method 6200). Au LOD is 1-5 ppm, so pXRF cannot see soil gold, only pathfinders (As, Sb, Cu, Pb, Zn, Bi). — earlier notes citing [Springer 2015](https://link.springer.com/article/10.1007/s11368-015-1252-x); [Evident](https://ims.evidentscientific.com/en/insights/can-vanta-portable-xrf-measure-au-less-than-20-ppb)
- AMS mini soil auger kits: ~US$790-1,280, manual, 3-5 m (12-16 ft). — [AMS](https://www.ams-samplers.com/mini-soil-auger-kits/)
- Malaysian IAC-REE practice: hand auger to ~2 m in the B horizon (JMG/GSM). — [GSM / Fauzi et al.](https://gsm.org.my/wp-content/uploads/2023/11/Final-3-Fauzi.pdf)

### Inferences
- **HVSR needs stop-and-couple.** Design an HVSR "drop pod": a linear-actuator or arm that lowers a spiked sensor plate, or pushes a short cone sensor housing 5-10 cm into soil, under a rain/wind cover. The rover must then go "quiet" (motors off, fans down) for 15-30 min. Alternative: the rover carries and leapfrogs several RS3D or SmartSolo nodes, burying each with a small trowel/auger. This turns a 30-min stop into a 2-min drop. Station throughput (inference): ~10-15 stations/day single-sensor; 30-50 with leapfrogged nodes.
- **RS3D (4.5 Hz geophones)** loses sensitivity below ~1-2 Hz. For 5-50 m regolith over granite (Vs ~200-400 m/s in clay/saprolite), f0 = Vs/4h gives ~1-20 Hz. Thick (>40 m) profiles may push f0 below what a 4.5 Hz geophone resolves well. Validate RS3D against a borrowed Tromino or SmartSolo at calibration holes before trusting it. The f0 formula is from earlier notes ([US EPA HVSR](https://epa.gov/environmental-geophysics/passive-seismic-hvsr)); the Vs range is background knowledge (unverified).
- **Magnetometer:** mount on a fibreglass or carbon tower or forward boom ≥1.2-1.5 m from drive motors (the Hay et al. geometry gave ~±2 nT). Log motor currents and heading for compensation. Run a "heading test" (clover-leaf) at a quiet calibration site each day. A Bartington Mag690 fluxgate (US$1.1k) is fine for a first noise characterisation; a QuSpin QTFM (US$10k) is the survey-grade upgrade. MagArrow II is overkill at ~US$53k. Ferrous track pins and steel chassis on a Bunker will be a strong DC offset; characterise rather than assume.
- **Gamma:** a handheld RS-125/RS-230-class unit strapped low (≤0.5 m above ground) and run in stationary 1-2 min counts at each HVSR station is simpler than continuous on-the-move logging. Price must be quoted (see Gaps).
- **Sampling:** in v1 keep auger work human. The rover carries the auger kit, sample bags, a barcode printer/scanner, and a phone/tablet for logging, and tags each sample to the rover's position. A rover-mounted powered 0-1 m auger is a Month 3-6 stretch goal. Torque must be reacted by platform mass and anchors (see earlier notes on push force).
- **Soil moisture/EC probe** (e.g., TDR stick) at each station is cheap context for pXRF moisture correction and HVSR interpretation. Price unsourced.
- **Cameras:** 1 forward RGB-D + 1 downward macro/soil camera + a 360° camera for site documentation (prices unsourced).

### Gaps
- Tromino (MoHo) and RS-125/RS-230 list prices were not found. UNVERIFIED (background knowledge): Tromino ~US$10-20k; RS-125 ~US$15-25k. Request quotes.
- No validation study of Raspberry Shake RS3D for HVSR against Tromino or broadband sensors was retrieved.
- No source quantified magnetic noise from a tracked steel chassis (Bunker) or a legged robot. The Hay et al. figure is for a wheeled Husky A200.
- Soil moisture/EC probe, camera and power-auger prices were not sourced.

---

## 3. Positioning under canopy: GNSS RTK/PPK, multi-constellation, lidar-inertial SLAM, achievable accuracy, base logistics

### Takeaway
Under closed canopy, RTK "fix" is intermittent, and short-occupation RTK and PPK errors in forest studies are around 1-2 m horizontal (not cm). Practical positioning is therefore: RTK/PPK in clearings and track edges, lidar-inertial odometry (e.g., FAST-LIO2-class on a Livox Mid-360) between them, and pose-graph fusion with GNSS as a robust, down-weighted factor. A realistic target is about 0.5-2 m absolute at under-canopy stations and cm-level at open-sky control points. That is enough for geochemical and HVSR station spacing of tens of metres.

### Cited Findings
- Survey-grade RTK, 30 s observations, CORS corrections, coniferous/deciduous canopy (Romania): horizontal RMSE 2.03 m, MAE 1.63 m; vertical RMSE 4.85 m. The preprint notes most solutions were code-based, not carrier-phase, due to vegetation. — [Sensors 2024, 24(19):6404](https://mdpi.com/1424-8220/24/19/6404); [PMC11479190](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11479190/)
- Low-cost dual-frequency receivers under canopy (Japan), 2.5 min per point: mean horizontal error 1.72 m (RTK) vs 1.22 m (PPK), after excluding >10 m outliers. Fixed solutions were more accurate than float. — [J Japanese Forest Society](https://www.jstage.jst.go.jp/article/jjfs/104/1/104_1/_article/-char/en)
- Under-canopy UAV dataset: RTK-fixed solutions were intermittent and could not give a continuous reference. It cites earlier work reporting ~1-12 cm under canopy in repeated measurements. — [ForVis arXiv](https://arxiv.org/pdf/2609.35482)
- Anecdotal ROS forum log: 83-89% "fixed" under trees or half sky, with no ground truth. The author warns a fixed flag does not prove correctness. — [ROS Discourse](https://discourse.openrobotics.org/t/how-much-rtk-fix-do-your-outdoor-robots-keep-under-tree-canopy-field-data-and-a-test-design/59222)
- Emlid Reach RS3: US$2,999 (launched at US$2,799, Sep 2023). PPK spec H 5 mm + 0.5 ppm / V 10 mm + 1 ppm (open-sky spec), IMU tilt compensation (no magnetometer), RINEX logging, ~22 h battery. Newer RS4 / RS4 Pro and RX2 exist. — [Emlid store](https://store.emlid.com/products/reach-rs3); [AmeriSurv](https://amerisurv.com/2023/09/27/emlid-released-reach-rs3-gnss-receiver-with-tilt-compensation-for-2799/); [Emlid](https://emlid.com/land-surveying)
- Livox Mid-360: 360°×59° FOV, 40 m @10% / 70 m @80% reflectivity, 10 Hz, 265 g, ~6.5 W, Ethernet with PTPv2/GPS time sync. IP67 per resellers. Livox list ~US$979 (tariff-dependent); Unitree-branded resale US$4,275. A cheaper Mid-360L (100k pts/s, half rate) is ~€739 ex-VAT. — [Livox Mid-360 specs](https://www.livoxtech.com/mid-360/specs); [DroneXL 2026](https://dronexl.co/2026/09/21/livox-mid-360l-lidar-half-point-rate-robots/); [Robostore](https://robostore.com/products/livox-mid-360-lidar); [OpenELAB](https://openelab.io/products/livox-mid-360l-3d-lidar)
- LIO in forests: on the DigiForests benchmark "no single odometry performs clearly better"; FAST-LIO2 failed on two 2023 sequences. — [arXiv 2509.06593](https://arxiv.org/pdf/2509.06593)
- FAST-LIO2 on a (non-forest) ground robot drifted vertically up to 1.5 m; a ground-aware method stayed <0.1 m. — [GR-LIO arXiv 2610.05546](https://arxiv.org/pdf/2610.05546)
- MapForest (modular forest-mapping robot) evaluated Fast_LIO, Faster-LIO, fast_LIMO and GLIM. It applies a robust loss to GNSS factors because under-canopy GNSS is noisy and intermittent. — [MapForest arXiv 2603.22502](https://arxiv.org/pdf/2603.22502)
- Boreal-forest UAV lidar autonomy (FAST-LIO2 variant): success 47% (difficult forest) to 100% (medium). The authors criticise the rigour of forest-robotics experiment reporting. — [arXiv 2512.14340](https://arxiv.org/pdf/2512.14340)
- ANYmal D forest inventory (UK, temperate): 0.96 ha in 20 min with lidar-only navigation (earlier notes). — [arXiv 2404.14157](https://arxiv.org/html/2404.14157)

### Inferences
- **Architecture:** dual-antenna multi-band GNSS (for heading) + Mid-360 + IMU → FAST-LIO2 / GLIM / LIO-SAM-class odometry → factor-graph back end (GTSAM) with GNSS as Huber/Cauchy-robust factors, and loop closures from re-visited stations. Add a ground-plane or height constraint (GR-LIO lesson) to stop vertical drift on long loops.
- **Base station logistics:** set a local base (Emlid RS3/RS4 or equivalent) on an open-sky point near the vehicle (track or plantation clearing). Log raw data for PPK, and tie in to the nearest Malaysian CORS (JUPEM MyRTKnet; not sourced here) or run a long static occupation. Radio/LoRa RTK range under canopy is limited, so PPK post-processing should be the default and RTK the bonus.
- **Station positions:** at each HVSR/sample station the rover is stationary for 15-30 min anyway. Log raw GNSS throughout, because long occupations improve PPK float convergence even when RTK never fixes. Report each station with a computed uncertainty (σ) and source flag (RTK-fix / PPK-float / LIO-propagated) in the app.
- **Accuracy expectation:** cm at clearings; ~0.3-2 m at under-canopy stations from PPK + LIO. The low end depends on loop closure density. This is well within needs for soil/HVSR grids at 25-100 m spacing.

### Gaps
- No tropical (dipterocarp/oil-palm) canopy GNSS study was retrieved. Dense multi-layer tropical canopy plus high humidity may be worse than the temperate studies above.
- No ground-robot LIO benchmark in tropical understorey was found.
- MyRTKnet coverage and pricing in Pahang were not researched in this session.

---

## 4. Compute and software stack: Jetson, ROS 2, MCAP/Foxglove, Nav2, offline sync, telemetry (LoRa, Starlink Mini)

### Takeaway
Jetson Orin-class compute + ROS 2 + MCAP logging + Foxglove (free tier fits a small team) is the standard, low-risk stack. Note that NVIDIA raised Jetson prices in July 2026: the AGX Orin 64 GB devkit went from US$1,999 to US$3,499 and the Orin NX 16 GB module from US$599 to US$999, per CNX Software as surfaced in search. For telemetry, Starlink Mini is available in Malaysia (kit RM930, Sep 2025) for vehicle-side backhaul, with LoRa or Wi-Fi mesh for the last few hundred metres to the rover.

### Cited Findings
- Jetson AGX Orin 64 GB devkit was US$1,999 at launch (2022). Orin NX 16 GB module was US$599 (1 KU). A CNX Software article dated 22 Jul 2026 reports NVIDIA increases of up to 101%: AGX Orin devkit US$1,999 → US$3,499 (+75%), Orin NX 16 GB US$599 → US$999 (+67%). Read via search snippet only; the article was not fetchable. — [CNX Software 2026](https://www.cnx-software.com/2026/07/22/nvidia-increases-the-price-of-jetson-modules-and-devkits-by-up-to-101/); [CNX Software 2022](https://www.cnx-software.com/2022/03/22/nvidia-launches-jetson-agx-orin-developer-kit-orin-nx-modules-and-isaac-nova-orin-amr-platform/); [Newegg listing US$1,999](https://www.newegg.com/nvidia-jetson-agx-orin-developer-kit-64gb-256-bit-lpddr5-204-8gb-s/p/N82E16813190036)
- Foxglove free plan: 3 users, 5 devices, 10 GB storage, 1 project, 1,000 episodes/month. Pro US$20/month plus usage. Free Academic plan for .edu/.ac emails. Fleet-management device fee cut 56% to US$20/month (26 May 2026, per tracker). — [Foxglove pricing](https://foxglove.dev/pricing); [Foxglove docs](https://docs.foxglove.dev/docs/pricing); [PricingSaaS](https://pricingsaas.com/companies/foxglove)
- Foxglove 2.0 changed its UI, pricing and open-source posture (ROS Discourse thread). — [ROS Discourse](https://discourse.openrobotics.org/t/foxglove-2-0-integrated-ui-new-pricing-and-open-source-changes/36583)
- Husky A300 ships ROS 2 based; Livox Mid-360 supports PTPv2 time sync. — [MyBotShop docs](https://docs.mybotshop.de/projects/robot_a300/html/overview.html); [Livox](https://www.livoxtech.com/mid-360/specs)
- Starlink Mini kit launched in Malaysia Sep 2025 at RM930 (Standard kit RM1,600). Plans: Residential Lite RM129/month, Residential RM220, Business from RM217, Roam from RM220. One dealer says the Mini works only with Mobile Regional / Mini Roam plans, contradicting coverage pairing it with Residential. — [Lowyat](https://www.lowyat.net/2025/366774/starlink-mini-kit-now-available-in-malaysia-for-rm930/); [SoyaCincau](https://soyacincau.com/2025/09/20/starlink-mini-malaysia-available-price/); [SoyaCincau Residential Lite](https://soyacincau.com/2025/05/23/starlink-residential-lite-plan-malaysia-price/); [Gloo](https://www.gloo.com.my/starlink/Starlink-Kit/Starlink-Mini-Compact-Satellite-WiFi-in-Malaysia)

### Inferences
- **Compute choice:** Orin NX 16 GB on a rugged carrier board (fanless/IP-rated enclosure) is the price-performance sweet spot for LIO + 2-3 cameras + logging. Buy AGX Orin only if running on-board neural perception for vegetation traversability. After the July 2026 increase, budget US$1.5-4k for compute. Consider buying spares early in case prices or supply move again.
- **ROS 2 distro:** use Jazzy (Ubuntu 24.04) for a new project; Humble only if a vendor driver forces it. Check whether the AgileX/Livox drivers and Jetson L4T/JetPack support the chosen distro. (EOL dates are background knowledge, see Gaps.)
- **Logging/data model:** record everything to MCAP (rosbag2 default storage plugin; background knowledge). Write a "station" message (station_id, pose + σ, HVSR file ref, gamma counts, mag stats, photos, sample barcodes) so the app can ingest stations without replaying raw bags. Sync over Starlink or physically (SSD swap) at day end. Foxglove free tier covers 3 engineers and 5 devices for playback and review.
- **Navigation:** Nav2 with a traversability costmap (lidar elevation map) for teleop-assist and waypoint following on tracks. Full autonomy under canopy is a Month 4-6+ objective. Teleop via a ruggedised gamepad/RC radio with a hardware e-stop independent of the Jetson.
- **Comms topology:** truck = Starlink Mini + Wi-Fi AP / mesh node. Rover = long-range Wi-Fi or 900 MHz/2.4 GHz mesh radio for teleop video, plus LoRa for low-rate heartbeat/GPS beacon and e-stop backup. Canopy and terrain will limit Wi-Fi range to tens to low hundreds of metres (inference; no tropical measurement found).

### Gaps
- Mesh radio products (Doodle Labs, Silvus, Microhard), LoRa module prices, and measured RF range under tropical canopy were not sourced.
- ROS 2 Humble/Jazzy EOL dates not sourced here. UNVERIFIED (background knowledge): Humble EOL May 2027, Jazzy May 2029.
- Whether MCAP is the default rosbag2 format in Jazzy was not verified in this session (background knowledge: yes since Iron).
- The Jetson price-increase table was read only via search snippet; confirm with NVIDIA distributors in Malaysia.

---

## 5. Tropical ruggedization: IP67, heat/humidity/condensation, mud/leeches, battery thermal, field charging, transport

### Takeaway
Few sources quantify UGV performance in 35 °C / 90% RH tropical conditions, so this section is mostly engineering inference. Sourced anchors: IP67 is available on Bunker Pro/Mini, Unitree B2/B2-W, Deep Robotics X30 and Livox Mid-360. Operating ranges reach 55 °C for the X30 and 45 °C for Spot. Lithium packs over 100 Wh are Class 9 dangerous goods for transport. Design for sealed electronics with breathers, sun shading, desiccant, conformal coating, and swappable batteries charged from the truck.

### Cited Findings
- IP67 ratings: Bunker Pro ([Trossen](https://docs.trossenrobotics.com/agilex_bunker_pro_docs/specifications.html)), Bunker Mini 2.0 ([Trossen](https://docs.trossenrobotics.com/agilex_bunker_mini_docs/specifications.html)), Unitree B2 ([Unitree](https://www.unitree.com/b2)), X30 ([AIFIT](https://aifitlab.com/products/deep-robotics-x30-robot)), Mid-360 per resellers ([Robostore](https://robostore.com/products/livox-mid-360-lidar)). Husky A300 and Spot are IP54 ([The Robot Report](https://www.therobotreport.com/a300-clearpath-robotics-discusses-development/); [Standard Bots](https://standardbots.com/articles/spot-robot)).
- X30 operating temperature -20 to 55 °C ([AIFIT](https://aifitlab.com/products/deep-robotics-x30-robot)); Spot -20 to 45 °C (earlier notes, [BD](https://support.bostondynamics.com/articles/Knowledge/Spot-Specifications-49916)).
- Li-ion batteries >100 Wh are always fully regulated Class 9 dangerous goods (IMDG for sea, IATA DGR for air), shipped as UN3480 (standalone). — [German DG guidance (hebis)](https://epflicht-hessen.hebis.de/ubffm/download/pdf/8586465)
- Air: Li-ion >100 Wh shipped standalone must be at ≤30% state of charge. FedEx notes DG in Excepted Quantities is not accepted to East Malaysia (Sabah/Sarawak). — [FedEx SG lithium guide](https://www.fedex.com/en-sg/shipping-guide/pack/lithium-batteries/ion-batteries/standalone/power-rating-greater-than-100wh/10kg-less-than-qty-less-than-equal-to-35kg.html); [FedEx SG ≤100 Wh](https://www.fedex.com/en-sg/shipping-guide/pack/lithium-batteries/ion-batteries/standalone/power-rating-less-than-equal-to-100wh/qty-less-than-equal-to-10kg.html)
- The ETH ANYmal controller crossed mud and running-water creeks (temperate). — cited in earlier notes `ground_rover_probe.md` Section 1 (ETH RSL, Lee et al., Science Robotics); not re-verified in this session.

### Inferences
- **Heat:** Under direct sun on a laterite track, dark enclosures can exceed 60 °C internally. Add a white or reflective sun canopy over electronics, heat-sink the Jetson to the chassis, and set thermal throttling and logging alarms. Run Jetson fan profiles off; use sealed fanless enclosures with external fins where possible.
- **Humidity/condensation:** IP67 boxes that heat by day and cool in rain pump in moist air. Fit Gore-type pressure-equalising vents, silica-gel cartridges swapped daily, conformal coating on custom PCBs, and dielectric grease on connectors. Use IP67/IP68 circular connectors (M12/M8) for all external sensor cables. Lens hoods and hydrophobic coatings on cameras and lidar windows; carry a microfibre and rinse kit (mud splash on the Mid-360 window will degrade SLAM).
- **Mud/roots/biota:** Track scrapers; belly pan; skid plates; protect exposed cable runs from rattan thorns; avoid open cavities where insects or snakes nest overnight. Pressure-wash at day end (IP67 tolerates it; IP54 does not). Leeches affect crews more than robots; include crew PPE (leech socks) in the safety plan.
- **Batteries:** Keep packs shaded; charge only in a ventilated, monitored area at the vehicle. Prefer LiFePO4 for DIY packs (thermal margin) and swappable packs so the rover is not idle while charging. Buy batteries locally or ship by sea to avoid air DG limits on >100 Wh packs.
- **Field charging:** Truck-mounted inverter generator (2-3 kW) + charger, optionally with roof solar (~400-800 W) to top up. Bunker Pro's ~2.9 kWh pack (48 V × 60 Ah) takes several hours to recharge on a ~1 kW charger, so carry a second pack. Generator and solar sizes are estimates, not sourced.
- **Transport:** A Bunker Pro (150-225 kg) needs a ramp + winch on a pickup or a small trailer. A Bunker Mini (~55 kg) is a two-person lift. For walk-in sites, design the payload mast and sensor pods to unbolt into ≤25 kg loads.

### Gaps
- No measured data on UGV/legged-robot thermal derating or failure modes in tropical heat/humidity was found.
- Bunker Pro battery chemistry, charging time and in-heat endurance were not sourced.
- No Malaysian-specific regulation on storing or charging large Li-ion packs in the field was found.

---

## 6. Scout rover bill of materials (BOM) with price ranges, and build/test plan

### Takeaway
A credible IP67 tracked scout with HVSR, gamma, magnetometer, lidar-inertial positioning, PPK GNSS and comms costs roughly US$45-95k in hardware. The range depends mainly on the Bunker Pro price, the gamma instrument and the magnetometer choice. A cheaper "demo-grade" build on a Bunker Mini 2.0 with RS3D + fluxgate + Mid-360 can be done for about US$20-30k. A legged variant adds US$60-120k. Prices below are dated 2026-12-06. Items marked "unsourced" are engineering estimates.

### Cited Findings
(Unit prices with sources; see Sections 1-4 for citations)
- Bunker Pro / 2.0: US$12,999-28,600 or €22,200 / £15,136-18,163 — [RoboticsCenter](https://roboticscenter.ai/store/product/agilex-bunker-pro); [Generation Robots](https://www.generationrobots.com/en/403693-tracked-mobile-robot-bunker-ugv.html); [RoboSavvy](https://robosavvy.co.uk/agilex-bunker-pro-2-0.html)
- Bunker Mini 2.0: US$6,280-8,280; €9,360 — [RobotLAB](https://www.robotlab.com/store/bunker-mini/); [Generation Robots](https://www.generationrobots.com/en/403915-bunker-mini-tracked-mobile-robot.html)
- Livox Mid-360: ~US$979 list; Mid-360L ~€739 — [DroneXL](https://dronexl.co/2026/09/21/livox-mid-360l-lidar-half-point-rate-robots/); [OpenELAB](https://openelab.io/products/livox-mid-360l-3d-lidar)
- Jetson Orin NX 16 GB module US$999; AGX Orin 64 GB devkit US$3,499 (post-July-2026) — [CNX Software](https://www.cnx-software.com/2026/07/22/nvidia-increases-the-price-of-jetson-modules-and-devkits-by-up-to-101/)
- Emlid Reach RS3: US$2,999 each (base + rover = 2) — [Emlid](https://store.emlid.com/products/reach-rs3)
- Raspberry Shake RS3D: US$955-1,405 — [Raspberry Shake](https://shop.raspberryshake.org/product-category/rs-3d/)
- QuSpin QTFM Gen-2: US$10,000 (qty 1-3); Bartington Mag690: US$1,140 — [QuSpin](https://quspin.com/qtfm-gen-2); [GMW](https://gmw.com/?p=1624)
- AMS mini soil auger kit: US$790-1,280 — [AMS](https://www.ams-samplers.com/mini-soil-auger-kits/)
- Starlink Mini kit RM930 + RM129-220/month — [Lowyat](https://www.lowyat.net/2025/366774/starlink-mini-kit-now-available-in-malaysia-for-rm930/)
- Foxglove: free (3 users/5 devices) or US$20/month Pro — [Foxglove](https://foxglove.dev/pricing)

### Inferences
**Indicative BOM: "Scout v1" (Bunker Pro base), USD, Dec 2026**

| Subsystem | Item | Qty | Unit price (range) | Status |
|---|---|---|---|---|
| Mobility | AgileX Bunker Pro 2.0 (IP67, 120 kg) | 1 | 13,000-28,600 | sourced (reseller spread) |
| Mobility (twin) | AgileX Bunker Mini 2.0 (dev/sim twin, optional) | 0-1 | 6,300-8,300 | sourced |
| Compute | Jetson Orin NX 16 GB + rugged carrier + NVMe | 1 | 1,500-2,500 | module sourced; carrier unsourced |
| Lidar | Livox Mid-360 | 1 | 979-1,500 | sourced (list) |
| IMU | Industrial IMU (if beyond Mid-360 internal) | 1 | 500-3,000 | unsourced |
| GNSS | Emlid Reach RS3 (base) + rover receiver (RS3 or OEM multi-band module + antenna) | 2 | 2,999 (RS3); OEM module 300-1,000 | RS3 sourced; OEM unsourced |
| Cameras | RGB-D front + downward macro + 360 cam | 3 | 300-1,500 each | unsourced |
| HVSR | Raspberry Shake RS3D (×2-4 for leapfrog) | 2-4 | 955-1,405 | sourced |
| HVSR deploy | Actuated drop-pod / spike plate + rain cover | 1 | 500-2,000 (fabrication) | unsourced |
| Gamma | RS-125/RS-230-class handheld spectrometer | 1 | quote (see Gaps) | price not found |
| Magnetics | Bartington Mag690 (start) → QuSpin QTFM (upgrade) | 1 | 1,140 / 10,000 | sourced |
| Mag boom | Fibreglass/carbon tower or boom ≥1.2 m | 1 | 200-800 | unsourced |
| Sampling | AMS mini auger kit + bags + barcode printer | 1 | 790-1,280 + ~300 | auger sourced |
| Soil sensors | Moisture/EC probe | 1 | 200-1,500 | unsourced |
| Comms | Starlink Mini (truck) | 1 | RM930 kit + RM129-220/mo | sourced |
| Comms | Mesh/Wi-Fi radio pair + LoRa beacon + RC e-stop | 1 set | 1,000-6,000 | unsourced |
| Power | Spare battery pack + charger; 2-3 kW inverter generator | 1 | 2,000-5,000 | unsourced |
| Ruggedization | IP67 enclosures, M12 connectors, vents, coating, sun canopy, skid/track guards | 1 | 1,500-4,000 | unsourced |
| Software | ROS 2, Nav2, FAST-LIO2/GLIM (open source); Foxglove free/Pro | — | 0-240/yr | sourced (Foxglove) |
| **Total (excl. gamma)** | | | **~US$30k (low) to ~US$80k (high)** | |
| **+ gamma spectrometer** | | | add quote | |

- **Build/test plan (inference):**
  1. **Bench (Week 1-2):** bring up the base on ROS 2; integrate Mid-360 + IMU + GNSS with PTP time sync; MCAP logging; Foxglove layouts; e-stop chain test.
  2. **Simulator (Week 1-4, parallel):** Gazebo (Harmonic) or Isaac Sim model of the Bunker with lidar/IMU plugins. Import a DEM/lidar tile of the demo site (from drone survey or open data) for route rehearsal and Nav2 tuning.
  3. **Yard tests (Week 3-4):** teleop on a mud/laterite yard and a slope ramp. Measure power draw vs payload, climb limit, turning on clay, rain-hose test (IP check). Run a magnetometer heading/noise test vs motor current.
  4. **Calibration stations (Month 2):** choose 3-5 "golden" stations with PMC geologists at known-thickness auger or drill holes. Repeat HVSR (RS3D vs reference Tromino/SmartSolo), gamma 2-min counts, and mag readings on ≥5 separate days to get repeatability (CV%). Also repeat GNSS PPK + LIO positions to get position σ.
  5. **Transect trials (Months 2-4):** plantation-edge → logging-track → forest-margin transects at 25-50 m station spacing. Metrics: stations/day, km/day, % stations with valid HVSR peak (SESAME-style criteria), recovery interventions/km, position σ, data-sync latency to the app.
  6. **Under-canopy autonomy and auger (Months 4-6):** waypoint autonomy with Nav2 + traversability; rover-carried powered 0-1 m auger trial; optional legged-platform rental for steep slopes.

### Gaps
- No public price for RS-125/RS-230, Tromino or Kromek GR1; these are the largest uncertain line items.
- Malaysian import duty and SST on robots and sensors were not researched. Landed cost could be materially above the USD list.
- No sourced price for rugged Jetson carriers, mesh radios, cameras or enclosures; the totals rely on unsourced estimates for these.

---

## 7. Heavy sampling rig options: compact tracked direct-push/auger rigs, mini crawler drills, man-portable drills, power augers, depth and price, remote-control retrofits

### Takeaway
There are three tiers. **(1) Man-portable kit** (in jungle, at any site): Pionjar 120 percussion (27 kg, ~6 m), Shaw backpack core drill (20-29 kg kit, up to ~20 m, 36 mm core), Winkie GW-15 (85 lb drill + 100 lb feed, 100+ m in rock, seller claim), Little Beaver hydraulic earth drill (≤10.7 m with tripod). **(2) Compact tracked rigs** (tracks and clearings only): Geoprobe 54LT (1,135 kg, 876 mm wide, no longer in standard production), 6712DT (2,835 kg, 1.32 m wide, 160 kN push), 7822DT (3,701 kg, 1.78 m wide), and Chinese crawler rigs such as the Kinglink XY-1B-1 (≈RM89k / ≈US$21k listing). **(3) Contractors.** For saprolite gold and the 5-30 m IAC-REE profile, the benchmark is still power auger or aircore to ~20 m (earlier notes). A remote-controlled tracked auger already exists commercially (Lone Star Drills LSGT+HDA). An "autonomous heavy rig" is a retrofit project, not a purchase.

### Cited Findings
**Compact track-mounted direct-push / auger rigs (Geoprobe)**
- Geoprobe 54LT: 2,500 lb (1,135 kg), 34.5 in (876 mm) wide, 54 in stroke. Pull 25,000 lb (111 kN) per a third-party listing; push force not published. "No longer a standard production model, but still fully field supported." — [Geoprobe 54LT](https://geoprobe.com/54lt-direct-push); [Geoprobe 54LT rig](https://geoprobe.com/drilling-rigs/54lt-drill-rig); [Pollution Online](https://www.pollutiononline.com/doc/model-54lt-0001)
- Geoprobe 6712DT: 52 in (1,321 mm) wide, 116 in (2,946 mm) transport length, base weight 6,250 lb (2,835 kg) with sideshift (6,030 lb without), push 36,000 lbf (160 kN), pull 48,000 lbf (third-party sheet: 36,800/49,000). — [Geoprobe 6712DT](https://geoprobe.com/drilling-rigs/6712dt-drill-rig); [6712DT spec PDF](https://geoprobe.com/sites/default/files/pdfs/6712DT_0.pdf); [Environmental Expert](https://www.environmental-expert.com/downloads/geoprobe-model-6712dt-e-specifications-324916)
- Geoprobe 7822DT: 5.83 ft (1.778 m) wide, base 8,160 lb (3,701 kg), 9,560 lb (4,336 kg) with typical options; head crowd 36,000 lbf (160 kN), pull 48,000 lbf (214 kN). — [Geoprobe 7822DT](https://geoprobe.com/drilling-rigs/7822dt-drill-rig); [7822DT PDF](https://geoprobe.com/sites/default/files/pdfs/7822DT.pdf)
- Geoprobe 3135GT geotechnical rig: 36,000 lbf push / 48,000 lbf pull (earlier notes). — [Geoprobe 3135GT](https://geoprobe.com/drilling-rigs/3135gt-geotechnical-drill-rig)

**Mini crawler / spindle drills (Asia)**
- Kinglink XY-1B-1 crawler-mounted drilling rig (new, 2022, Shanghai) listed on Truck1 Malaysia at €18,090 ≈ RM89,075 ≈ US$21,015. — [Truck1 Malaysia](https://www.truck1.my/leasing/construction-machinery/drilling-rigs/kinglink)
- Portable XY-1A (LIHUA): hydraulic feed, 75-220 mm hole diameter. The supplier advertises an "XY-1 100-meter" rig (no price). An XY-1 water-well variant weighs ~800 kg with a Malaysia showroom listed. — [LIHUA](https://lihua-drilling.en.made-in-china.com/product/yTQriYZJvnRF/China-Portable-Engineering-Geological-Prospecting-Core-Drilling-Rig.html); [Alibaba XY-1](https://jnhwgk.en.alibaba.com/product/60712092441-801849091/hydraulic_diesel_engine_water_well_drilling_rig_machine_construction_machinery_XY_1_for_Indonesia.html)
- Chinese crawler soil-sampling rig: 30 m depth, remote-controlled crawler walking, 3,600 kg (no price shown). — [Made-in-China listing](https://ivyzhang918.en.made-in-china.com/product/aFHATxmbRetu/China-Crawler-Soil-Drilling-Rig-Hydraulic-Soil-Sampling-Rig-30m-Depth-Soil-Drill.html)
- Lone Star Drills (a Little Beaver company) LSGT+HDA: tracked and remote-controlled from a safe distance within line of sight, with an automatic SPT hammer. No price or depth found. — [Construction Equipment Guide](https://www.constructionequipmentguide.com/lone-star-drills-introduces-remote-controlled-tracked-drill-with-automatic-spt-hammer/47797); [Power Progress](https://www.powerprogress.com/news/tracks-remote-control-for-lone-star-drills/8027329.article)

**Man-portable drills and power augers**
- Atlas Copco Pionjär 120: 27 kg (manual), combined rock drill/breaker, max drilling depth 6 m (manual). Vendors claim 5-8 m soils and ~30 ft sediment. — [Atlas Copco manual (ManualsLib)](https://www.manualslib.de/manual/472276/Atlas-Copco-Pionjar-120.html?page=4); [Environmental Expert](https://www.environmental-expert.com/products/pionjar-portable-hammer-drill-123549)
- Shaw backpack portable core drill (AMS 41 mm kit): up to 20 m, 36 mm rock cores, kit 63 lb (28.6 kg) per AMS vs ~20 kg basic kit per the Shaw manual. Includes 12 V water pump. — [AMS Shaw kit](https://www.ams-samplers.com/41-mm-shaw-backpack-portable-rock-coring-drill-kit/); [Shaw manual](https://www.environmental-expert.com/downloads/shaw-portable-core-drill-operation-maintenance-manual-1191940)
- JKS-Boyles Winkie GW-15: 10 hp two-stroke, drill 85 lb + feed 100 lb, seller-quoted 130-145 m (E-core) / 105-120 m (A-core). Used listing, price on request. — [Surplus Record](https://surplusrecord.com/listing/jks-boyles-winkie-gw-15-diamond-core-drill-man-portable-10-hp-2-cycle-gas-with-spare-engine-1078101/)
- Little Beaver hydraulic earth drill (11 hp): up to 12 ft without tripod (≤12 in auger); 35 ft (10.7 m) with tripod kit and 4 in auger. Big Beaver auger rig: up to 100 ft with 6 in auger / 32 ft with 16 in. — [Lawn & Landscape](https://www.lawnandlandscape.com/news/ll-011711-little-beaver-drill); [The Driller](https://www.thedriller.com/articles/89427-little-beaver-introduces-big-beaver-auger-drill-rig)
- Tropical saprolite benchmark: Bankan (Guinea) power auger to ~20 m with 2 m intervals, defining a >0.25 g/t Au saprolite anomaly — cited in earlier notes `ground_rover_probe.md` Section 2 (Predictive Discovery source there); not re-verified in this session.

### Inferences
- **v1 heavy rig = man-portable kit + contractor.** A crew with a Pionjar 120 (≤6 m) or Little Beaver + tripod (≤10.7 m) covers the IAC-REE B/C horizon and the upper saprolite, with the scout rover hauling kit and logging positions. A Shaw drill gives bedrock/corestone cores to ~20 m. For 20-30 m profiles, contract a local site-investigation crew with a spindle rig (XY-1 class), which are common and cheap in SE Asia per the Truck1 Malaysia listing.
- **Compact tracked rigs are track-bound.** Even the 54LT is 0.88 m wide and 1.1 t; the 6712DT is 1.3 m and 2.8 t. They need logging tracks or plantation roads, not forest understorey. Their 160 kN push is direct-push into clay (good for 0-15 m continuous cores in soft saprolite). They will refuse on corestones and duricrust (earlier notes).
- **Autonomy retrofit path:** buy or lease a remote-control tracked auger (Lone Star LSGT class or a Chinese RC crawler rig). Then add (a) the scout's GNSS/LIO pose stack for navigation to planned holes, (b) CAN/hydraulic proportional-valve control for auger feed/rotation with torque and depth logging (measure-while-drilling), and (c) automatic sample-interval bagging prompts in the app. Keep a human in the loop for rod handling. Start with "teleop + MWD logging" rather than full autonomy.
- **Robot-carried 0-1 m auger:** Bunker Pro's 120 kg payload permits a battery-electric 2-4 in auger with a 1 m stroke. Reaction torque and thrust are limited by ~270-345 kg total mass (computed from cited 150-225 kg weight + 120 kg payload), so expect trouble in dense lateritic clay. Screw anchors may help.

### Gaps
- No Geoprobe prices (new or used) were found. UNVERIFIED (background knowledge): new compact track rigs (6712DT class) are mid-to-high six figures USD with tooling; used 54LT units are lower.
- No published depth-to-refusal data for direct push in Malaysian saprolite.
- Dando and Atlas Copco Cobra specs/prices were not retrieved. The Eijkelkamp "Cobra TT" percussion set appeared in search but was not read.
- No Malaysian mini-crawler drill contractor day rates were found.

---

## 8. Safety, regulation and partners: forest/state land access, wildlife and people, battery shipping, Malaysian robotics and drone firms

### Takeaway
No Malaysian regulation specific to ground robots was found. The binding constraints are land access: entering a Permanent Forest Reserve without a district forest office permit is an offence under s.47 of the National Forestry Act 1984 (fine up to RM10,000 and/or up to 3 years), and off-roading needs a prior permit. There is also dangerous-goods law for lithium batteries. Local partners exist in plantation UGVs (Meraque RACE, eMooVit/Robotani) and drones (Terra Drone Malaysia, Aerodyne). Penang/Kulim is the E&E automation base.

### Cited Findings
- Pahang Permanent Forest Reserve entry permits are issued by Jabatan Perhutanan Negeri Pahang via district forest offices; payment by bank draft/postal order. Entering without a permit: s.47 National Forestry Act 1984, fine up to RM10,000, up to 3 years' jail, or both. (Commercial hiking guide, cross-checked by news.) — [TAHAN Outdoor](https://www.tahanoutdoor.com/blogs/camping/pahang-hiking-permits-list); [The Star 2021](https://www.thestar.com.my/news/nation/2021/10/09/get-permit-first-to-enter-permanent-forest-reserves-says-forestry-dept)
- Climbing or off-roading in a permanent forest reserve requires a prior permit from the district forest office. — [The Star 2021](https://www.thestar.com.my/news/nation/2021/10/10/forest-reserve-activities-require-a-permit)
- Pahang forestry enforcement: groups arrested for unpermitted entry (e.g., 23 people at a Pahang reserve). — [Syok](https://en.syok.my/News/23-people-caught-entering-pahang-forest-reserve)
- Online forest-entry permit systems exist for Kedah and Selangor (SEFOREST); no Pahang online system was confirmed. — [MyGov Kedah](https://www.malaysia.gov.my/en/digital-services/application-for-a-permit-to-enter-the-kedah-state-permanent-forest-reserve); [SEFOREST](https://forestry.selangor.gov.my/permit/info/about)
- Battery transport: >100 Wh Li-ion = fully regulated Class 9 (IMDG/IATA); ≤30% SoC for air standalone; FedEx restricts DG to East Malaysia. — [hebis DG guidance](https://epflicht-hessen.hebis.de/ubffm/download/pdf/8586465); [FedEx SG](https://www.fedex.com/en-sg/shipping-guide/pack/lithium-batteries/ion-batteries/standalone/power-rating-greater-than-100wh/10kg-less-than-qty-less-than-equal-to-35kg.html)
- Meraque unveiled RACE (Robotic Agro in Complex Environment), billed as Malaysia's first plantation autonomous ground vehicle (Aug 2022, MOSTI-linked), for fertiliser spraying in oil palm. It later expanded beyond oil palm. — [Digital News Asia](https://digitalnewsasia.com/business/meraque-unveils-malaysias-first-plantation-autonomous-ground-vehicle); [Business Today 2023](https://www.businesstoday.com.my/2023/09/26/meraque-develops-robotics-to-reduce-dependence-on-plantation-labour/)
- eMooVit Technology integrated its autonomy into "Robotani", a plantation-navigating UGV (with MInD). — [NST 2023](https://api.nst.com.my/lifestyle/bots/2023/10/967556/planting-seeds-robotics-agriculture)
- Malaysian industrial automation is anchored in E&E/semiconductors around Penang and Kulim. The robotics startup layer is "small but real" (AGV/AMR, drones, agritech). — [Malaysia4u robotics guide](https://malaysia4u.com/robotics-guide)
- Terra Drone Technology Malaysia serves construction, mining, O&G, energy and utilities. Terra Drone Agri signed an MOU with KISMEC (Mar 2025). Terra Drone signed with DRB-HICOM Defence Technologies (DEFTECH), naming Malaysia its ASEAN hub (Aug 2026). — [Geospatial World](https://resource.geospatialworld.net/company/terra-drone-technology-malaysia); [DroneLife 2025](https://dronelife.com/2025/03/25/terra-drone-agri-partners-with-malaysian-training-center-to-support-drone-pilot-jobs/); [DroneLife 2026](https://dronelife.com/2026/08/31/terra-drone-signs-deftech-for-malaysia-defense-hub-and-begins-c-uas-system-for-critical-infrastructure/)
- Aerodyne (Malaysia) acquired Australian inspection firm Sensorem (2020) to expand into Australian minerals/energy, and bought 60% of US Measure's drone services business. — [DroneLife 2020](https://dronelife.com/2020/12/07/aerodyne-acquires-sensorem-to-expand-australian-drone-market/); [DealStreetAsia](https://www.dealstreetasia.com/?p=165651)
- Bloomberg (2024) reported robots entering Malaysian palm-oil work amid labour shortages. — [Bloomberg](https://www.bloomberg.com/news/articles/2024-06-29/farm-robots-help-plug-worker-shortage-in-malaysian-palm-oil)

### Inferences
- **Permits:** PMC should hold or obtain the land-access instruments (state land, mining lease or prospecting licence areas, plantation owner consent). For any Forest Reserve, apply to the Pahang district forest office for entry, plus explicit mention of a motorised/robotic vehicle (treat it like off-roading). Keep permits in the app per site (ties to the earlier "permit-aware" design).
- **Operational safety rules (inference):** a 2-person minimum crew; rover speed ≤1 m/s near people; 5 m exclusion zone during auger or drop-pod actuation; hardware e-stop on the RC transmitter plus a wireless watchdog (rover stops on comms loss); lights and beacon; no autonomous operation within line of sight of public roads or villages in v1; a lightning stop-work rule (Malaysia has high thunderstorm frequency; unsourced). Wildlife: elephants, tigers and gaur occur in Pahang forests (unsourced). Do not leave rovers overnight unattended in forest, and follow PERHILITAN/local guide advice.
- **Partners:** Meraque or eMooVit for plantation-terrain UGV know-how and local fabrication. Terra Drone Malaysia or Aerodyne for drone lidar/magnetics over the same blocks, giving a basemap and route planning for the rover. Penang E&E/automation firms for ruggedised electronics and cable harness manufacture. Universities (USM, UTM, UPM, UKM) for test sites and students.

### Gaps
- No Malaysian law or guideline on autonomous ground robots on public or state land was found. CAAM rules apply to drones, not UGVs (background knowledge; not sourced here).
- PERHILITAN wildlife guidance for equipment in forest and Pahang-specific mining-area access rules were not retrieved.
- No Penang- or Cyberjaya-based field-robotics integrator with a jungle UGV product was confirmed.

---

## 9. Staged plan: Month 1 demo (teleoperated scout + simulator), Months 2-6 field trials and data-to-app, test protocols

### Takeaway
Month 1 should deliver a teleoperated IP67 tracked scout that drives a short plantation-edge transect. At each station it stops, deploys an HVSR sensor, takes gamma and mag readings, photographs, and tags a hand-auger sample with a positioned barcode. Everything is logged to MCAP and synced to the app, with a simulator replay of the same route. Months 2-6 then add calibration-station repeatability, multi-day transects, under-canopy positioning, node leapfrogging, and a heavy-rig pilot with contractors. This plan is synthesis from the sources above; it is not itself sourced.

### Cited Findings
- HVSR requires calibration against known-thickness holes (local power-law regression) (earlier notes). — [US EPA HVSR](https://epa.gov/environmental-geophysics/passive-seismic-hvsr)
- HVSR stations: 10-40+ min recording; coupling by burial or long spikes. — [Tromino guide](https://www.scribd.com/document/722430777/SEISMOLOG-MT-EN-1); [CSIRO/ASEG 2018](https://publish.csiro.au/ex/ASEG2018ABW8_2A)
- Rover magnetometer noise ~±2 nT at 1.2 m separation (Husky A200). — [Hay et al. 2018](https://www.sciencegate.app/document/10.1139/juvs-2018-0013)
- Forest robotics reporting lacks rigour; define success criteria explicitly. — [arXiv 2512.14340](https://arxiv.org/pdf/2512.14340)
- pXRF must be calibrated against paired lab assays (site-specific regression) — cited in earlier notes `field_sensing_ree_gold.md` Sections 1 and 9; not re-verified in this session.

### Inferences
**Month 1: demo-ready (weeks 1-4)**
- Order the Bunker Pro (or Bunker Mini if lead time blocks), Mid-360, Orin NX, 2× RS3D, Mag690, Emlid base/rover and Starlink Mini in week 1. Check AgileX stock and lead time first, since one reseller shows backorder.
- Week 1-2: ROS 2 Jazzy bring-up; teleop + e-stop; MCAP logging; Foxglove dashboard; Gazebo/Isaac sim of the Bunker on a DEM of the demo site.
- Week 3: fabricate the mag tower and HVSR drop-pod (manual lowering is acceptable for the demo). Write the "station" schema and the app import.
- Week 4: dry run at a plantation edge or a PMC site: 5-10 stations, ~1 km. Demo artefact = a map in the app showing station pins with σ, HVSR curve and f0, gamma counts, mag value, photos, and sample barcodes, plus a side-by-side sim replay.

**Months 2-3: calibration and repeatability**
- Establish 3-5 calibration stations at PMC-known holes (or contractor-augered holes). Run repeat HVSR (RS3D vs reference), gamma and mag on ≥5 days. Targets (proposed): f0 repeatability CV <10%, gamma total-count CV <5% for 2-min counts, mag daily base drift logged, position repeatability σ <1 m under canopy.
- Daily QA: mag heading test; gamma background/check source (licensing permitting); GNSS base log; battery/thermal log.
- First transects at 25-50 m spacing on logging tracks; record stations/day, interventions/km, comms dropouts.

**Months 3-4: under-canopy and throughput**
- LIO + GNSS factor-graph positioning; Nav2 waypoint following on tracks; leapfrog 3-4 HVSR nodes. Offline-first sync (rover → truck → Starlink → app). Pilot pXRF on dried auger samples with paired lab assays.

**Months 5-6: heavy rig pilot and service model**
- Contractor or man-portable augering (Pionjar / Little Beaver + tripod) to 6-10 m at HVSR-selected points; MWD-style depth/torque logging app module. Evaluate a leased RC tracked auger (Lone Star class / Chinese RC crawler) on tracks. Optional legged-robot rental for steep forest slopes.
- Deliverable: a repeatability report, a cost/day and stations/day model vs a manual crew (earlier notes' labour benchmark), and a go/no-go on robot v2.

**Test protocol checklist (inference)**
- IP/rain: 30-min hose test before each field week.
- Mobility: max slope on wet laterite with payload; step and root-crossing height; turning on clay; wading depth.
- Endurance: Wh/km and Wh/station at 35 °C.
- Data: % stations with complete records; time from station close to app visibility.
- Safety: e-stop latency <0.5 s; comms-loss stop behaviour verified weekly.

### Gaps
- No published reference protocol exists for robot-borne HVSR/gamma/mag repeatability in tropical regolith; the targets above are proposals.
- PMC's existing holes and data, which are needed to pick calibration stations, are unknown (per memory note).
