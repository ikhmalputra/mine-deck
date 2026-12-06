# Software landscape and architecture for an end-to-end "discovery and mining process" app (field → drones/robots → samples/lab → drillholes → targeting → resource → mine plan → cost → permits/ESG), focused on jungle fieldwork in Malaysia / Southeast Asia

Research method note (6 Dec 2026). This used web search (search-engine summaries of linked pages) plus a read-only skim of the repo. One direct fetch of seequent.com failed because the session network does not resolve that host, so **every web figure below is "as reported by" the linked page's search summary, not read in full.** Items from background knowledge that were not confirmed this session are marked **(unverified)** and kept out of the Cited Findings. The earlier notes already cover these topics, so they are not repeated here: open datasets, the Seequent/Micromine M&A, Leapfrog/Oasis day rates, market size, MPM uncertainty, and JORC Competent Person limits. See `research_notes/Gold and rare earth discovery data/datasets_software_product_fit.md`.

## Q1. Existing products by workflow stage, and what they cost

### Takeaway
Each stage has a mature tool, but no single tool covers field to finance. Prices are published only at the low end:
- MX Deposit: about US$3.1–3.7k per user-year.
- Metashape: US$179 or US$3,499 perpetual.
- Pix4Dmapper: about US$4k per year.
- QFieldCloud: roughly €18–28 per user-month.
- Starlink Malaysia: RM220–425 per month.

Geology, modelling, planning, ESG and LIMS suites (Leapfrog/Evo, Vulcan, Deswik, Datamine, acQuire, Enablon, LabWare) are "contact sales". The "AI exploration" firms are mostly explorers that own projects, or services firms, not off-the-shelf SaaS.

### Cited Findings
**Field data capture**
- FieldMove (Petex, iPad) is a map-based digital geological mapping app. It caches Mapbox online maps for offline use and imports georeferenced MBTiles/GeoTIFF basemaps that work offline. It exports to Move (.mve), CSV and KMZ. App-store reviews report crashes when taking photos. FieldMove Clino (iPhone) is a separate compass-clinometer app with offline basemaps. — [Apple App Store FieldMove](https://apps.apple.com/gb/app/fieldmove/id968405777); [Google Play FieldMove](https://play.google.com/store/apps/details?id=com.mve.fieldmove); [FieldMove Clino](https://apps.apple.com/au/app/fieldmove-clino/id647463813)
- StraboField is the current name of the StraboSpot mobile app (formerly StraboSpot2). Listings call it "fully functional offline", with downloadable custom and built-in basemaps. It syncs to the StraboSpot.org data system once online. The system is open source and NSF-funded, developed at the University of Kansas, with code on GitHub (release notes up to about late April 2026). Its focus is structural geology and tectonics, expanding to petrology and sedimentology. — [App Store StraboField](https://apps.apple.com/us/app/strabofield/id1555903455); [App Store StraboSpot](https://apps.apple.com/dk/app/strabospot/id1221659633)
- QField / QFieldCloud (OPENGIS.ch) has a free Community plan; third-party reviews put its sync space at 100 MB. Paid tiers are Flat (fixed per user per month) and Flex (per active user). A review gives Flat from €18 and Flex €28 per user-month, but the official page snippet shows "€25/month annual flat rate · 10 GB". **The two price sources conflict.** The docs warn that sharing one account across devices causes "synchronization errors, data loss, or data corruption". QFieldCloud is open source on GitHub. — [QFieldCloud pricing](https://qfield.cloud/pricing); [QField docs](https://docs.qfield.org/get-started/storage-qfc); [europeanpurpose.com review](https://europeanpurpose.com/tool/qfield); [GitHub QFieldCloud](https://github.com/opengisch/QFieldCloud)
- Mergin Maps (a QGIS-based competitor) claims "160,000+ users in 150+ countries"; pricing is on its page (figures not retrieved). — [Mergin Maps pricing](https://merginmaps.com/pricing)
- ArcGIS Field Maps and Survey123 come with the Mobile Worker user type (also Creator and GIS Professional). Offline use is through mobile map packages and offline-enabled web maps. Survey123 "can work fully offline and sync automatically". Esri gives prices by quote ("talk to an Esri representative"). — [Esri Field Maps store](https://www.esri.com/en-gb/store/arcgis-apps/collector-for-arcgis); [Esri Mobile Worker](https://www.esri.com/en-us/arcgis/products/user-types/explore/mobile-worker); [Esri Survey123](https://www.esri.com/en-us/arcgis/products/arcgis-survey123/overview)

**Drone data processing**
- Agisoft Metashape costs US$179 perpetual (Standard) or US$3,499 (Professional). Pix4Dmapper is reported at about US$332.50/month or US$3,990/year. DJI Terra figures conflict across sources: about US$999/yr, about US$1,680 Standard, or US$2,780/yr. Most of these sources are third-party blogs, and Pixpro is a competing vendor. — [Pixpro 2026 price roundup](https://www.pix-pro.com/blog/photogrammetry-software-prices-2026); [SkyeBrowse Pix4D vs Metashape](https://www.skyebrowse.com/news/posts/pix4d-vs-metashape); [Capterra Metashape](https://www.capterra.com/p/234744/Agisoft-Metashape/); [itechguides DJI Terra vs Pix4D](https://www.itechguides.com/compare/dji-terra-vs-pix4dmapper/)
- Drone geophysics as a service is active in the region. Indian startup Squadrone Infra and Mining reports drone-based geophysical surveys for nickel, gold, bauxite and coal in Kalimantan and Sulawesi (Indonesia). — [Outlook Startup](https://startup.outlookindia.com/sector/saas/bengaluru-s-drone-start-up-squadrone-collaborates-with-geodia-industries-news-10396)

**Drillhole and sample database, chain of custody**
- MX Deposit (Seequent, cloud drillhole and sample logging). Seequent pages reportedly list:
  - Standard user: about US$3,130/yr (US$520/month if billed monthly); another Seequent page says US$3,515/yr.
  - Reviewer: US$1,065/yr (US$180/month).
  - Shift (concurrent) user: US$4,270/yr, or US$4,800 on another page.
  - Enterprise: custom.
  - A reseller quotes US$3,705 Standard, US$5,055 Shift and US$1,265 Reviewer.
  **The figures differ by page, region and date.** — [Seequent MX Deposit pricing](https://www.seequent.com/company/partners/mx-deposit/pricing/); [Seequent RU product plan](https://www.seequent.com/ru/product-plan/mx-deposit); [Enterprise DNA](https://enterprisedna.co/omni/instead-of/mx-deposit/pricing)
- acQuire GIM Suite markets "a transparent chain of custody" that prevents unauthorised modification. acQuire's partner booklet says Imdex sensor data "flow from the field directly into your GIM Suite database" with metadata "providing chain of custody information". Datamine (Studio RM, Discover) is listed as a GIM Suite partner. These are vendor claims. — [acQuire technology partners booklet 2023](https://www.acquire.com.au/wp-content/uploads/2023/12/acQuire_our-technology-partners_4_web.pdf); [acQuire booklet 2019](https://www.acquire.com.au/wp-content/uploads/2019/07/acQuire-technology-partners-booklet-3.2-v1.pdf)

**Geology and modelling platforms (cloud)**
- Seequent Evo exposes developer APIs:
  - An open-source Python SDK (Apache 2.0) with packages for files, geoscience objects (points, grids, variograms), block models, colormaps, widgets and compute.
  - `evo-schemas`, which defines metadata and serialisation of geoscience objects.
  - A Block Model REST API (v1.25.0, OpenAPI spec) with versioned block models, sub-blocking and partial column/sub-volume updates.
  - Data converters (e.g. UBC to Evo).
  - Access requires Python ≥3.10 and an app registered with Bentley. — [Seequent developer docs](https://developer.seequent.com/docs/sdk/evo-python-sdk); [PyPI evo-sdk](https://pypi.org/project/evo-sdk/); [PyPI evo-blockmodels](https://pypi.org/project/evo-blockmodels/); [PyPI evo-schemas](https://pypi.org/project/evo-schemas/); [Block Model API](https://developer.seequent.com/docs/api/blockmodel/block-model-api); [evo-data-converters-ubc](https://pypi.org/project/evo-data-converters-ubc/)

**Robotics fleet and data tooling**
- Foxglove has Free, Pro, Enterprise and Academic plans (prices not retrieved). Remote access and teleoperation are on Pro and Enterprise. ROS docs say it is free for individuals, small teams and academics; this may be dated. Foxglove 2.0 merged the UI and changed pricing. It reads ROS 2 live via Foxglove Bridge and recorded `.mcap` files. **MCAP is the default rosbag2 storage format from ROS 2 Iron.** — [ROS docs: Foxglove](https://docs.ros.org/en/lyrical/Related-Projects/Visualizing-ROS-2-Data-With-Foxglove.html); [Foxglove pricing](https://www.foxglove.dev/pricing); [Open Robotics Discourse, Foxglove 2.0](https://discourse.openrobotics.org/t/foxglove-2-0-integrated-ui-new-pricing-and-open-source-changes/36583); [Voxel51 vs Foxglove](https://voxel51.com/compare/voxel51-vs-foxglove); [ROS Discourse MCAP](https://discourse.ros.org/t/new-ros-2-support-for-recording-data-directly-to-mcap-files/27735)

**AI exploration platforms**
- VRIFY launched DORA (AI-assisted mineral discovery, part of "VRIFY Predict") at PDAC 2025 with a C$12.5M Series B (about C$30M raised in total). A second-generation DORA was shown at PDAC 2026. About 30 early clients are reported, and VRIFY says it partners with nearly 200 companies in 70 countries. The pricing page gives no figures; implementation follows "milestones", which suggests a services-heavy model. — [Newswire Series B](https://www.newswire.ca/news-releases/vrify-lands-12-5m-series-b-to-advance-dora-the-world-s-first-ai-assisted-mineral-discovery-platform-828597303.html); [VRIFY DORA](https://vrify.com/dora-platform); [VRIFY PDAC 2026 launch](https://vrify.com/lp/pdac-2026-product-launch); [VRIFY pricing](https://vrify.com/pricing)
- Earth AI combines AI discovery software with its own drilling hardware and acts as an explorer. It self-reports a "75% discovery rate" and reports six prospects (tungsten, cobalt, gold) in Australia. — [TechCrunch Mar 2025](https://techcrunch.com/2025/03/25/earth-ais-algorithms-found-critical-minerals-in-places-everyone-else-ignored); [Mining.com](https://www.mining.com/earth-ai-unveils-six-new-mineral-prospects-in-australia/)
- GoldSpot Discoveries (TSXV: SPOT) had more than 80 geoscientists and data scientists and later created EarthLabs, with fintech and exploration-tech segments. It is a services and investment model. — [Mining.com GoldSpot listing](https://www.mining.com/first-ever-mining-ai-company-goes-public/); [Mining.com EarthLabs](https://www.mining.com/goldspot-creates-earthlabs-to-reflect-growing-exploration-expertise/)

**Connectivity hardware cost (Malaysia)**
- Starlink Malaysia:
  - Roam plan: RM220/month for 50 GB or RM425/month unlimited (2025 reports).
  - Standard kit: RM1,600; Starlink Mini kit: RM930 (Sep/Oct 2025).
  - Residential Lite: RM129/month (May 2025).
  - Launch pricing in July 2023 was RM220/month for 100 Mbps residential.
  - The earlier 2024 Roam price (RM700–940) is outdated. — [SoyaCincau Mini](https://soyacincau.com/2025/09/20/starlink-mini-malaysia-available-price/); [Lowyat Mini RM930](https://www.lowyat.net/2025/366774/starlink-mini-kit-now-available-in-malaysia-for-rm930/); [SoyaCincau Residential Lite](https://soyacincau.com/2025/05/23/starlink-residential-lite-plan-malaysia-price/); [The Star 2023 launch](https://www.thestar.com.my/tech/tech-news/2023/07/25/starlink-offers-100mbps-satellite-broadband-for-rm220-monthly-without-contract)

### Inferences
- A realistic budget for a junior's tool stack is: MX Deposit (about US$3–4k per seat) + QField/Survey123 + Metashape Pro (US$3.5k one-off) + Leapfrog (about US$15–30k/yr, from the earlier notes) + spreadsheets for economics. That comes to roughly US$25–50k/yr for a small team before ESG or planning software. A field-to-finance product priced around US$5–15k/yr per team would undercut this. That figure is an inference; no willingness-to-pay data was found.
- The AI exploration players (VRIFY, Earth AI, GoldSpot, KoBold) sell outcomes or services, or own projects. A builder should treat them as possible data or integration partners, or as channels, not as head-on SaaS rivals.
- Seequent Evo's open Python SDK, schemas and OpenAPI block-model API make "push to Evo" a cheap way to interoperate with Leapfrog shops.

### Gaps
- No public prices were retrieved for Leapfrog annual seats, Micromine Origin, Datamine (Studio, Fusion), Maptek Vulcan/Evolution, Deswik, Whittle, MineRP, Imdex Hub-IQ, LabWare, Enablon, Intelex, ioGAS or Esri Mobile Worker. All are "contact sales". From background **(unverified)**: Esri Mobile Worker has historically listed around US$350–400/user/yr; Deswik is Sandvik-owned; Datamine is owned by Constellation Software.
- "OreFox" returned no results this session. "DORIS" was not searched. Mappt was not searched.
- No independent user reviews were collected for Leapfrog, Deswik or Vulcan complaints. App-store crash reports (FieldMove) and QField multi-device sync warnings are the only "complaint" evidence found.

## Q2. Gaps in the market (juniors, offline, chain of custody, sensor-to-drillhole integration, local permits)

### Takeaway
The gaps in the brief are real and only partly addressed:
- Offline capture is solved for maps and forms (QField, StraboField, Survey123), but these tools are not linked to sample custody, lab return or drillhole databases.
- Chain of custody exists only inside enterprise databases (acQuire, MX Deposit).
- Drone and robot sensor streams (MCAP, point clouds) and geochemistry/drillhole databases have no common home.
- Malaysian permits run through each state with federal overlays (Mineral Development Act 1994, EQA 1974, the 2025 REE SOPs). No software for this workflow was found.

### Cited Findings
- Malaysia's sequence is an exploration licence, then a mining lease, issued in turn by **state governments**. REE mining is subject to the national REE mining SOPs (approved September 2025), the Mineral Development Act 1994, the Environmental Quality Act 1974 and state mineral law. A moratorium on raw REE exports remains. — [The Vibes](https://www.thevibes.com/articles/news/112604/govt-approves-rare-earth-mining-sops-maintains-export-moratorium); [Berita Harian Nov 2026](https://www.bharian.com.my/amp/berita/nasional/2026/11/1729144/bhplus)
- In August 2025 NRES said it would not set up a central REE regulator, citing the Constitution and state objections. States see one as a takeover of state resources. — [The Star, "Ambition meets reality in rare earths", Feb 2026](https://www.thestar.com.my/business/business-news/2026/02/19/ambition-meets-reality-in-rare-earths); [Malay Mail Nov 2026](https://www.malaymail.com/news/malaysia/2026/11/25/malaysia-identifies-nearly-275000-tonnes-of-rare-earth-resources-says-minister/244710)
- Kelantan in practice: the state issued a Proprietary Mining Licence for exploration (Gua Musang, with Japanese collaboration). Any mining needs an approved Operational Mining Scheme and JMG monitoring. — [The Star May 2026](https://www.thestar.com.my/news/nation/2026/05/24/kelantan-explores-ree-potential-in-gua-musang); [Malay Mail May 2026](https://www.malaymail.com/amp/news/money/2026/05/24/kelantan-begins-exploring-rare-earth-reserves-in-gua-musang-with-japanese-collaboration/221244)
- Scale: the minister cited 274,887 t of surveyed REE resources (JMG, as of 2025), with the largest deposits in Terengganu, Kelantan, Perak, Pahang and Kedah. A headline estimate of 16.1 Mt was also reported (Nov 2026). **These are different measures; the sources conflict on framing.** — [Malay Mail Nov 2026](https://www.malaymail.com/news/malaysia/2026/11/25/malaysia-identifies-nearly-275000-tonnes-of-rare-earth-resources-says-minister/244710); [The Star Nov 2026](https://www.thestar.com.my/news/nation/2026/11/25/malaysia-has-estimated-161-million-metric-tonnes-of-rare-earth-resources-says-minister)
- Downstream demand: Lynas' Malaysian operating licence was renewed for 10 years (March 2026). Carester (France) and Malaco Mining plan a rare earth separation plant in Perak. The first export of REEs under the new rules was allowed in October 2026. — [The Star Mar 2026](https://www.thestar.com.my/business/business-news/2026/03/02/malaysia-renews-lynas-rare-earths-operating-licence-for-10-years); [Mining Weekly Oct 2026](https://www.miningweekly.com/article/malaysia-allows-first-export-of-rare-rare-earths-under-new-rules-2026-10-22); [The Star Aug 2026](https://www.thestar.com.my/business/business-news/2026/08/08/malaysias-rare-earth-moment)
- Industry commentary says miners face "significant difficulty securing exploration and mining licences" in Malaysia. — [The Star Feb 2026](https://www.thestar.com.my/business/business-news/2026/02/19/ambition-meets-reality-in-rare-earths)
- Chain of custody across vendors works today through point integrations (Imdex sensors to acQuire with custody metadata), not an open standard. — [acQuire partners booklet](https://www.acquire.com.au/wp-content/uploads/2023/12/acQuire_our-technology-partners_4_web.pdf)
- JMG is building drone capacity: DronesKaki trained JMG officers from Pahang, Kedah and Terengganu, framed as "digital transformation in Malaysia's geoscience sector". — [DronesKaki](https://droneskaki.com/blogs/event-news/inspections-slope-surveillance-for-landslide-mapping-mines-area-generate-3d-model-of-elevation-for-earth-surface-etc)

### Inferences
- The most defensible wedge is a **"permit-aware project record"**: one place holding the EL/ML/OMS milestones per state, field observations, sample custody events and lab returns, with Bahasa Malaysia and English forms. It should not aim to beat Leapfrog at modelling. No product doing this for Malaysian state workflows was found. That is absence of evidence, not proof.
- REE work in Malaysia is mostly ionic-adsorption clay. Shallow auger or pit sampling with many samples per hectare makes sample tracking and lab turnaround the bottleneck, more than deep drillhole modelling. (Background **(unverified)**; see the earlier REE notes in `research_notes/Gold and REE discovery case studies/ree_clay_and_recent_discoveries.md`.)
- Federal–state fragmentation means permit templates must be per-state configuration, not hard-coded.

### Gaps
- The exact Mineral Development Act 1994 / state Mineral Enactment procedural steps, forms and fees were not retrieved. Sabah and Sarawak have separate regimes (the Sarawak Minerals Ordinance, **(unverified)**) that were not researched.
- No Southeast Asian mining-software vendors were found. The local players found were drone service firms (Aerodyne; Terra Drone Malaysia in Cyberjaya), not software platforms. — [Geospatial World Terra Drone Malaysia](https://resource.geospatialworld.net/company/terra-drone-technology-malaysia)
- No evidence was found on how JMG receives data (digital submission portals, formats).

## Q3. Standards and formats to build on

### Takeaway
Build on open, cloud-native formats:
- OMF v2 (ZIP + JSON index + Parquet arrays, still beta) for mining models.
- COG (OGC standard) and STAC for rasters and drone orthomosaics.
- GeoParquet/GeoPackage for vectors and tables.
- MCAP (the ROS 2 default since Iron) for robot logs.
- OGC SensorThings API 1.1 (with MQTT) for sensor streams.
- Seequent Evo schemas/APIs as the bridge to the incumbent.

### Cited Findings
- OMF v2 is a ZIP archive (ZIP64) with a gzip-compressed JSON index (`index.json.gz`) and arrays stored as Parquet. The Rust reference library is 0.2.0-beta.1 and warns of backwards-incompatible changes. The Python API is 2.0.0a0, "under active development". v1 is still the stable PyPI release. Mira Geoscience maintains a fork (`mira-omf` 3.x). — [omf-rust format](https://gmggroup.github.io/omf-rust/format.html); [omf-rust](https://gmggroup.github.io/omf-rust); [PyPI omf 2.0.0a0](https://pypi.org/project/omf/2.0.0a0/); [PyPI mira-omf](https://pypi.org/project/mira-omf)
- OGC SensorThings API Part 1 Sensing v1.1 is an OGC Implementation Standard published 2021-08-04 and "mostly backwards compatible" with 1.0. Extensions include STAplus 1.0 (same web API and MQTT) and STA-WebSub. — [OGC 18-088](https://docs.ogc.org/is/18-088/18-088.html); [OGC 22-022r1 STAplus](https://docs.ogc.org/is/22-022r1/22-022r1.html)
- Cloud Optimized GeoTIFF v1.0 is an OGC Standard and one of the preferred formats in STAC catalogues, alongside Zarr, COPC and GeoParquet as cloud-optimised formats. — [OGC news (COG adoption)](https://stage24.ogc.org/?p=8799); [OGC 24-032r1](https://docs.ogc.org/is/24-032r1/24-032r1.html)
- MCAP is the default `ros2 bag` storage from Iron. Foxglove reads `.mcap` and live ROS 2. — [ROS docs](https://docs.ros.org/en/lyrical/Related-Projects/Visualizing-ROS-2-Data-With-Foxglove.html); [Foxglove MCAP](https://foxglove.dev/product/mcap)
- Seequent Evo publishes `evo-schemas` and an OpenAPI Block Model API. — [PyPI evo-schemas](https://pypi.org/project/evo-schemas/); [Block Model API](https://developer.seequent.com/docs/api/blockmodel/block-model-api)
- FieldMove exports .mve/CSV/KMZ and imports MBTiles/GeoTIFF basemaps. StraboSpot syncs to its own data system. Both are de facto capture formats to import. — [FieldMove App Store](https://apps.apple.com/gb/app/fieldmove/id968405777); [StraboField](https://apps.apple.com/us/app/strabofield/id1555903455)

### Inferences
- The internal canonical store is Postgres/PostGIS on the server and SQLite/GeoPackage on the device. Interchange is GeoParquet for tables, COG + STAC for rasters, COPC/LAZ for point clouds, OMF v2 for models, and MCAP for robot runs. OMF v2 already uses Parquet, so a Parquet-centric lake aligns with it.
- Drillhole tables should use the collar/survey/interval convention (from/to with lithology, assay and QAQC). Because OMF is still beta, also keep an "export as Leapfrog-ready CSV" path.
- Sensor streams: device to (LoRaWAN or MQTT) to SensorThings-shaped Things/Datastreams/Observations. That way a soil-gas probe, a handheld pXRF and a drone magnetometer all land as Observations tied to a FeatureOfInterest (sample site or hole).

### Gaps
- No primary source was retrieved this session for GeoParquet 1.1 status, the STAC spec version, GeoPackage, COPC or LAS 1.4/LAZ. Background **(unverified)**: GeoParquet 1.1 was released in 2024; GeoPackage is an OGC standard; COPC is an open spec built on LAZ 1.4.
- There is no open standard for sample chain-of-custody events in mining. Lab-return formats such as SIF/CSV from ALS, SGS and Intertek were not researched.

## Q4. Connectivity in Malaysian jungle and offline sync patterns

### Takeaway
Official coverage figures count populated areas: 99.71% nationally by end-2025, about 92% in Sarawak by mid-2025, and about 88% in Sabah in 2022. They say nothing about forest interiors, so field crews should assume no signal.
- Starlink is licensed: a 10-year NFP/NSP licence from July 2023, 100% foreign-owned under a waiver. It is cheap enough for camp backhaul (Mini RM930 + RM220–425/month).
- LoRaWAN uses the AS923 sub-bands at 919–924 MHz under MCMC class-assignment limits, but the evidence is community-sourced.
- The app must be truly local-first. Postgres↔SQLite sync engines (PowerSync, Electric) suit relational data. CRDTs (Automerge) suit document-like notes.

### Cited Findings
- MCMC granted Starlink Internet Services Malaysia Sdn Bhd an NFP and NSP licence on 17 July 2023 for 10 years. It waived the 49% foreign-equity cap and gave 12 months to start operations. Reports say no co-existence study was done before the licence; MCMC said there were no interference complaints. — [Malay Mail Jul 2023](https://www.malaymail.com/news/malaysia/2023/07/25/mcmc-starlink-allowed-to-operate-in-malaysia-as-a-100pc-foreign-owned-entity/81604); [The Star Jul 2023](https://thestar.com.my/tech/tech-news/2023/07/20/malaysia-issues-license-to-elon-musks-starlink-to-bring-internet-services-to-remote-areas); [Malay Mail Sep 2023](https://www.malaymail.com/news/tech-gadgets/2023/09/08/mcmc-says-co-existence-study-not-done-for-starlink-before-green-light-given-to-operate/89669)
- Coverage figures:
  - National internet coverage in **populated areas**: 99.71% as of 31 Dec 2025 (minister).
  - Sarawak: 91.93% as of July 2025, up from 73.67% in 2020.
  - Sabah populated-area 4G: 88.06% in Q1 2022.
  - JENDELA Phase 2 will focus on Sabah and Sarawak.
  - 52 schools still had no 4G as of November 2026.
  — [Bernama](https://bernama.com/en/news.php?id=2636068); [The Star Aug 2025](https://www.thestar.com.my/news/nation/2025/08/20/sarawaks-internet-coverage-increased-to-9193-under-jendela-says-fahmi); [MOSTI/Borneo Post 2022](https://www.mosti.gov.my//wp-content/uploads/repository/keratan_akhbar/2022/11%20-%20November%202022/30.11.2022_BORNEO%20POST%20(KUCHING)_MOSTI%20-%204G%20Coverage%20In%20Populated%20Ares%20In%20Sabah%20Increases%20To%2088.06%20Per%20Cent.pdf); [The Vibes](https://www.thevibes.com/articles/education/129996/fifty-two-schools-still-without-4g-coverage-as-govt-pushes-rural-connectivity)
- LoRaWAN in Malaysia (community and forum sources, **to verify with MCMC**):
  - MCMC Class Assignment No. 1 of 2017 is quoted as 916–919 MHz at 25 mW EIRP with under 1% duty cycle or FHSS/LBT, and 919–923 MHz at 500 mW EIRP.
  - The SRD spec is quoted as 923–924 MHz at 500 mW with 1% duty cycle.
  - Malaysia is not in TTN's country table; forum users map it to AS923.
  - The 915 MHz US plan is reportedly not allowed. — [TTN forum "Gateway for Malaysia"](https://www.thethingsnetwork.org/forum/t/gateway-for-malaysia/416?page=4); [TTN frequencies by country](https://www.thethingsnetwork.org/docs/lorawan/frequencies-by-country/)
- Sync engines (Electric, PowerSync, Zero) mirror Postgres to local SQLite. CRDT libraries (Automerge, Yjs) work at the document layer. PowerSync "does not use CRDTs" but supports offline writes. Per PowerSync (a vendor), "electric-next" did not sync into local SQLite. A practitioner advises shipping a plain server first unless offline is the feature. — [PowerSync: ElectricSQL vs PowerSync](https://powersync.com/blog/electricsql-vs-powersync); [Smashing Magazine May 2026](https://smashingmagazine.com/2026/05/architecture-local-first-web-development/); [DEV, CRDTs for offline mobile](https://dev.to/software_mvp-factory/crdts-for-offline-first-mobile-sync-1mja)
- QField's docs warn of data corruption when one account is shared across devices. Offline sync needs per-device identity. — [QField docs](https://docs.qfield.org/get-started/storage-qfc)

### Inferences
- Offline is the core feature here, so local-first is justified. Recommended pattern:
  - Each device holds SQLite/GeoPackage plus an **append-only event log**: observation created, sample bagged, sample dispatched, custody transferred, lab received.
  - Events are immutable and signed with the device and user ID.
  - Sync is "merge logs, then derive state". This avoids most CRDT conflicts on custody, which is naturally append-only.
  - Use a sync engine (PowerSync-style) for reference tables (projects, permits, hole plans) and CRDTs only for free-text notes and sketches.
- Recommended camp kit: Starlink Mini as backhaul, a LoRaWAN gateway at camp for sensors (AS923 at 919–923 MHz, within the quoted power limits), and a store-and-forward sync to the cloud. Without Starlink, physical sync by laptop or USB at a town is the fallback, so the sync log must be exportable as a file bundle.
- Heavy media should be lazy-uploaded: drone imagery (tens of GB per flight) and MCAP runs. Upload thumbnails and metadata over Starlink, and ship raw data on disk. The STAC catalogue entry records "asset exists, location: disk #N" until the upload lands, which maps to the repo's `Known<T>` absent/reported states.

### Gaps
- No primary MCMC document was retrieved for LoRaWAN or SRD limits. No information was found on whether LoRaWAN gateways need an apparatus assignment.
- No Starlink coverage or service-quality data under the Borneo rainforest canopy was found. Canopy blockage is a known issue for satellite dishes (background **(unverified)**).
- Starlink licence conditions beyond 2023 (local-gateway or lawful-intercept requirements) were not retrieved.

## Q5. Recommended architecture, reuse of subsurface-workbench, security and sovereignty

### Takeaway
Build a **new app (separate repo or monorepo app)** with these parts:
- **Local-first field PWA/mobile capture.**
- **Postgres/PostGIS core with an append-only custody/event ledger.**
- **Object store with a STAC catalogue** for drone, robot and raster assets.
- **Python compute workers** (gstools, SimPEG, GemPy) behind a job queue.
- **Exports to OMF v2, Evo and CSV.**

From subsurface-workbench, reuse the pure TS core:
- the `Known<T>` provenance type;
- minimum-curvature desurvey;
- the CSV/LAS/SEG-Y adapters and normaliser;
- CRS (extended to Malaysian datums);
- the seeded Monte Carlo sampler;
- the three.js WebGPU scene, picking, view cube and section plane.

Do not reuse the oil-and-gas-specific modules (casing, hydraulics, OSDU/PPDM/WITSML).

Host in Malaysia, or offer on-prem for state agencies. The amended PDPA (2024–25) dropped the whitelist and added breach notification and DPO duties.

### Cited Findings
**Repo facts (read-only skim)**
- Packages "store nothing and fetch nothing", and the host owns data and persistence. `@ikhmalputra/subsurface-core` holds minimum-curvature trajectory and a planner, LAS 2.0 and SEG-Y parsing, CRS/GIS (WGS84, Web Mercator, WGS84/NAD83 UTM) and validated contracts. `@ikhmalputra/subsurface-react` holds well section, log tracks, seismic, 3D scenes and the GIS map. Neither is published. — `/home/user/subsurface-workbench/README.md`
- Minimum curvature reproduces published FORGE positions to 2.6 mm (checked October 2026). — `/home/user/subsurface-workbench/README.md`
- The 3D stack is the three.js WebGPU renderer with WebGL 2 fallback, TSL shaders, a 26-view cube, a capped section plane, meshopt glTF and a compute worker for parsing. — `/home/user/subsurface-workbench/README.md`
- `Known<T>` has three states (reported with a `Source {document, at, url, sha256}`, derived with `from`, and absent with `why`). Its rule is "nothing is invented". — `/home/user/subsurface-workbench/packages/core/src/known.ts`
- File adapters live in `packages/core/src/files/` (classify, csv, csv-fields, csv-records, las-records, segy-volume, units, witsml-records). Storage helpers (`storage/`: broker, upload, ranges, jobs, http, azure-blocks) and the OSDU/PPDM/ETP adapters also exist. — repo listing
- `apps/deck/src/data/volumetrics-model.ts` is a seeded (mulberry32) triangular-range Monte Carlo with industry P90/P10 convention. Its inputs are oil and gas (NTG, porosity, Sw, FVF). — `/home/user/subsurface-workbench/apps/deck/src/data/volumetrics-model.ts`
- The data-integration UX decides first and groups faults by cause; "a guess is never applied by itself". — `/home/user/subsurface-workbench/docs/DATA_INTEGRATION.md`

**External facts**
- PDPA (Amendment) Act 2024 came in in phases:
  - Phase 1, January 2025: administrative changes.
  - Phase 2, April 2025: "data controller" terminology, biometric data as sensitive, new cross-border rules.
  - Phase 3, June 2025: mandatory DPO, breach notification, portability.
  - The whitelist was removed. Cross-Border Transfer Guidelines (29 April 2025) allow transfer under listed conditions (e.g. contracts, certifications).
  - Data Breach Notification and DPO guidelines were issued 25 February 2025.
  - **Sources differ on exact dates.** — [Mayer Brown Jul 2025](https://www.mayerbrown.com/en/insights/publications/2025/07/from-legislative-reform-to-practical-guidance-key-amendments-to-malaysias-pdpa-and-the-launch-of-cross-border-transfer-guidelines); [Baker McKenzie](https://insightplus.bakermckenzie.com/bm/data-technology/malaysia-personal-data-protection-amendment-act-2024-to-come-into-force); [CMS](https://cms.law/en/int/legal-updates/malaysian-guidelines-on-cross-border-data-transfers); [Chambers 2026](https://practiceguides.chambers.com/practice-guides/data-protection-privacy-2026/malaysia)
- States guard control of mineral resources; NRES declined to centralise REE regulation. Agency customers will be state-level and sovereignty-sensitive. — [The Star Feb 2026](https://www.thestar.com.my/business/business-news/2026/02/19/ambition-meets-reality-in-rare-earths)
- The Evo Python SDK (Apache 2.0) and block-model API allow programmatic push and pull. — [Seequent developer docs](https://developer.seequent.com/docs/sdk/evo-python-sdk)
- OSS compute: SimPEG (inversion) and GemPy (implicit modelling) are covered in the earlier notes. — `research_notes/Gold and rare earth discovery data/datasets_software_product_fit.md`

### Inferences
**Module transfer map** (inference from the repo skim):

| Workbench piece | Reuse in the new app | Change needed |
|---|---|---|
| `Known<T>` + `Source{sha256}` | Core of the sample and assay provenance model: every assay is `reported` (lab certificate, page, hash), every composite `derived`, every missing QAQC `absent` | Add `custodyChain` events and lab certificate IDs |
| Minimum-curvature `trajectory.ts` | Drillhole desurvey (collar + survey to xyz at from/to intervals) | Interval compositing and downhole interpolation of assays |
| `files/` adapters, classify, units, normaliser UX | Import collar/survey/assay/lith CSVs, lab SIF/CSV, FieldMove CSV, StraboSpot exports, LAS (downhole geophysics) | New adapters: OMF v2, GeoPackage, GeoParquet, COG/STAC, MCAP metadata, ASEG-GDF2 |
| CRS/GIS | Base for maps | Add Malaysian datums: GDM2000 / MRSO / Borneo RSO, Cassini state grids **(unverified EPSG codes; verify)** |
| three.js WebGPU scenes, picking, view cube, section plane, labels | 3D view of drillholes, block models, drone meshes and point clouds | Add a block-model voxel renderer, COPC point-cloud streaming, a glTF terrain mesh from photogrammetry |
| Seeded Monte Carlo (`volumetrics-model.ts`) | Pattern for resource tonnage × grade × recovery × price × cost (NPV P90/P50/P10) | Replace O&G inputs; move into core as a generic triangular/lognormal sampler |
| `edit-history`, what-if/apply/undo | Scenario economics and pit-shell what-if | — |
| Compute worker | Browser-side parsing | Heavy geostatistics stays server-side (Python) |
| O&G modules (casing, hydraulics, torque-drag, OSDU/PPDM/WITSML) | Not reused | — |

**What to build new**
1. A field capture PWA (or Capacitor/React Native shell) with offline basemaps (MBTiles/PMTiles), forms in BM/EN, photos, GPS, structural measurements, sample bag/barcode/QR scanning, and an append-only event log.
2. A sample/LIMS-lite service: custody events, dispatch manifests, lab-return import with QAQC (blanks, standards, duplicates) control charts.
3. Drone and robot ingestion: watch-folder or upload to object storage, a STAC item per flight or run, COG ortho and DEM, COPC point cloud, MCAP indexed by time and position, magnetometer or radiometrics as SensorThings Observations.
4. Targeting: GIS layers plus MPM-with-uncertainty (from the earlier notes).
5. Resource: Python gstools/pyKriging-style variography and kriging → block model → OMF/Evo export. Present it as "indicative, Competent Person to sign".
6. Mine plan and economics: simple pit or bench schedule plus Monte Carlo NPV. Defer to Deswik/Whittle for real optimisation.
7. A permits/ESG register: per-state EL/ML/OMS/EIA milestones, conditions, community engagement logs and evidence attachments.

**Backend.** Postgres + PostGIS for the system of record, plus a sync engine to device SQLite. Object storage (S3-compatible, Malaysian region or on-prem MinIO). A job queue (e.g. Celery/Arq or Temporal) for Python workers: gstools, SimPEG, GemPy, PDAL/GDAL. A TypeScript API (Node/Hono or tRPC) sharing the core package types. This respects the repo's "packages fetch nothing" rule: the host app owns I/O.

**Security and sovereignty.**
- Per-tenant encryption keys.
- An immutable audit log (hash-chained custody events reuse `sha256` in `Source`).
- Role-based access (field tech, geologist, CP reviewer, regulator read-only).
- Store data in Malaysia by default. Exploration data is commercially sensitive and state-controlled.
- PDPA applies mainly to personnel and community/landowner records (names, IC numbers, biometrics, GPS tracks of staff). Plan a DPO, breach response, and cross-border-transfer basis if a non-MY cloud is used.

**SaaS vs on-prem.** Multi-tenant SaaS (hosted in a Malaysian region) for juniors and consultants. A single-tenant or on-prem deployment (the same containers) for state agencies, state mining companies and JMG. Offline-first clients make on-prem feasible because the server need not be internet-facing.

### Gaps
- No source was retrieved for the availability of a Malaysian hyperscaler region in Dec 2026 or government cloud (MyGovCloud) rules. Background **(unverified)**: AWS opened an ap-southeast-5 (Malaysia) region in 2024, and Google and Microsoft have announced Malaysian regions.
- Malaysian datum EPSG codes and Borneo RSO / Cassini specifics were not verified this session.
- The gstools, pyGIMLi and PDAL licences and maturity were not re-checked here.

## Q6. Business model: who pays, pricing benchmarks, local competitors

### Takeaway
Likely payers:
- Juniors and explorers entering Malaysian REE and gold ground under the new SOPs.
- State-linked mining and development companies, and state governments (they issue licences and want resource visibility).
- JMG, as a regulator or data-receiving portal (procurement-driven).
- Consultants and drone or geophysics service firms (Aerodyne, Terra Drone, regional drone-geophysics outfits) as resellers or partners.
- Downstream processors (Lynas; the Carester/Malaco Perak plant) needing feedstock traceability.

Benchmarks: US$3–4k per seat-year for cloud drillhole databases, about €20–30 per user-month for field-sync tools, and five-figure annual for modelling. No Southeast Asian software competitor was found.

### Cited Findings
- MX Deposit is about US$3.1–3.7k per Standard user-year and about US$1.1–1.3k per Reviewer. — [Seequent pricing](https://www.seequent.com/company/partners/mx-deposit/pricing/); [Enterprise DNA](https://enterprisedna.co/omni/instead-of/mx-deposit/pricing)
- QFieldCloud is €18–28 per user-month (review) or a €25/month flat 10 GB tier (official snippet); the two conflict. — [QFieldCloud pricing](https://qfield.cloud/pricing); [europeanpurpose review](https://europeanpurpose.com/tool/qfield)
- VRIFY: about 30 early DORA clients and about 200 partner companies; prices undisclosed. — [Newswire](https://www.newswire.ca/news-releases/vrify-lands-12-5m-series-b-to-advance-dora-the-world-s-first-ai-assisted-mineral-discovery-platform-828597303.html)
- Malaysian government momentum:
  - REE SOPs (Sep 2025).
  - The Lynas licence renewed for 10 years (Mar 2026).
  - Kelantan exploration with a Japanese partner (May 2026).
  - First REE exports under the new rules (Oct 2026).
  - JMG-surveyed resources cited by the minister (Nov 2026).
  — [The Vibes](https://www.thevibes.com/articles/news/112604/govt-approves-rare-earth-mining-sops-maintains-export-moratorium); [The Star](https://www.thestar.com.my/business/business-news/2026/03/02/malaysia-renews-lynas-rare-earths-operating-licence-for-10-years); [The Star](https://www.thestar.com.my/news/nation/2026/05/24/kelantan-explores-ree-potential-in-gua-musang); [Mining Weekly](https://www.miningweekly.com/article/malaysia-allows-first-export-of-rare-rare-earths-under-new-rules-2026-10-22); [Malay Mail](https://www.malaymail.com/news/malaysia/2026/11/25/malaysia-identifies-nearly-275000-tonnes-of-rare-earth-resources-says-minister/244710)
- Local drone players: Terra Drone Technology Malaysia (Cyberjaya; mining among its sectors) and Aerodyne Group (Malaysia-based, in more than 35 countries). DronesKaki trains JMG officers. — [Geospatial World](https://resource.geospatialworld.net/company/terra-drone-technology-malaysia); [PR Newswire DronTech Asia 2025](https://www.prnewswire.com/apac/news-releases/malaysia-gears-up-to-lead-regional-drone-innovation-with-drontech-asia-2025-launch-302468627.html); [DronesKaki](https://droneskaki.com/blogs/event-news/inspections-slope-surveillance-for-landslide-mapping-mines-area-generate-3d-model-of-elevation-for-earth-surface-etc)

### Inferences
- Pricing hypothesis (unvalidated):
  - Field and custody seats at about US$30–60 per user-month.
  - A project/team tier at about US$5–15k/yr including the 3D viewer, QAQC and the permit register.
  - Agency on-prem licences at five to six figures per year plus implementation.
  - Optional per-project data services: legacy report digitisation, drone-data processing pass-through.
- Channel: partner with drone service firms. They already sell to JMG and miners and need a client delivery portal (STAC plus 3D viewer), which is an early revenue path that doesn't depend on selling to explorers.
- Positioning: "the honest project record from jungle to lab to report". Integrate with Leapfrog/Evo, Deswik and Whittle rather than replace them, matching the repo's Known/absent ethos and the JORC/CP limits from the earlier notes.
- Risk: the Malaysian REE pipeline is policy-driven and slow, given licence difficulties and federal–state tension. Indonesia and the Philippines (nickel, gold) are larger regional mining markets to extend into **(unverified market sizing)**.

### Gaps
- No willingness-to-pay data from Malaysian juniors or agencies.
- No information on JMG IT procurement, existing JMG databases, or whether JMG mandates digital submission formats.
- No Southeast Asian mining-software competitors were identified. This needs targeted local searches (Bahasa Malaysia/Indonesia terms) or interviews.
- State mining companies (e.g. Kelantan/Pahang/Perak state economic development corporations) and their tech budgets were not researched.
