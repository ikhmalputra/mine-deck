# Full-lifecycle mineral platform architecture: exploration → data/proof → extraction → processing (incl. solvent extraction) → product, designed to work like subsurface-workbench

Research date: 6 Dec 2026. Method: read-only skim of the repo plus web search. **Network limit:** direct page fetches to gmggroup.org and seequent.com were blocked in this session (DNS refused by the session's network policy), so findings for those come from search-result summaries, not the full pages. Anything marked **(unverified, background)** is from general knowledge and was not confirmed by a source this session. The earlier notes (`research_notes/Malaysia jungle discovery and mining app/software_landscape_architecture.md`, `reports/Pahang Mining Corporation POC research.md`) already cover: product pricing, OMF v2 file layout, COG/STAC/GeoParquet/MCAP/SensorThings, offline sync in jungle, PDPA, and the valuation engine (Monte Carlo tonnes×grade, DCF, VOI). Those are not repeated here; this note goes deeper on full-chain integration, processing/plant twins and the module map.

## Reference platforms: what each covers in the chain and how they link

### Takeaway
No single vendor covers geology → mine plan → plant → product → finance in one data model. The incumbents form a chain of point tools joined by block-model files, vendor clouds and APIs. Seequent Evo (Bentley) is the closest thing to an open, API-first geoscience hub, and it already links to Deswik. Plant simulation (METSIM, SysCAD) and value-chain optimisation (Whittle-type) sit outside the geology clouds and are joined by exports. That leaves a clear gap: one provenance-tracked model that spans the whole chain, including REE solvent extraction. A workbench-style deck could fill it, as an integrator and decision layer rather than a replacement for each tool.

### Cited Findings
**Geology and resource hubs**
- Seequent Evo is described as "a unified geoscience data and compute platform with open APIs." Leapfrog both imports from and publishes to Evo through the **Geoscience Object service**. Oasis montaj (geophysics) connects to the same object service. — [Seequent help: Evo (Leapfrog 2025.2)](https://help.seequent.com/Geo/2025.2/en-GB/Content/evo/evo.htm); [Oasis montaj + Evo](https://help.seequent.com/Oasismontaj/2026.1/Content/evo/evo.htm)
- Block models in Evo go through **BlockSync**, a separate Block Model service. From Leapfrog, users publish, reload and compare block models (with column mapping for block-by-block comparison). Others can update the model "using Leapfrog Geo or other tools that connect to Evo." — [BlockSync Integration](https://help.seequent.com/Geo/2025.3/en-GB/Content/blocksync/intro.htm)
- The Block Model API "provides the ability to manage and report on block models in your Evo workspaces." It supports full and partial updates, including chosen columns and/or sub-volumes. The API reference showed version 1.25.0 at search time. — [Seequent Block Model API](https://developer.seequent.com/docs/api/blockmodel/block-model-api)
- The `evo-objects` Python SDK has typed geoscience-object classes. Its `BlockModel` type is a proxy to the Block Model Service. Drillhole and block-model imports into Leapfrog need extra steps beyond ordinary object imports. — [evo-objects SDK](https://developer.seequent.com/docs/sdk/evo-python-sdk/evo-objects); [Importing from Evo](https://help.seequent.com/Geo/2025.1/en-GB/Content/evo/evo-import.htm)
- Seequent has published an Evo–Deswik integration. The article exists, but its content could not be fetched this session. — [Seequent blog: Evo and Deswik integration](https://www.seequent.com/introducing-the-new-integration-between-seequent-evo-and-deswik/)

**Engineering and asset twins (Bentley iTwin)**
- Bentley says Bentley and Seequent together give "comprehensive, end-to-end mining solutions." Bentley covers engineering and asset management; Seequent covers geoscience. iTwin Capture Modeler and iTwin Experience create digital twins of tailings storage facilities. — [Bentley mining](https://www.bentley.com/en/industries/mining)
- OceanaGold's Waihi tailings storage facility combined Seequent Central, Leapfrog Geo, GeoStudio and Bentley iTwin IoT into "a digital twin within a dynamic, cloud-based environment." This is a vendor case study. — [Bentley/OceanaGold case study](https://de.bentley.com/cs-oceanagold-ltr-en-lr)

**Mine planning packages and their links to optimisers**
- Whittle (GEOVIA) reads block models from general mine planning packages, including Surpac. The block model import validates mandatory attributes: grade, density and rock types. — [3DS GEOVIA blog: Whittle block model import](https://blog.3ds.com/brands/geovia/using-whittles-block-model-import-wizard/)
- Maptek Vulcan exports regular or sub-blocked models to Whittle 4X format. Rock-type codes must match the Whittle parameters file "or optimising the block model using Whittle may yield incorrect results." — [Maptek Vulcan 2026 help: Export Block Model to Whittle 4X](https://help.maptek.com/vulcan/2026/topics/File/Export/File_Export_Whittle_BlockModel_Model.htm)
- Datamine's 2026 upgrades reportedly improve "interoperability with fleet management and plant control systems via standardised APIs." No API names were given; this is a low-authority news source. — [geomechanics.io news](https://www.geomechanics.io/news/article/datamine-2026-software-advances-integration-and-planning-gains-for-mine-engineers)
- Micromine: sources conflict. One says it has "no public API"; another lists an API surface as a strength. Deswik offers "a scripting and API approach aimed at batch processing." Hexagon MinePlan runs on-prem or cloud. GEOVIA Surpac offers scripting hooks. All of these come from low-authority listicles. — [gitnux mining exploration software](https://gitnux.org/best/mining-exploration-software/); [highways.today top 7](https://highways.today/2026/01/13/top-7-mining-software-solutions/); [International Mining software review Feb 2026 (PDF)](https://threedify.com/wp-content/uploads/2026/01/International-Miningg-Magazine-Mining-Software-Review-February-2026.pdf)

**Value-chain optimisation**
- Whittle Consulting ("integrated enterprise optimisation") builds a site-specific optimisation model of the operation. It runs scenarios for "different future market conditions, or alternative business strategies," and claims more than 150 studies since 1999. Its "Prober" tool appears only in a testimonial, so its function was not confirmed. — [Whittle Consulting brochure (Scribd)](https://www.scribd.com/document/580797842/WhittleConsulting-Services)

**Mine-to-mill twins**
- Orica's Integrated Extraction Simulator (IES) was calibrated against public Barrick Cortez data to model blasting through to the SAG mill. It was then used as a digital twin to generate scenarios. Neural-network meta-models emulated the flowsheet's response to block-model scenarios at "several orders of magnitude" lower compute. — [Minerals (MDPI) 2026, 16(2):216](https://www.mdpi.com/2075-163X/16/2/216); [Review: Digital Twin Systems in Mining Operations](https://www.researchgate.net/publication/385982990_Exploring_Digital_Twin_Systems_in_Mining_Operations_A_Review)
- Metso's Lihir plant twin runs as a cloud application connected to plant data. When plant data and simulated outcomes diverge, "an automatic adaptation algorithm will dynamically adjust the model parameters." — [Metso Lihir case study (PDF)](https://www.metso.com/globalassets/insights/case-studies/mining-and-metals/casestudy-lihir-5229-10-24-en-mng.pdf)

**Process simulators for REE solvent extraction**
- METSIM has been used for REE solvent extraction. Each stage of the battery is converged individually until the whole battery converges, as in Rare Element Resources' separation programme. The authors note that standard SX modules "were not designed for REE separation" because the elements interact. — [Predictive modelling of REE separation by SX (processengr.com)](https://processengr.com/wp-content/uploads/2019/11/impcpaper533.pdf); [METSIM overview](https://www.911metallurgist.com/wp-content/uploads/2019/11/Metsim-Overview.pdf)
- SysCAD has been coupled to PHREEQC to model REE SX extraction, scrub and strip with non-ideal solution behaviour (ALTA 2024, Heppner). — [ALTA 2024 SysCAD REE SX paper](https://d3e2i5nuh73s15.cloudfront.net/wp-content/uploads/2024/05/ALTA-2024-LBR-Paper-SysCad.pdf)
- METSIM has also modelled La and Nd leaching from monazite. — [ResearchGate](https://www.researchgate.net/publication/339711647_Modelling_and_simulation_of_lanthanum_La_and_neodymium_Nd_leaching_from_monazite_ore_using_METSTM)

**Mine water and closure**
- GoldSim is used for integrated closure water balance and water quality models (Antamina). It is coupled to FEFLOW for pit lakes, with lake levels and flows passed between the two. It also runs probabilistically, for example with stochastic rainfall in a Laos closure water balance. — [MC2010 Strand, Antamina](https://acg.uwa.edu.au/wp-content/uploads/2020/07/MC2010_Strand.pdf); [IMWA 2018 Martin](https://imwa.info/docs/imwa_2018/IMWA2018_Martin_41.pdf); [SRK closure water balance](https://www.kz.srk.com/sites/default/files/file/Closure_Water_Balance.pdf)

### Inferences
**Coverage map: who covers which stage (inference from the findings above and background)**

| Chain stage | Incumbents | Typical link out |
|---|---|---|
| Exploration data, geophysics | Oasis montaj, Leapfrog, Micromine, Datamine Discover | Evo objects, CSV, OMF |
| Geological / resource model | Leapfrog + Evo/BlockSync, Datamine Studio RM, Vulcan, Surpac, MinePlan | Block model (Evo API, OMF, CSV, vendor binary) |
| Pit optimisation / strategic | Whittle, Deswik, MinePlan, Datamine NPV Scheduler **(unverified for NPVS)** | Whittle `.mod`/parameter files |
| Mine scheduling, design | Deswik, MinePlan, Vulcan, Datamine | Schedules as CSV/Excel, solids |
| Drill & blast, fragmentation → mill | Orica (IES, Axis, **unverified product scope**) | Calibrated flowsheet scenarios |
| Plant design / mass balance | METSIM, SysCAD, Aspen Plus/HSC **(unverified for REE)** | Spreadsheets, OPC to plant |
| Plant operations twin | Metso, AVEVA (PI historian), Honeywell, AspenTech **(unverified, background)** | OPC UA, historian tags |
| Water, tailings, closure | GoldSim, FEFLOW, iTwin/GeoStudio | Time-series, probabilistic runs |
| Enterprise / market | Whittle Consulting IEO, spreadsheets | Reports |

- Every stage handoff is a **block model or a time series**. A platform that owns a versioned, provenance-stamped block model (with geomet columns) and a versioned schedule and flowsheet case can sit across all of them.
- For Pahang, the gap that matters most is **REE ionic-clay leach → SX → mixed/separated oxide**. Generic SX modules do not handle element interaction (METSIM paper). So the platform needs its own SX cascade model (McCabe–Thiele-style with separation factors; see Q4), not a black-box link to a desktop simulator.
- Interoperability priority (inference): **(1) Evo Block Model API + objects** (Bentley/Seequent is the hub with the most open API and already links to Deswik); **(2) OMF v2 + CSV** as vendor-neutral fallbacks; **(3) Whittle block-model export** for optimiser users; **(4) METSIM/SysCAD** stream tables via CSV and Excel, not live coupling.

### Gaps
- Could not fetch Seequent's Evo–Deswik integration article, or any primary Hexagon (HxGN MinePlan / Mine Operations), Datamine, Micromine Origin, Deswik or GEOVIA 3DEXPERIENCE developer docs. Their API surfaces are **unverified**. Treat the listicle claims as weak.
- No source checked for Snowden Supervisor, Orica Axis, Petro/IDS-style operations platforms, Honeywell, AspenTech or AVEVA mining twins. Background **(unverified)**: Emerson completed taking AspenTech private in 2025; Micromine rebranded as "Micromine Origin & Beyond" and was acquired by Weir in 2025.
- No source found on Aspen Plus being used specifically for REE cascades.

## Data standards: OMF, GMG, OSDU-for-mining, OPC UA/ISA-95, historians, GeoSciML/EarthResourceML, INSPIRE, asset standards

### Takeaway
Mining has no production equivalent of the OSDU Data Platform. The nearest thing is a March 2025 GMG–Open Group memorandum of understanding to bring OSDU to mining, plus a mining update on the OSDU Forum agenda in April 2026; no deployed "OSDU for Mining" was found. The real interchange standards are:
- OMF (v2 still beta) for 3D models;
- EarthResourceML/GeoSciML for regulator-level mineral occurrences, mines and mining activity;
- OPC UA, including the ISA-95 and Mining companion specifications, for plant and equipment;
- historians such as AVEVA PI for process time series.

The platform should model its internal objects so they can be emitted as OSDU-style records and as ERML features.

### Cited Findings
**OSDU and mining**
- In March 2025 The Open Group and GMG signed a memorandum of understanding on overlapping mining digital use cases. GMG's CEO said "the combination of the OSDU Data Platform with our industry guidelines will enhance data interoperability." GMG describes an "OSDU for Mining platform" bringing OSDU's interoperability and data discovery to mining. — [The Open Group announcement](https://www.opengroup.org/The-Open-Group-and-GMG-to-Collaborate-on-Industry-Standards); [GMG page](https://gmggroup.org/open-group-and-gmg-collaborate-on-industry-standards/); [North American Mining, May 2025](https://northamericanmining.com/index.php/2025/05/08/gmg-the-open-group-team-for-standards-collaboration/)
- The April 2026 Oslo OSDU Forum agenda had a "Mining update" session. The Open Group's news lists the **OSDU Data Platform Standard v1.0 (9 June 2026)** and **R3 Milestone 26 (28 May 2026)**. — [Oslo 2026 OSDU Forum](https://www.opengroup.org/events/Oslo-2026-04/Forums/OSDU/Meeting); [OSDU news](https://www.opengroup.org/osdu-forum/news-and-insights/news)
- Elsevier and AWS extended an OSDU instance for mining data. They wrote four new schemas (an article plus extracted maps, tables and figures) as OSDU work-product-components with inherited properties, and built custom ingestion scripts. A proof of concept searched by drawn bounding box across Geofacets and OSDU. Elsevier said it would have taken "at least 6 or more months" without OSDU, and the team planned to offer the schemas to the Forum. No contribution was confirmed. — [AWS for Industries blog](https://aws.amazon.com/blogs/industries/discovering-mining-data-with-elsevier-geofacets-on-osdu-data-platform)

**GMG**
- GMG's 2021 interoperability principles call for data interfaces that are clearly described, open for use by data owners, and independent of data ownership. — [GMG Interoperability Definition and Guiding Principles (PDF)](https://gmggroup.org/wp-content/uploads/2024/01/2021-08-27-Interoperability-Definition-and-Principles-Report.pdf)
- The GMG 2026 mid-year report lists OMF as active. It also says a project completed Phase 1 in 2025 with a draft underground equipment time-usage model (a time-usage model is a standard way to classify equipment hours). — [GMG Mid-Year Report 2026 (PDF)](https://gmggroup.org/wp-content/uploads/2026/07/GMG-Mid-Year-Report-2026.pdf); [GMG OMF page](https://gmggroup.org/omf/)
- GMG's mobile-equipment open-data report covers the challenges of getting data off mining equipment. — [GMG Mobile Equipment Open Data report (PDF)](https://gmggroup.org/wp-content/uploads/2024/01/2021-03-17_Mobile-Equipment-Open-Data-Report-on-Industry-Challenges-and-Next-Steps.pdf)

**OMF**
- OMF 2 is still beta. omf-rust is at 0.2.0-beta.1 and warns of backward-incompatible changes. Its format page calls the current version "2.0," with 2.1 and 2.2 to follow. The Python `omf` v2 is "under active development." `omfpandas` supports only the omf 2.0 pre-release. Mira Geoscience maintains `mira-omf` 3.x. — [omf-rust](https://gmggroup.github.io/omf-rust); [omf-rust format](https://gmggroup.github.io/omf-rust/format.html); [omf docs](https://omf.readthedocs.io/); [omfpandas](https://pypi.org/project/omfpandas/); [mira-omf](https://pypi.org/project/mira-omf/)

**EarthResourceML, GeoSciML, INSPIRE**
- EarthResourceML (ERML) is an XML transfer standard for "mineral occurrences, mines and mining activity." It also describes "processing/transformation activities." It uses GeoSciML MappedFeature for spatial representation; sources cite GeoSciML v4.1 or v3.2. CGI (IUGS) governs it, and it began with Australia's Chief Government Geologists Committee. — [CGI EarthResourceML project](https://cgi-iugs.org/project/earthresourceml/); [ESSOAr: ERML/INSPIRE MR and ERML Lite](https://essopenarchive.org/doi/full/10.1002/essoar.10500202.1)
- The ERML v2.0 release date is given as 2013 (CGI) or October 2013 / August 2014 (other sources). ERML-Lite 2.0 (2018) gives simplified views of occurrences, commodities, mines, mining activities and mine waste; v2.0.1 has been released. — [CGI ERML-Lite v2.0.1](https://cgi-iugs.org/post/ermllitereleased/)
- Geoscience Australia publishes "Mining Activities and Production" in ERML v2.0. AuScope publishes mineral projects, deposits and mineralised zones in ERML. — [AuScope GeoNetwork records](https://portal.auscope.org.au/geonetwork/srv/api/records/2b58f9060deddc1e8ef9c947507a2d81a7075db3)
- The INSPIRE Mineral Resources model is aligned with ERML (the same paper covers both). — [ESSOAr](https://essopenarchive.org/doi/full/10.1002/essoar.10500202.1)

**OPC UA, ISA-95, historians**
- The OPC UA ISA-95 companion specification (OPC 10030) covers a subset of ISA-95: equipment, physical asset, material and personnel object models. Later revisions may add process segment, operations definition, schedule, performance and capability. ISA-95 carries Level 3–4 information, and the OPC UA mapping extends it down to Level 2. — [OPC Foundation ISA-95](https://opcfoundation.org/markets-collaboration/isa-95/); [OPC 10030 reference](https://reference.opcfoundation.org/specs/OPC-10030/4.1)
- **OPC 40560–40569 "UA for Mining"** are companion specifications for mining equipment. — [OPC UA Interoperability brochure 2026 (PDF)](https://opcfoundation.org/wp-content/uploads/2026/01/OPC-UA-Interoperability-For-Industrie4-and-IoT-EN.pdf)
- ISA has a Mining and Metals Division and presents ISA-95 as the shared language between IT and OT teams. — [ISA InTech: Mining and IT/OT convergence](https://www.isa.org/intech-home/2017/july-august/features/mining-and-it-ot-convergence)
- AVEVA promotes ISA-95/IEC 62264 for bridging enterprise and process control. AVEVA PI is described as the time-series source (equipment, batch, utilities) feeding MES, including through a Unified Namespace. — [AVEVA HMI/SCADA white paper](https://www.aveva.com/content/dam/aveva/documents/white-papers/WhitePaper_AVEVA_Practical_Steps_Integrating_HMI_SCADA.pdf); [Deep Digital: AVEVA PI to MES via UNS](https://cdn.mediavalet.com/eunl/content/M1mjmwtU8UafPN8YuoUf8g/UYjvm0eTrUuSzr0cEUvQGg/Original/Deep%20Digital%3A%20Enabling%20AVEVA%20PI%20Connection%20to%20MES%20Systems%20Through%20a%20Unified%20Namespace%20%28UNS%29.pdf)
- ABB discusses interoperability in mining operations. — [ABB](https://new.abb.com/news/detail/117530/interoperability-in-mining-unlocking-operational-efficiency)

### Inferences
**Standards stack by layer (recommendation)**

| Layer | Standard to emit or read | Why |
|---|---|---|
| Regulator / state registry (PMC, JMG) | ERML-Lite 2.0 (WFS/GeoJSON) for occurrences, mines, mining activity, production, waste | The only open model covering occurrence → mine → activity → processing → production; government geological surveys publish it |
| Catalogue / search | OSDU-style record envelope (kind, id, acl, legal, ancestry, data) without depending on an OSDU server | The repo already speaks OSDU (`packages/core/src/osdu.ts`, `review/osdu-store.ts`); OSDU-for-mining is not deployed, so mirror its *shape* (ancestry lineage, legal tags, ACLs) |
| 3D models | OMF v2 (read/write) + OMF v1 + Leapfrog-ready CSV; Evo Block Model API | OMF is beta; Evo is the most open vendor API |
| Plant and equipment telemetry | OPC UA (ISA-95 companion, UA for Mining); MQTT/UNS; historian connectors (PI Web API **unverified**) | De facto plant integration |
| Operations model | ISA-95 objects: equipment hierarchy, material lots, process segments, operations schedule/performance | Gives material lots and genealogy (ore parcel → stockpile → leach batch → SX product lot) |
| Asset reliability | ISO 14224 taxonomy and MIMOSA CCOM **(unverified, background)** | Only if maintenance is in scope; defer |
| Resource/reserve reporting | CRIRSCO template / JORC / NI 43-101 categories + UNFC codes | See Q3 |

- **Material genealogy is the mining counterpart of well "as-drilled" history.** ISA-95 material lots plus an event log give the traceability PMC asked for (royalty checks, illegal-ore detection, product chain of custody).

### Gaps
- Could not read GMG's own pages (blocked). No primary source on any GMG "Data Access and Usage" guideline or a GMG mining data model beyond OMF and the equipment time-usage model.
- No source this session for MIMOSA CCOM, ISO 14224 use in mining, PI Web API specifics, or Malaysian JMG data-submission formats.
- Whether the Elsevier mining schemas or any OSDU mining domain have entered an OSDU milestone is unknown. Nothing in the R3 M26 or Standard v1.0 news mentioned mining.

## Mapping O&G subsurface concepts to mining equivalents

### Takeaway
Most workbench concepts carry over 1:1 in structure but not in physics:
- well ↔ drillhole (same desurvey maths; intervals instead of continuous logs);
- reservoir model ↔ block model plus geomet model;
- STOIIP volumetrics ↔ tonnes × grade × recovery;
- decline/nodal forecast ↔ mine schedule plus plant throughput and recovery;
- PRMS ↔ CRIRSCO (JORC / NI 43-101), bridged by UNFC.

The structural reuse is high. The domain maths (geostatistics, scheduling, SX) is new.

### Cited Findings
- UNFC-2009 covers both minerals and fossil energy and gives "a neutral framework for mapping from and to" CRIRSCO and PRMS. A CRIRSCO–UNFC bridging document (2015) maps CRIRSCO terms to UNFC classes and numeric codes, and a 2025 update guidance note exists. A 2008 SPE–CRIRSCO report found close alignment, so PRMS and CRIRSCO assessments "can be translated." — [UNECE–CRIRSCO Guidance Note 2025 update (PDF)](https://crirsco.com/wp-content/uploads/2026/07/UNECE_CRIRSCO_Guidance_Note_CRIRSCO-UNFC_BD_2025Update_FINAL_EGRM17.pdf); [CRIRSCO and UNFC 2013](https://crirsco.com/wp-content/uploads/2024/04/CRIRSCO_and_UNFC_2013.pdf); [IFRS mapping paper](https://www.ifrs.org/content/dam/ifrs/meetings/2008/march/iasb/extractive-activities-research-project/ap10b-mapping.pdf); [USGS UNFC-2009](https://www.usgs.gov/publications/united-nations-framework-classification-fossil-energy-and-mineral-reserves-and)
- Geoscience Australia's resource classification appendix describes how it uses the classification systems. — [GA AECR 2025 Appendix 3](https://www.ga.gov.au/aecr2025/appendices/appendix-3-resource-classification)
- Block-model estimates often give a single realisation of expected deposit characteristics. Geometallurgical parameters need to go into the block model for mine-to-mill integration. — [Kuz–Ram mine-to-mill review, Minerals 2024](https://www.mdpi.com/2075-163X/14/11/1162)
- Repo facts:
  - Minimum-curvature desurvey reproduces FORGE positions to 2.6 mm. — `/home/user/subsurface-workbench/README.md`
  - Volumetrics: seeded mulberry32 sampler with triangular ranges; `inPlace(rock, ntg, porosity, sw, fvf)`; P90/P10 and tornado. — `/home/user/subsurface-workbench/apps/deck/src/data/volumetrics-model.ts`
  - Decline curves: `packages/core/src/decline.ts`, `apps/deck/src/data/dca.ts`.
  - Nodal analysis: `apps/deck/src/data/nodal-model.ts`, `modules/Nodal*.tsx`.
  - Time-dated well state: `wellAsOf`, TimeRail (`apps/deck/src/deck/TimeRail.tsx`, `timeline.ts`).

### Inferences
**Concept mapping table (inference; standard domain knowledge, where not cited above)**

| O&G / subsurface-workbench concept | Mining equivalent | Reuse level | Notes for builders |
|---|---|---|---|
| Well, wellbore, trajectory (`trajectory.ts`, minimum curvature) | Drillhole collar + downhole survey | **High**: same maths | Add from/to intervals, compositing, sample IDs, assay and QAQC; holes are short and many (thousands, not dozens) |
| Logs (LAS curves) | Interval tables: lithology, assays, geotech (RQD), downhole geophysics (still LAS) | Medium | Interval data is irregular; keep LAS for downhole geophysics |
| Tops / markers / zones | Geological domains, weathering profile (ionic clay: humic / completely weathered / partly weathered), ore contacts | Medium | Domain = estimation boundary |
| Seismic volume (SWVOL store) | Geophysics grids (mag, radiometrics, IP/resistivity), drone LiDAR DEM | Medium | Chunked volume store pattern carries over to the block model |
| Reservoir / earth model, horizons, faults (`earth-model.ts`, `horizon-model.ts`, `fault-model.ts`) | Implicit geological model (GemPy/Leapfrog-style) → **block model** with grade, density, domain, geomet columns | Medium (structure) / Low (maths) | Block model is the central object, like the reservoir grid |
| Petrophysics (Archie, NTG, porosity) | Geometallurgy: hardness (BWi/Axb), leachability (ionic REE fraction), recovery, reagent consumption | Low | Same "property per cell from measured proxies" pattern |
| STOIIP / GIIP volumetrics (`inPlace`) | Tonnes = volume × density; metal = tonnes × grade; recoverable = × recovery | **High** for the sampler, new formula | Lognormal grades and correlation; see the POC report |
| Contacts (OWC/GOC) | Cut-off grade, the economic boundary | Medium | Cut-off depends on price, cost and recovery, so it is a *derived* input |
| PRMS (1P/2P/3P; C1–C3; prospective) | CRIRSCO/JORC/NI 43-101: Inferred / Indicated / Measured resources → Probable / Proved reserves; Exploration Target / Results; UNFC codes | High (as config) | Classification as a data enum with a UNFC code column, so states and regulators can pick their code |
| Prospect risking (Pg, chance of success) | Prospectivity mapping (MPM) with uncertainty; exploration target ranges | Medium | Earlier reports cover this |
| Field development plan | Scoping → PFS → FS; pit/underground design; method selection | Medium | Stage gates map to `review/` statuses |
| Production forecast (decline, nodal) | **Mine schedule** (tonnes and grade by period) → **plant model** (throughput, recovery) → product tonnes | Low (maths) / High (time-series UI) | TimeRail and charts reuse; scheduling is new |
| Facilities / surface network | Processing plant flowsheet: comminution, leach, **SX cascade**, precipitation, calcination | New | Flowsheet = graph of unit ops with streams (mass-balance DAG) |
| Production allocation / metering | Metallurgical accounting and reconciliation (mine call factor, F1/F2/F3 **(unverified naming, background)**) | New | Reconciles block model → mill → product; the mining "history match" |
| History matching | Reconciliation + plant twin auto-adaptation (Metso-style) | Pattern | Model parameters updated from measured data, with provenance |
| Well integrity, barriers | Tailings/heap/pond integrity, closure | Pattern | GoldSim-style water balance |
| OSDU / PPDM / WITSML adapters | ERML, OMF, Evo API, OPC UA/PI, lab CSV/SIF | Pattern (adapter + normaliser) | Same adapter → normalise → findings UX |

- **The deepest analogue: "reservoir model + volumetrics + development plan + forecast" equals "block model + resource + mine plan + schedule + plant."** The workbench already has the uncertainty and what-if machinery around the first. The work is to swap the physics.

### Gaps
- The exact PRMS ↔ CRIRSCO category correspondence tables were not retrieved (the 2025 guidance note PDF was found but not read). Do not hard-code a mapping without reading it.
- No source this session for reconciliation factor definitions (F1/F2/F3) or geomet proxy standards.

## Digital twin and simulation architecture: block model → schedule → plant → product/market → finance, with uncertainty and provenance

### Takeaway
The working pattern in industry is a **chain of calibrated models connected by scenario sets**, not one monolithic twin:
- a block model as multiple realisations;
- a schedule for each realisation;
- a flowsheet simulator calibrated to plant data;
- meta-models (ML surrogates) where the full simulation is too slow;
- an economics/market layer on top.

Each link must carry realisation IDs, versions and provenance, and plant twins re-calibrate automatically from historian data. The workbench's `Known<T>`, seeded Monte Carlo, edit history and review status are a solid core for this. What it lacks is an event-sourced store, a server, and Python compute services.

### Cited Findings
- Mine-to-mill integration: a calibrated simulator (Orica IES on Cortez) served as the digital twin for scenario generation. ML meta-models stood in for the flowsheet's response to block-model scenarios at orders-of-magnitude lower cost. — [Minerals 2026, 16(2):216](https://www.mdpi.com/2075-163X/16/2/216)
- Plant twins self-adapt: Metso's Lihir cloud twin adjusts model parameters automatically when plant data diverge from simulation. — [Metso Lihir case study](https://www.metso.com/globalassets/insights/case-studies/mining-and-metals/casestudy-lihir-5229-10-24-en-mng.pdf)
- Block models usually give one expected-value realisation; geomet parameters should be in the block model. — [Minerals 2024, 14(11):1162](https://www.mdpi.com/2075-163X/14/11/1162)
- A review covers digital twins across exploration, drilling, blasting, loading, hauling and processing, including a fully integrated twin. — [Exploring Digital Twin Systems in Mining Operations: A Review](https://www.researchgate.net/publication/385982990_Exploring_Digital_Twin_Systems_in_Mining_Operations_A_Review)
- Distributed particle simulation has been proposed for mine-to-mill material tracking twins. — [arXiv 2104.09111](https://arxiv.org/pdf/2104.09111)
- A process twin for backfill (Sibanye-Stillwater) cut planning time and exposed scheduling bottlenecks earlier. This is a vendor case study. — [MOSIMTEC case study](https://mosimtec.com/mosimtec-case-study-sibanye-stillwater-nye-backfill-simulation-process-digital-twin/)
- Bascur (Flotation '25) on AI-based digital twins of processing plants. — [min-eng.com draft](https://www.min-eng.com/flotation25/drafts/session2/bascur.pdf)
- REE SX needs element-interaction-aware models: METSIM stage-by-stage convergence, and SysCAD+PHREEQC for non-ideal solutions. The number of extraction, scrub and strip stages, the extractant concentration and the diluent govern performance. — [processengr.com IMPC paper](https://processengr.com/wp-content/uploads/2019/11/impcpaper533.pdf); [ALTA 2024 SysCAD](https://d3e2i5nuh73s15.cloudfront.net/wp-content/uploads/2024/05/ALTA-2024-LBR-Paper-SysCad.pdf)
- GoldSim runs probabilistic closure and water models coupled to groundwater codes. — [IMWA 2018 Martin](https://imwa.info/docs/imwa_2018/IMWA2018_Martin_41.pdf); [SRK](https://www.kz.srk.com/sites/default/files/file/Closure_Water_Balance.pdf)
- Repo facts:
  - `Known<T>` = `reported` (with `Source{document, at, url, sha256}`) | `derived` (with `from`) | `absent` (with `why`), with `combine`, `all`, `fromAll`. — `/home/user/subsurface-workbench/packages/core/src/known.ts`
  - `createEditHistory<T>` (what-if steps, apply, undo). — `/home/user/subsurface-workbench/packages/core/src/edit-history.ts`
  - Review: `revisionOf` is a canonical-JSON FNV-1a-64 hash. Review stages: `draft | in-review | changes-requested | approved | approval-outdated`. Threads and merge exist. Reviews can be stored as OSDU records. — `/home/user/subsurface-workbench/packages/core/src/review/{revision,status,threads,merge,osdu-store}.ts`
  - Job contract: `POST/GET/DELETE /jobs`, `/jobs/{id}/resume`. States `queued|running|succeeded|failed|stopped`, with checkpoints. Answers are read as hostile. `JOB_TYPES = ["seismic-store"]`. — `/home/user/subsurface-workbench/packages/core/src/storage/jobs.ts`
  - In-browser compute worker. — `/home/user/subsurface-workbench/apps/deck/src/compute/` (`worker.ts`, `run.ts`, `jobs.ts`)
  - Signal bus: `createSubsurfaceStore` with typed `StateEvent`s (asset, depth-hover/pick, spatial-pick, slices, camera, time, …) stamped with their source. — `/home/user/subsurface-workbench/packages/core/src/state.ts`
  - Packages "store nothing and fetch nothing"; the host owns persistence. — `README.md`
  - Deck config names sources (`samples`, `browser`, `contract-json`, `osdu`, `ppdm-api`) and auth issuers, and refuses secrets. — `/home/user/subsurface-workbench/packages/core/src/deck-config.ts`

### Inferences
**Reference twin pipeline (recommended design)**

```
 Evidence layer (event-sourced, append-only, hash-chained)
   samples/custody, drillholes, assays+QAQC, geophysics, drone/robot runs, lab certs, permits
        │  every value Known<T>: reported(source sha256) | derived(from) | absent(why) | +scenario
        ▼
 1 GeoModel service ─ domains + N conditional realisations (GSTools/pygslib; GemPy for implicit)
        │  BlockModel{id, version, realisation r, columns: grade_i, density, domain, geomet_j, class}
        ▼
 2 Geomet/recovery models ─ per block: leachable fraction, recovery, reagent use (regressions on testwork)
        ▼
 3 Mine plan ─ cut-off → pit/pit-shells or panel plan → schedule per period (per r)
        │  Schedule{period, source blocks, tonnes, grades, strip, disturbed area}
        ▼
 4 Plant flowsheet (steady-state mass balance per period; DAG of unit ops)
        │  leach → impurity removal → SX cascade (extract/scrub/strip) → precipitation → calcination
        │  surrogate (meta-model) trained on full model for Monte Carlo speed
        ▼
 5 Product & market ─ product spec (MREO %, TREO, separated oxides; doré oz), price decks, payability
        ▼
 6 Finance ─ capex/opex/royalty (state tables)/tax/closure bond → DCF per r → P90/P50/P10, P(NPV>0)
        ▼
 7 Decision & review ─ go/stop/sample-more, VOI, stage gate (review status), signed CP sign-off
 Side models: water/tailings/closure (GoldSim-like, stochastic rainfall), footprint & no-go masks
 Live loop (operations): OPC UA/PI → reconciliation → recalibrate 2/4 → reforecast 3–6
```

- **Uncertainty propagation.** Carry a realisation index `r` and a seed through every stage, so one Monte Carlo run is a coherent path (geology r → schedule r → plant r → NPV r). That is the generalisation of the workbench's seeded sampler, with "same seed = same verdict." Use surrogates for stages 3–4 when N×periods is large, as in the Cortez meta-model approach.
- **Event-sourced provenance.** Extend `Known<T>` into a lineage graph. Each derived artifact (BlockModel v3 r17, Schedule v2, Flowsheet case 5) records its input artifact IDs plus revisions (`revisionOf`), its code version and its seed. This mirrors OSDU's `ancestry`. Store events append-only with hash chaining (the `Source.sha256` idea extended to events), so royalty and traceability checks can be audited.
- **SX cascade model (new, in-house, TypeScript core plus Python validation).** A countercurrent multi-stage solver per element, with separation factors β and distribution ratios D as functions of pH and extractant. Stage-by-stage convergence follows the METSIM approach. Expose stages, O/A ratio, reflux and scrub as what-if inputs through `createEditHistory`. Validate against published REE SX results; export stream tables to METSIM/SysCAD for engineering-grade design. **Label it "screening-grade"** in the platform's honesty labels.
- **Multi-tenant, multi-jurisdiction config.** Royalty schedules, licence types, no-go categories, classification code (JORC / NI 43-101 / UNFC / Malaysian code) and datum are **jurisdiction packs**: versioned data, not code. This extends `deck-config.ts` (sources, auth) to `jurisdiction`, `classification`, `royalty`, `crs` and `units`.
- **Offline field + cloud.** Field devices write events locally and sync; the server is the source of truth for derived models (see earlier notes). Models are never edited offline; scenarios are, as edit-history steps that replay on sync.
- **Compute.** Generalise the job contract in `storage/jobs.ts`: add `JOB_TYPES` such as `geomodel-realisations`, `block-estimate`, `schedule`, `flowsheet-mc`, `npv-mc`, `water-balance` and `omf-export`. Python workers (GSTools, GemPy, SimPEG, PHREEQC via phreeqpy **(unverified binding name)**, OR-Tools for scheduling **(unverified fit)**) sit behind the same checkpoint/resume contract. Light Monte Carlo stays in the browser compute worker.

### Gaps
- No primary source this session on open-source mine schedulers or pit optimisers. Background **(unverified)**: there are open Lerchs–Grossmann/pseudoflow implementations and MineLib benchmark instances.
- No public, validated REE SX dataset was located this session for calibrating the in-house cascade model.
- Whether to use event sourcing with a CRDT for offline sync, or server-authoritative sync, was not researched here (the earlier note Q4 covers sync).

## Recommendations: module map and phased architecture reusing subsurface-workbench

### Takeaway
Build the mineral platform as a **sibling app in the same monorepo** (`apps/mine-deck` or similar) on a new `@…/mineral-core` package. It should reuse `subsurface-core`'s domain-neutral parts: `known.ts`, `edit-history.ts`, `review/`, `state.ts` bus, `storage/jobs.ts`, `crs.ts`/`gis*.ts`, `files/` + `normalise/` patterns, `trajectory.ts`, `seismic-store/` chunking. It should also reuse `subsurface-react`'s three.js WebGPU scenes and GIS map. Add a server (the packages fetch nothing) with an event store, an artifact and realisation store, and Python job workers. Phase it as: evidence → resource → plan → plant (SX) → product/finance → live operations.

### Cited Findings
- Repo structure and facts used for the map (read-only skim):
  - `packages/core/src/`: `known.ts`, `edit-history.ts`, `state.ts`, `review/`, `storage/` (broker, upload, ranges, jobs, http, azure-blocks, osdu-file, segy-ranged), `seismic-store/` (builder, codec, quantise, grid, reader, writer), `files/`, `normalise/` (identity, merge, findings, plausible, uom, position…), `integration/` (mapping, suggest, report), `crs.ts`, `gis.ts`, `gis-layers.ts`, `trajectory.ts`, `decline.ts`, `osdu.ts`, `ppdm/`, `etp/`, `deck-config.ts`, `fetch-guard.ts`, `own-format/`, `dataset.ts`, `columnar-contracts.ts`.
  - `apps/deck/src/`: `deck/` (Deck, Dock, Tile, Links, TimeRail, WhatIfBar, CommandBar, share-codec, store, timeline), `modules/` (23+ modules incl. DataIntegration, DataSources, Review, Globe, Site3D, Section3D, Decline, Nodal*), `data/` (volumetrics-model, map-model, dca, nodal-model, earth-model…), `compute/` (worker, run, jobs), `review/`, `auth/`.
  - Docs: `docs/DATA_NORMALISER.md` (one adapter → normaliser path for every source), `docs/OSDU_CONFORMANCE.md` (adapter checked against spec, not just the mock), `docs/SEISMIC_STORE.md` (SWVOL chunked store + converter job), `docs/LARGE_FILES.md`, `docs/compliance/` (DATA_FLOW, PRIVACY, THREAT_MODEL), `docs/REBUILD_PLAN.md` (signals bus: modules react to each other visibly).
- The current mapping module uses thin-plate splines, not kriging (`apps/deck/src/data/map-model.ts`), so it must not feed resource numbers. — `reports/Pahang Mining Corporation POC research.md`
- Seequent Evo exposes an object service, a Block Model API (partial column/sub-volume updates) and a Python SDK. — [Block Model API](https://developer.seequent.com/docs/api/blockmodel/block-model-api); [evo-objects](https://developer.seequent.com/docs/sdk/evo-python-sdk/evo-objects)

### Inferences
**Module map (deck tiles, which react to each other over the signal bus)**

| # | Module (tile) | Chain stage | Built from (workbench file) | New |
|---|---|---|---|---|
| 1 | Globe / Tenement map | all | `modules/Globe.tsx`, `packages/react` `/gis`, `gis-layers.ts`, `crs.ts` | Licence/tenement layers, no-go masks, GDM2000/MRSO datums, jurisdiction packs |
| 2 | Data Sources & Integration | evidence | `modules/DataSources.tsx`, `DataIntegration.tsx`, `files/`, `normalise/`, `integration/` | Adapters: drillhole CSV, lab SIF/CSV certs, OMF v1/v2, Evo, ERML WFS, GeoParquet, COG/STAC, OPC UA/PI |
| 3 | Samples & custody | evidence/proof | `known.ts` (`Source.sha256`) | Event-sourced custody ledger, QAQC charts, bag/barcode |
| 4 | Drillholes (3D + strip logs) | evidence | `trajectory.ts`, `packages/react` trajectory/log tracks, `Section3D.tsx`, `Site3D.tsx` | Interval tables, compositing, grade colouring |
| 5 | Geophysics & remote sensing | exploration | `seismic-store/` (chunked grids), `Attributes.tsx` pattern | Mag/rad/IP grids, LiDAR DEM, InSAR |
| 6 | Prospectivity / targets | exploration | `volumetrics-model.ts` sampler | MPM with uncertainty, explored-ground audit |
| 7 | Geological & block model | resource | `earth-model.ts`, `horizon-model.ts`, `fault-model.ts` patterns; SWVOL chunking for blocks | Block-model store (sub-blocked, columnar, realisations), voxel renderer, Python estimation jobs |
| 8 | Resource & classification | resource | `volumetrics-model.ts` (P90/P10, tornado) | Tonnes×grade×recovery, CRIRSCO/JORC/UNFC enum, grade–tonnage curves, CP sign-off via `review/` |
| 9 | Method selection & mine plan | extraction | `Designer.tsx` / `design-builder.ts` / `briefToWellDesign` (brief → drawable design pattern) | Pit shells, ISL/heap-leach panel layout for ionic clay, schedule per period |
| 10 | Schedule & time rail | extraction | `TimeRail.tsx`, `timeline.ts`, `wellAsOf` concept, `Decline.tsx` charts | Period schedule; "deposit as of date" (mined-out, rehab) |
| 11 | Flowsheet & SX designer | processing | `Nodal*.tsx` (network/curve UX), `WhatIfBar.tsx`, `edit-history.ts` | Unit-op DAG, mass balance, SX cascade solver, METSIM/SysCAD stream export |
| 12 | Product & market | product | — | Product specs (MREO/TREO/separated oxides, doré), price decks, payability |
| 13 | Economics & decision | finance | `volumetrics-model.ts` (`monteCarlo`, `tornado`), `edit-history.ts` | DCF/NPV-MC, state royalty tables, closure cost, VOI, go/stop/sample-more |
| 14 | Environment, water & closure | closure | `integrity-model.ts`/`Barriers.tsx` pattern | Footprint, water balance (stochastic), rehab cost into NPV |
| 15 | Operations & reconciliation | production | `LiveDrilling.tsx`, `LiveFromStore.tsx`, `etp/` streaming pattern | OPC UA/PI ingest, material lots (ISA-95), reconciliation, model recalibration |
| 16 | Traceability & royalty audit | product/regulator | `review/` (threads, status, revision hash) | Lot genealogy pit→product, royalty cross-check, illegal-mining alerts |
| 17 | Review / stage gates | all | `modules/Review.tsx`, `review/` | Gates: Exploration → Scoping → PFS → FS → Licence → Operate → Close |

**Signals to add to the bus (`state.ts` `StateEventType`)**
- `block-pick` (i,j,k + realisation)
- `drillhole-interval` (hole, from, to)
- `period` (schedule period, like `time`)
- `realisation` (r, seed)
- `stream` (flowsheet stream id)
- `lot` (material lot id)
- `scenario` (edit-history step)

Each gets one colour, per the rebuild plan's signal rule.

**Core package split**
- Move the domain-neutral parts into a shared package. Name the parts explicitly rather than duplicating: `known.ts`, `edit-history.ts`, `review/`, `state.ts` (generalised event types), `storage/` (broker, jobs, upload, ranges), `fetch-guard.ts`, `crs.ts`, `gis*.ts`, `deck-config.ts` (schema extended), `columnar-contracts.ts`, `seismic-store/` codec and quantise as a generic chunked-grid store.
- Make `volumetrics-model.ts` generic: `random`, `triangular`, plus `lognormal`, `pert` and a Gaussian copula, moved into core as `sampling.ts`.
- New `mineral-core`: `drillhole.ts` (desurvey via `trajectory.ts`, compositing), `block-model.ts` (columnar, sub-blocks, realisations), `classification.ts` (CRIRSCO + UNFC codes as data), `flowsheet.ts` (DAG mass balance), `sx-cascade.ts`, `economics.ts` (DCF, royalty), `lineage.ts` (artifact graph on top of `Known`), `erml.ts`, `omf.ts`, `evo.ts` adapters.

**Server (new; the packages stay store-nothing)**
- Postgres/PostGIS: an event store (append-only, hash-chained) plus projections.
- Object store: artifacts such as block-model chunks, COG, COPC, OMF.
- A job service implementing the existing `/jobs` contract for Python workers.
- Tenancy: per-tenant partition (like OSDU `dataPartition`), per-tenant keys, jurisdiction packs.
- Deployment: on-prem or Malaysian region (earlier notes).

**Phases**
1. **Evidence & proof.** Modules 1–4, 17. Custody ledger, drillholes, public data, ERML/OMF import. Reuses the most.
2. **Resource.** Modules 5–8. Python estimation jobs, block-model store and voxel view, classification, Evo/OMF export.
3. **Plan & economics.** Modules 9, 10, 13, 14. Schedule per realisation, ranged NPV with royalty and closure, VOI.
4. **Processing & product.** Modules 11–12. Flowsheet DAG, ionic-clay leach + SX cascade (screening-grade), product spec, METSIM/SysCAD export.
5. **Operate & trace.** Modules 15–16. OPC UA/PI ingest, ISA-95 lots, reconciliation and recalibration, royalty and traceability audit; OSDU-style catalogue export once OSDU-for-mining matures.

**What not to reuse:** casing, hydraulics, torque-drag, kick tolerance, WITSML/ETP drilling semantics, PPDM well master. Reuse their *patterns* only: adapter + conformance doc, streaming live view.

### Gaps
- Not verified whether `seismic-store/` codec and quantise can hold multi-column categorical block models without changes; this needs a code-level spike.
- No benchmark of browser voxel rendering for typical block-model sizes (millions of blocks) on the existing WebGPU stack.
- Licensing and terms for Evo API access by a third-party platform (partner programme, costs) were not found.
- The PMC/JMG data formats and any Malaysian mineral resource reporting code specifics were not researched in this session.
