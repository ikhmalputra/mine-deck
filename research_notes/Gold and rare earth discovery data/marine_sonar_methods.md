# Marine Sonar and Marine Geophysical Methods for Offshore Gold and Rare Earth Elements (REE)

Research date: 6 Dec 2026. Search budget: about 15 web calls. Two hosts could not be reached from this session (sj.jst.go.jp and eos.org). Those pages were seen only as search snippets, never fetched in full. Several claims below are labelled "background knowledge, not verified this session". The report writer should treat those as unverified.

## 1. What sonar measures, and whether it can detect gold or REE directly

### Takeaway
No. Sonar measures acoustic travel time and echo strength. From those it maps seafloor depth and shape (bathymetry), surface hardness and roughness (backscatter), and sediment layering (sub-bottom profiles and seismic). Gold and REE occur at ppm to low-percent concentrations and have no distinctive acoustic signature. Sonar narrows down *where to sample*. Physical samples (cores, grabs, drill holes) and lab assays are what confirm grade. This is the correction the "sonar + LiDAR scan → pinpoint gold/REE" idea needs.

### Cited Findings
- In the best-documented machine-learning use of sonar for a mineral resource (polymetallic nodules, CCZ), sonar predicts nodule *coverage*, which is a physical property of the seafloor, not metal grade. An AUV mapped 37 km² in the eastern CCZ. More than 30,000 seafloor photos provided the nodule-coverage labels used to train five ML algorithms. Backscatter at 25–55° incidence angles was the top predictor. — [Natural Resources Research 2024 (s11053-024-10393-7)](https://link.springer.com/article/10.1007/s11053-024-10393-7)
- A sidescan backscatter neural network classified nodule abundance with 84% test accuracy (NUS, 2017). A 2020 follow-up added terrain variation to improve it. — [Wong et al. 2017](https://arl.nus.edu.sg/wp-content/publications/LJWong2017_PolymetallicNodules.pdf); [Wong et al. 2020 IEEE JOE](https://arl.nus.edu.sg/wp-content/publications/LJWong2020_JOE_Polymetallic.pdf)
- BGR's German CCZ resource estimate used an artificial neural network. It correlated nodule abundance measured in **box cores** with hydro-acoustic data, so acoustic data interpolates between physical samples. — [Minerals 2021, 11(6):618](https://dx.doi.org/10.3390/min11060618)
- A Japanese government (SIP) program summary says earlier systems "could not detect seafloor massive sulfide (SMS) deposits concealed under the seabed". Detecting concealed SMS needed added non-acoustic geophysics, and results were checked against JOGMEC drill holes. — [Cabinet Office SIP summary](https://www8.cao.go.jp/cstp/panhu/sip_english/p26-29.pdf); [JAMSTEC SIP results 2017](https://www.jamstec.go.jp/sip/pdf/resultList2017_p_e.pdf)
- The Minamitorishima REE mud was found by geochemical analysis of sediment cores, not by sonar (see section 4). — [Kato et al. 2011, Nature Geoscience](https://doi.org/10.1038/ngeo1185); [Takaya et al. 2018, Sci. Rep.](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5893572/)

### Inferences
- Background knowledge, not verified this session. The basic instruments:
  - Multibeam echosounder (MBES): swath bathymetry plus backscatter.
  - Side-scan sonar: high-resolution backscatter imagery, little or no depth information.
  - Sub-bottom profiler (chirp or parametric, about 2–20 kHz): shallow sediment layering, from metres to tens of metres.
  - Multichannel or sparker seismic: deeper structure, from hundreds of metres to kilometres.
  - None measures chemistry.
- Backscatter responds to physical contrasts: rough versus smooth, hard versus soft, nodules versus mud, sulfide chimneys and talus versus sediment. Those contrasts can stand in for ore where the ore is a *physical object at the seafloor* (nodules, crust pavement, sulfide mounds). They do not work for disseminated metal in sediment (REE mud) or fine gold in gravel.
- LiDAR is airborne or terrestrial. Bathymetric (green) LiDAR reaches only a few tens of metres of water depth in clear water, so it does not apply to deep-sea deposits. This is background knowledge; no source was retrieved for it.
- Correct framing for a software builder: acoustic data is a **covariate layer** for prediction. The target labels must come from physical samples (cores, photos, assays).

### Gaps
- No primary acoustics textbook or reference was retrieved this session for penetration depths and frequency ranges. The figures above are background knowledge.
- No published case of sonar "detecting gold" was found. That fits the expected answer, but it rests on absence of evidence.

## 2. How seafloor massive sulfide (SMS) deposits, which contain gold, are found

### Takeaway
SMS exploration is a funnel:
1. Ship multibeam narrows down regional targets (volcanic ridges, back-arc basins).
2. Hydrothermal plume sensing in the water column finds active vents.
3. Near-bottom AUV or deep-tow surveys (high-res multibeam, magnetics, self-potential) map individual mounds. CSEM or seismic is sometimes added to see below the seafloor.
4. ROV sampling and seabed drilling define the resource.

Gold grades can be high (Solwara 1: about 5 g/t Au). Deposits are small (about 1 Mt), and none has been mined commercially.

### Cited Findings
- **Solwara 1 (PNG, Nautilus Minerals) resource:**
  - 2008, first-ever seabed NI 43-101 estimate: Indicated 870 kt @ 6.8% Cu, 4.8 g/t Au, 23 g/t Ag, 0.4% Zn (4% Cu cutoff). Based on 146 core holes plus 133 surface samples and mapping. — [Canadian Mining Journal](https://canadianminingjournal.com/news/copper-gold-zinc-resources-world-s-first-seabed-ni-43-101-numbers)
  - 2011 update: Indicated 1.03 Mt @ 7.2% Cu, 5.0 g/t Au (2.6% CuEq cutoff), or 910 kt @ 7.7% Cu, 5.4 g/t Au (4% Cu cutoff). Contained gold about 166,000 oz, contained Cu about 74,000 t. — [Mining.com](https://www.mining.com/?p=218199); [Mining Technology](https://www.mining-technology.com/news/newsnautilus-minerals-increases-resources-at-png-project)
  - 2018 summary: planned extraction of 900 kt @ 6.4% Cu, 4.6 g/t Au. No mineral reserves were declared and there was no PFS or FS. — [Mining Weekly 2018](https://www.miningweekly.com/article/solwara-1-seafloor-coppergold-project-papua-new-guinea-2018-07-20)
- Solwara 1 magnetics: minimum-structure inversion of seafloor total-field magnetic data from an AUV survey (2006) and two deep-tow surveys (2007, 2016). Hydrothermal alteration destroys magnetite, so sulfide zones show up as magnetic lows. (Mechanism is background knowledge; the survey details are from the paper.) — [PMC7608804](https://pmc.ncbi.nlm.nih.gov/articles/PMC7608804)
- AUV self-potential (SP): JAMSTEC's AUV *Urashima* measured SP over an SMS deposit in 2015 (Sato et al.). Sulfide bodies act as natural batteries (geobattery) and give negative SP anomalies. — [search snippet; Minerals 2023 via DOAJ](https://doaj.org/article/ba6407c2408940c4a01c401373d392ad)
- TAG segment, Mid-Atlantic Ridge 26°N (Blue Mining project): AUV bathymetry, magnetics and SP covered the active TAG mound and several *inactive* sulfide occurrences. The program added reflection/refraction seismic and three types of CSEM. Each method has different resolution and penetration, and rough terrain and navigation cause problems. — [AGU 2017 abstract](https://ui.adsabs.harvard.edu/abs/2017AGUFMGP31A..07G); [GEOMAR report](https://oceanrep.geomar.de/id/eprint/39414/1/3135.pdf)
- CSEM on AUVs for SMS: AUV-towed EM systems were developed by Scripps (Constable). — [UCSD Marine EM Lab](https://marineemlab.ucsd.edu/steve/bio/AUV2.pdf)
- Japan, Okinawa Trough (SIP / JAMSTEC / JOGMEC):
  - A "Survey Protocol for Seafloor Massive Sulfide Deposits" was written for private-sector use, and the program aimed to run multiple AUVs at once to cut cost.
  - In 2016 the protocol detected a **concealed SMS body at >30 m sub-bottom depth** using geophysics. The result matched JOGMEC's drill results. It was applied off Kumejima in 2017.
  - — [Cabinet Office SIP](https://www8.cao.go.jp/cstp/panhu/sip_english/p26-29.pdf); [JAMSTEC SIP results 2017](https://www.jamstec.go.jp/sip/pdf/resultList2017_p_e.pdf)
- JOGMEC announced the Noho site hydrothermal field (Iheya Minor Ridge) in December 2014. Per JAMSTEC, it was confirmed by drilling. — [JAMSTEC 2016 release](https://www.jamstec.go.jp/e/about/press_release/20160209_2/)

### Inferences
- *Inactive* (extinct) sulfide mounds may be the economic targets, because mining active vents is environmentally unacceptable. Inactive mounds give no plume signal, so mound-scale multibeam morphology plus magnetics, SP and CSEM matter most there. This follows from the TAG work, which deliberately covered inactive occurrences.
- In SMS, gold is a by-product of copper-zinc sulfide. Exploration targets the sulfide body, which has strong physical contrasts (conductive, magnetically quiet, often a mound or chimney field). It does not target gold itself.

### Gaps
- No global average SMS gold grade was retrieved (e.g., Hannington et al. compilations).
- The full Eos/Kiel article on comparing exploration methods could not be fetched (eos.org blocked).
- No 2024–2026 JOGMEC SMS discovery announcement was found.
- Nautilus Minerals went bankrupt in 2019 and Solwara 1 was never mined. This is background knowledge; no source was retrieved this session.

## 3. Offshore placer gold (Nome, Alaska) and paleochannel mapping

### Takeaway
Gold in marine placers sits in buried gravels and drowned beach or river channels. Seismic and sub-bottom profiling map the *geometry* (buried channels, gravel layers, depth to bedrock) cheaply. Drilling and bulk sampling are still the only way to measure gold content. Nome is the classic US example.

### Cited Findings
- In 1967 the USGS and US Bureau of Mines ran a high-resolution seismic survey off Nome to find possible offshore gold concentrations. Offshore drill sites were then chosen from the seismic results, and the seismic interpretation was checked against drill logs and bottom samples. — [USGS Professional Paper 759-A](https://pubs.usgs.gov/pp/0759a/report.pdf); [DGGS record](https://dggs.alaska.gov/pubs/id/4038)
- A USGS-linked paper recommends digital 3.5–7 kHz sub-bottom profiling for Alaska seafloor mapping, as "quick and relatively inexpensive compared to offshore drilling programs". It says drilling is the most effective way to define the 3-D distribution of a placer once surface sampling suggests value. — [USGS Circular via DGGS](https://dggs.alaska.gov/webpubs/usgs/c/text/c-1092.pdf)
- Buried channels show up on seismic profiles. The first federal offshore gold placer lease sale was near Nome, where WestGold verified the deposit and proved mining was viable on a 21,750-acre leasehold. — [core.ac.uk MMS paper](https://core.ac.uk/download/357570426.pdf)

### Inferences
- Southeast Asian offshore tin (cassiterite) dredging in Indonesia and Malaysia is the industrial analogue: drowned paleovalleys mapped with seismic, then drilled. No source was retrieved this session.
- Today Nome offshore mining is small-scale summer suction dredging in state leases. This is background knowledge, not verified.

### Gaps
- No 2020s data on Nome offshore lease activity or modern surveys was found.
- No sources were retrieved on marine heavy-mineral sands (e.g., REE-bearing monazite or zircon placers off India, Australia, Namibia). Namibian marine diamonds (De Beers/Debmarine) are another analogue where acoustic paleochannel mapping is central. Not covered this session.

## 4. Deep-sea REE muds (Minamitorishima, Japan)

### Takeaway
REE mud was discovered and delineated by **coring and geochemistry**, not acoustics. Kato et al. (2011) analysed existing DSDP/ODP drill-core sediments, and Japanese cruises later took piston cores near Minamitorishima. Acoustic sub-bottom data can help trace sediment layers between cores. It cannot see REE content.

Japan's first continuous lift of REE mud from about 5,500–6,000 m ran in January–February 2026 using the drillship *Chikyu*. Commercial viability is unproven; a full assessment is due by March 2028.

### Cited Findings
- Kato et al. (2011) proposed Pacific deep-sea mud as an REE resource. This is background knowledge: the study used analyses of more than 2,000 bulk sediment samples from about 78 DSDP/ODP sites. — [Nature Geoscience 4, 535–539](https://doi.org/10.1038/ngeo1185)
- Takaya et al. (2018) described "the tremendous potential of deep-sea mud" near Minamitorishima. Their resource estimate was based on piston-core sampling within Japan's EEZ. Background knowledge: about 16 Mt of REY oxides estimated over about 2,500 km², with very high-grade layers of several thousand ppm total REY. Exact figures should be checked against the paper. — [Sci. Rep. / PMC5893572](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5893572/)
- 2026 *Chikyu* test, from search snippets:
  - Recovery began 30 Jan 2026 and the first successful retrieval was confirmed 1 Feb 2026. Reported as the world's first continuous lift of REE mud from such depths.
  - About 1,900 km SE of Tokyo.
  - — [Nikkei Asia](https://asia.nikkei.com/business/materials/japan-s-rare-earth-project-succeeds-in-retrieving-sample-from-seabed); [China Daily Asia](https://www.chinadailyasia.com/hk/article/628353); [METI Minister press conference 3 Feb 2026](https://www.meti.go.jp/english/speeches/press_conferences/2026/0203001.html)
- Quantities and depth: reports say about 50 t of mud from 5,569 m; another source gives a target of about 35 t. **These conflict.** — [japan.co.jp report](https://japan.co.jp/e/reports/japan-us-minamitorishima-deep-sea-rare-earths-2026.html); [Vision Times](https://www.visiontimes.com/2026/02/04/japan-successfully-retrieves-rare-earth-mud-from-deep-seabed-in-minamitori-island-mission.html)
- 24 July 2026 government analysis:
  - Medium and heavy REEs (Y, Gd, Dy, etc.) made up about 54% of the *rare-earth component*, not of the mud. Yttrium was the largest single element at 29.9%.
  - The government did **not** disclose grade or deposit size, citing limited sampling.
  - Industrialization awaits verification of the whole chain (mining → separation → refining) and an economic assessment due by **March 2028**.
  - — [Japan Times, 25 Jul 2026](https://www.japantimes.co.jp/business/2026/07/25/economy/japan-rare-earths-mud-minamitorishima/); [JST Science Japan](https://sj.jst.go.jp/stories/2026/s1110-01p.html) (snippet only; host blocked)

### Inferences
- The method is the lesson for a builder. REE mud is a *chemical* anomaly in otherwise ordinary-looking pelagic clay. The fish-debris apatite that hosts the REE is a microscopic component, so it has no meaningful bathymetric or backscatter expression. Discovery came from mining legacy core-assay databases (DSDP/ODP) and then targeted coring. That is a data-integration problem, not a sensing problem.

### Gaps
- No primary source gave the exact grade of the 2026 retrieved mud.
- No confirmed plans for a 2027 larger-scale trial were found.
- Some snippets suggest US–Japan cooperation framing in 2026 (japan.co.jp). Not verified.

## 5. Polymetallic nodules (CCZ, The Metals Company) and cobalt-rich crusts

### Takeaway
Nodules are where sonar comes closest to being a resource tool. Nodules lie on the seafloor surface, and their abundance (kg/m²) correlates with multibeam and side-scan backscatter. Resource estimates (NI 43-101 / S-K 1300) still rest on box cores and photo transects. Sonar plus ML interpolates between them. Metal grades (Ni, Cu, Co, Mn) come only from assays.

### Cited Findings
- AUV multibeam in the eastern CCZ: backscatter at 25–55° incidence was the best predictor among bathymetric and backscatter features. Labels came from more than 30,000 photos. — [Nat. Resour. Res. 2024](https://link.springer.com/article/10.1007/s11053-024-10393-7)
- AUV multibeam backscatter was clustered and combined with bathymetric derivatives in a Random Forest to predict nodule density. — [Biogeosciences preprint bg-2018-60 (GEOMAR)](https://oceanrep.geomar.de/id/eprint/41918/1/bg-2018-60.pdf)
- Ship-based multibeam bathymetry and backscatter were the only sources for 11 predictor variables used to model nodule abundance and meiofauna (Uhlenkott et al. 2020). — [FAO AGRIS record](https://agris.fao.org/search/en/records/65de1e174c5aef494fd9f78d)
- The BGR contract-area resource estimate used an ANN calibrated on box-core nodule abundance against hydro-acoustic data. — [Minerals 2021](https://dx.doi.org/10.3390/min11060618)
- NOAA's 2026 Cook Islands ROV expedition directly observed dense nodule fields (e.g., Dive 09 at about 5,600 m, western EEZ). Its focus was scientific exploration and environmental data. Cook Islands nodules were known from surveys in the 1960s–70s. — [NOAA Ocean Explorer](https://oceanexplorer.noaa.gov/?p=28807); [NOAA news release](https://www.noaa.gov/news-release/noaa-scientists-and-partners-to-map-deep-waters-seabed-in-cook-islands)

### Inferences
- A practical pipeline for nodules:
  1. Gridded multibeam backscatter plus derived bathymetry features (slope, BPI, rugosity).
  2. Photo-derived coverage labels.
  3. Abundance estimated from box cores.
  4. Gradient boosting or Random Forest models, with spatial cross-validation.
- This is a mature, published workflow. It is the most realistic "sonar + ML" product idea in this space.
- Co-rich crusts are pavements on seamount flanks. Backscatter separates hard rock from sediment, but crust *thickness* (the key resource variable) needs sampling or special high-frequency acoustic or gamma tools. No source was retrieved this session.

### Gaps
- No TMC NI 43-101 / S-K 1300 text was fetched to quote how backscatter is used in its resource model.
- No crust-specific acoustic thickness-mapping papers were retrieved.

## 6. Regulatory and economic status of deep-sea mining (dated, as of Dec 2026)

### Takeaway
As of late 2026 there is still **no commercial deep-sea mining anywhere**:
- The ISA has not adopted the Mining Code; both 2026 Council sessions ended without it.
- The US has fast-tracked its unilateral DSHMRA pathway, and TMC USA's application is advancing, but no commercial recovery permit had been found issued as of Aug 2026 reporting.
- Norway has postponed licensing until at least 2029.
- Japan is in state-funded technology trials (REE mud).

### Cited Findings
- **ISA, March 2026** (31st session, Council Part I, 9–19 Mar 2026): no exploitation regulations adopted. Benefit-sharing, liability and environmental compensation remain unresolved. A contractor-compliance inquiry was continued. — [Ocean Vision Legal](https://www.oceanvisionlegal.com/post/deep-seabed-mining-inside-the-isa-s-march-2026-meeting-advancing-regulations-confronting-contrac); [DSCC](https://deep-sea-conservation.org/isa-council-ends-without-mining-code-amid-industry-compliance-concerns/)
- **ISA, July 2026:**
  - The Council again did not adopt the regulations. It asked for a roadmap, reportedly due 31 Oct 2026, and issued no exploitation contracts.
  - Reports say NORI's (Nauru Ocean Resources Inc., a TMC subsidiary) exploration contract was extended, with the caveat that this was "not a sign of approval".
  - These details come from secondary reporting; check them against ISA documents.
  - — [PINA, 28 Jul 2026](https://pina.com.fj/2026/07/28/deep-sea-mining-talks-end-without-a-framework-again/); [Oceanographic](https://oceanographicmagazine.com/news/no-code-no-permits-isa-deep-sea-mining-talks-end-in-stalemate/)
- **US executive order:** EO 14285, "Unleashing America's Offshore Critical Minerals and Resources", signed 24 Apr 2025. — [Federal Register, 21 Jan 2026](https://www.govinfo.gov/content/pkg/FR-2026-01-21/html/2026-01044.htm)
- **US NOAA final rule** (published and effective 21 Jan 2026):
  - Creates an optional consolidated application for an exploration license plus a commercial recovery permit under DSHMRA (15 CFR §971.214).
  - Procedural only: no new substantive standards.
  - Covers polymetallic nodules only.
  - Followed a 7 Jul 2025 proposed rule.
  - — [Federal Register](https://www.govinfo.gov/content/pkg/FR-2026-01-21/html/2026-01044.htm); [Vinson & Elkins](https://www.velaw.com/insights/noaa-finalizes-consolidated-process-for-exploration-licenses-and-commercial-recovery-permits-for-deep-seabed-mining/); [NOAA compliance guide](https://cdn.oceanservice.noaa.gov/oceanserviceprod/deep-sea-mining/noaa-small-business-compliance-guide-DSHMRA-Jan-2026.pdf)
- **TMC USA:**
  - Filed a consolidated application in Jan 2026 covering about 65,000 km² in the CCZ, up from about 25,000 km² in the Apr 2025 filing.
  - NOAA found it in substantial compliance in Mar 2026 and full compliance on 1 May 2026.
  - The USA-B exploration license was certified in May 2026.
  - The USA-A application was published in the Federal Register on 19 Aug 2026 (per TMC's page).
  - As of the 10-K (31 Mar 2026), no commercial recovery permit had been issued. TMC says there is no assurance of issuance.
  - — [TMC 10-K, 31 Mar 2026](https://investors.metals.co/static-files/6f151ae0-74b9-4d55-a254-43c3f892d62b); [TMC 10-Q Q1 2026](https://www.sec.gov/Archives/edgar/data/0001798562/000110465926061357/tmc-20260331x10q.htm); [TMC USA page](https://metals.co/usa/)
- **Norway:** On 3 Dec 2025, as part of the 2026 budget deal, the government agreed not to launch the first licensing round (which had been tentatively set for 2026). No licenses before 2029, and public funding for government-led mineral mapping is cut. This is the second postponement; the first was Dec 2024. — [Euronews, 4 Dec 2025](https://www.euronews.com/2025/12/04/deep-sea-mining-norway-halts-controversial-practice-until-2029); [Mongabay](https://news.mongabay.com/short-article/2025/12/norway-pauses-deep-sea-mining-for-four-years-in-policy-u-turn/); [Mining.com](https://www.mining.com/?p=1194260)
- **Cook Islands:** NOAA–Cook Islands ROV exploration of nodule fields took place in 2026, focused on science and environmental baselines. No 2026 commercial licensing decision was found. — [NOAA](https://www.noaa.gov/news-release/noaa-scientists-and-partners-to-map-deep-waters-seabed-in-cook-islands)
- **Japan:** a state-led REE mud trial (see section 4) with an economic assessment due by March 2028. — [Japan Times](https://www.japantimes.co.jp/business/2026/07/25/economy/japan-rare-earths-mud-minamitorishima/)
- **Survey costs:**
  - JAMSTEC's FY2025 fee schedule gives a base day rate of ¥8,304k for R/V *Yokosuka*, about US$55k/day at about ¥150/$ (my conversion). Fuel, port charges, equipment operation and tax are extra. One deployment of the AUV *Jinbei* costs ¥1,778k (about US$12k). — [JAMSTEC fee page](https://www.jamstec.go.jp/e/about/equipment/fee/)
  - A UNESCO-cited range (about 2017) puts research vessels at US$10k to >US$40k per day. — [News Deeply](https://newsdeeply.thenewhumanitarian.org/oceans/community/2018/02/09/solving-the-sky-high-costs-of-ocean-exploration-with-a-i)
  - Small coastal university boats cost about US$1.6k/day (UConn 2025). — [UConn](https://marinesciences.uconn.edu/mstc/vesselops/rates/)

### Inferences
- Exploration economics are dominated by ship time. A single deep-water expedition of about 30 days on a large vessel plausibly costs US$1–3M before drilling. This is my extrapolation from the day rates above, not a sourced figure. As a result, offshore exploration is done by states, state agencies (JOGMEC, BGR, KIOST) and a few well-funded companies, not individual prospectors.
- US–ISA divergence is the key 2026 legal risk. The US is not party to UNCLOS. Permits issued under DSHMRA for areas beyond national jurisdiction would be contested internationally.

### Gaps
- No NOAA decision on TMC's commercial recovery permit after Aug 2026 was found. Check the Federal Register and NOAA for Sept–Dec 2026.
- The outcome of the ISA roadmap due 31 Oct 2026 was not verified.
- No sourced cost per km² for AUV mapping was found.
- Cook Islands licensing status: the three exploration licences granted in 2022 are background knowledge, not verified this session.

## 7. Onshore and freshwater analogues, and open data and formats

### Takeaway
Echosounders and side-scan are used in rivers and lakes, for example by dredge operators and in bathymetric surveys. As offshore, they map bottom shape and sediment, not gold. On land, ground-penetrating radar (GPR) is the closest "sonar-like" method. It images shallow layering (bedrock depth, paleochannels in placer gravels), but signal loss in clay or saline ground often limits penetration to metres. For global bathymetry, about 27% of the seafloor was mapped to modern standards as of mid-2025.

### Cited Findings
- Seabed 2030 / GEBCO:
  - The GEBCO_2025 grid (released 6 Aug 2025) states that 27.3% of the ocean floor is mapped to modern standards, up from 26.1% in 2024. Announced 21 Jun 2025.
  - An IHO item reports 28.7%; its date is unconfirmed.
  - — [GEBCO_2025 release](https://gebco.net/news/release-gebco2025-grid); [Nippon Foundation](https://tnfsa.nippon-foundation.or.jp/news/2756701); [IHO](https://iho.int/en/global-seabed-mapping-reaches-new-milestone-as-five-million-square-kilometres-added-in-a-year)
- Status of global mapping and priority areas: [Frontiers in Marine Science 2025](https://www.frontiersin.org/articles/10.3389/fmars.2025.1543885/full)

### Inferences
Background knowledge, not verified this session:
- **Open datasets:**
  - GMRT (Global Multi-Resolution Topography, gmrt.org, Lamont), a merged ship multibeam synthesis.
  - NOAA NCEI multibeam bathymetry archive (raw swath files).
  - GEBCO global grid (15 arc-second, NetCDF/GeoTIFF).
  - ISA DeepData (isa.org.jm/deepdata), the contractor environmental and some resource data for the Area.
  - EMODnet Bathymetry (Europe).
  - USGS coastal and marine data (sub-bottom/seismic SEG-Y).
- **Formats:**
  - Kongsberg .all/.kmall, Teledyne Reson .s7k, generic GSF; processed in MB-System or similar.
  - Side-scan: XTF/JSF.
  - Sub-bottom and seismic: SEG-Y.
  - Gridded: BAG, GeoTIFF, NetCDF.
- **Resolution limits:** GEBCO's about 450 m global grid cannot resolve SMS mounds (tens to hundreds of metres) or nodule patches. Mound-scale work needs AUV data at about 1–2 m resolution, which is rarely public. Ship multibeam at abyssal depths gives about 50–100 m grids.
- **GPR and freshwater:** GPR in conductive (clay-rich or saline) ground penetrates less than a few metres. In dry sand or gravel it can reach tens of metres. Placer operators use GPR and seismic refraction to map depth to bedrock. No source was retrieved this session.

### Gaps
- None of the dataset URLs (GMRT, NCEI, ISA DeepData) were fetched to confirm current access terms or formats.
- No sources were retrieved on river or lake sonar for gold dredging, or on GPR penetration limits.
