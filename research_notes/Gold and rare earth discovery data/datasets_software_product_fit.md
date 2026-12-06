# Open datasets, software ecosystem and market landscape for gold and REE exploration, and where a "subsurface workbench" could add value

Research method note (Dec 2026): this was done with web search plus a read-only skim of the repo. `www.usgs.gov` could not be fetched from this session because the network blocked it. USGS facts below therefore come from search-result snippets, data.usgs.gov records or third-party mirrors. Items marked "background, unverified" come from prior knowledge, were not confirmed in this session, and are listed only under Gaps.

## What subsurface-workbench is today (repo context)

### Takeaway
Subsurface-workbench is a proprietary TypeScript/React/three.js (WebGPU with WebGL2 fallback) browser "deck" of about 23 linked modules. It is built for **wells**: oil and gas, and geothermal (Utah FORGE). It has no mineral-exploration features (drillhole assays, potential-field grids, geochemistry, block models). It does have reusable foundations that carry over directly: a file-adapter/normaliser layer, LAS and SEG-Y parsing, CRS handling, a 3D/2D/GIS rendering stack, a compute worker, and an "honesty" design rule (show what the data cannot resolve as a range).

### Cited Findings
- The README describes it as "a subsurface visualisation and calculation toolkit". The packages "store nothing and fetch nothing"; the host owns data and persistence. As of October 2026 the old app was purged and `apps/deck` is being rebuilt (phases 0–3 done). — /home/user/subsurface-workbench/README.md
- Packages: `@ikhmalputra/subsurface-core` (minimum-curvature trajectories, API 5C3 casing ratings, hydraulics, petrophysics (Vsh, Archie, M–N), LAS 2.0 and SEG-Y parsing, CRS/GIS for WGS84/Web Mercator/UTM, validated contracts); `@ikhmalputra/subsurface-react` (well section, log tracks, seismic section, 3D well/site scenes, GIS map); `packages/fixtures` (FORGE data CC BY 4.0, 118 FORCE 2020 North Sea wells CC BY 4.0). Neither package is published. — README.md
- Stack: Node 24, pnpm monorepo, Vite, three.js WebGPU renderer with TSL shaders, meshopt glTF, a compute worker for parsing and heavy models, and static GitHub Pages hosting. — README.md
- Deck modules (`apps/deck/src/modules`) are all well, drilling, production and seismic: AntiCollision, Correlation, Curtain, Decline, Geomechanics, Horizons, LiveDrilling, Nodal*, Petro*, SeismicStores, Stimulation, TorqueDrag, Trajectory, DataIntegration/DataSources/OwnFormat. — repo listing
- The docs include O&G data-standard adapters (OSDU conformance, PPDM, WITSML/ETP, a seismic store) and a data normaliser in which "every file format is an adapter in `packages/core/src/files/`". — /home/user/subsurface-workbench/docs/DATA_NORMALISER.md, docs/ listing
- The domain-study build rule says: "a tool runs on real records, on the user's own input, or on data labelled synthetic; nothing is invented … the order to build in is set by which real, openly licensed data exists". — docs/SUBSURFACE_DOMAIN_STUDY.md
- The feature-bets doc's honesty rule says: "What the data cannot resolve is shown as a range, a band or 'not resolved', never as a point." — docs/FEATURE_BETS_2026-10.md

### Inferences
- The existing normaliser/adapter pattern, LAS and SEG-Y parsing, CRS code and WebGPU 3D scenes map onto mineral work as follows. Downhole logs are LAS and drillholes are trajectories (the minimum-curvature code applies to drillhole desurveying). The missing pieces are gridded potential-field data (ERS/GeoTIFF/Geosoft GRD/NetCDF), line data (ASEG-GDF2, Geosoft GDB), assay tables (collar/survey/assay/lithology CSV), block models, and the geochemistry statistics and prospectivity modelling (MPM) tools.
- The "nothing is invented / range not point" ethos fits well with an "honest uncertainty" positioning in mineral prospectivity, which the literature says is mostly missing (see the practitioner-gaps section).
- The product has no mineral domain features today, so any gold/REE move is effectively a new vertical on a shared visualisation and data core.

### Gaps
- The repo docs give no target customer or pricing for mineral users. That is a business decision for the user.

## (a) Free and open data sources: formats, APIs, licensing

### Takeaway
Gold/REE explorers can get a very large amount of free, mostly permissively licensed data: government airborne magnetic, radiometric and EM data, gravity, geochemistry, deposit databases, open-file company reports, satellite multispectral and hyperspectral imagery, and LiDAR. It is spread across dozens of portals in heterogeneous and partly proprietary formats (ERS, Geosoft GRD/GDB, ASEG-GDF2, PDFs of scanned reports). Ingestion and normalisation is therefore the real cost. Australia (GA plus the states) and Finland are the most API-friendly. USGS data is public domain but fragmented across ScienceBase releases.

### Cited Findings
**USGS (United States)**
- Earth MRI collects geological, geophysical, geochemical and lidar data "to support domestic critical mineral exploration". Airborne magnetic/radiometric surveys are a companion to mapping and lidar over areas with critical-mineral potential. Each data release is listed on the Earth MRI data page (e.g. "Airborne magnetic and radiometric survey, Sierra Madre–Elkhead–Medicine Bow, WY/CO, 2023–2024"). — [USGS Earth MRI data](https://www.usgs.gov/special-topics/earth-mri/data); [USGS Earth MRI geophysical surveys](https://www.usgs.gov/special-topics/earth-mri/science/geophysical-surveys)
- Earth MRI releases are hosted in ScienceBase and mirrored to data.usgs.gov with DOIs. Example: the Basin and Range regional airborne EM and magnetic survey (NV/OR/CA, 2022–23), doi:10.5066/P1UKDJSM. — [data.usgs.gov record](https://data.usgs.gov/datacatalog/data/USGS:65c3a97ed34ef4b119cae594)
- MRDS: "as of 2011, USGS has ceased systematic updates to MRDS". It remains the best USGS collection for non-US locations. It is also served as an ArcGIS FeatureServer. — [Nevada Bureau of Mines MRDS service](https://gisweb.unr.edu/nbmg/rest/services/MineralsAndEnergy/MRDS_NV/MapServer); [USGS MRDS FeatureServer](https://energy.usgs.gov/arcgis/rest/services/Hosted/Mineral_Resource_Data_System/FeatureServer/0)
- USMIN is the successor: "the authoritative source of the most important mines, mineral deposits, and mineral districts of the United States". Its team digitised about 600,000 mining-related features from topographic maps. — [USGS USMIN](https://www.usgs.gov/centers/gggsc/science/usmin-mineral-deposit-database)
- The DARPA/USGS AI for Critical Mineral Assessment Competition training and validation data (map georeferencing and feature extraction) was released CC0 1.0, v2.0 in July 2025. — [USGS data release](https://www.usgs.gov/data/training-and-validation-data-ai-critical-mineral-assessment-competition-ver-20-july-2025)
- USC ISI's MinMod is a knowledge graph of mineral-site data that ISI calls "the largest publicly available single source of mineral site data anywhere in the world". DIGMAPPER digitises historical maps (under 25 minutes per map across more than 100 test maps). — [USC ISI](https://www.isi.edu/news/80189/ai-is-powering-the-search-for-americas-critical-minerals/)

**Geoscience Australia and Australian states**
- GADDS2 (Geophysical Archive Data Delivery System) serves GA geophysics over HTTP. **Grids are NetCDF, GeoTIFF and ERS (ERMapper); point/line data are NetCDF and ASEG-GDF2.** The same boilerplate appears on many GA data.gov.au records (e.g. National Gravity Compilation 2019). — [data.gov.au – National Gravity Compilation 2019](https://data.gov.au/data/dataset/national-gravity-compilation-2019-cscba-image10/resource/8e1e200f-b00d-406c-a9ee-07f288a8a26c)
- AusAEM is the "world's largest AEM survey flown to date", covering about 2.5 million km² of mostly northern Australia, with regional conductivity models. **Its data.gov.au record shows "Licence Not Specified"**, so check the licence per product. — [data.gov.au AusAEM](https://data.gov.au/data/dataset/deedcc48-9b4a-4bb1-9b4a-e2e0f3f47d6a)
- Exploring for the Future (EFTF) national datasets include AusAEM, AusArray and AusLAMP; the final program showcase was August 2024. — [EFTF – Australia's Resources Framework](https://www.eftf.ga.gov.au/australias-resources-framework)
- A recent per-survey example: the 2025 Narryer (WA) airborne magnetic/radiometric survey is CC BY 4.0, with merged grids produced by GA. — [Research Data Australia](https://researchdata.edu.au/5028-narryer-airborne-2025-wa/4018289)
- **WAMEX (Western Australia)** holds over 120,000 exploration reports. More than 100,000 open-file reports and supporting raw data are free to download, with spatial and text search through GeoVIEW.WA. Reports can be released after 5 years (Mining Act Reg 96(4)). It is listed on data.gov.au as DMIRS-033 under CC BY 3.0 AU. A separate WA "Company Mineral Drillhole and Surface Geochemistry Database" exists. — [WA Gov – Access WAMEX](https://www.wa.gov.au/service/natural-resources/mineral-resources/access-mineral-exploration-reports-wamex); [data.gov.au DMIRS-033](https://data.gov.au/data/dataset/mineral-exploration-reports-wamex); [WAMEX](https://wamex.dmp.wa.gov.au/Wamex); [WA drillhole geochem DB](https://www.wa.gov.au/service/natural-resources/mineral-resources/access-company-mineral-drillhole-and-surface-geochemistry-database)
- **GSQ Open Data Portal (Queensland)** replaces QDEX Data and QDEX Reports. It is CKAN-based at geoscience.data.qld.gov.au, offers "open API connectivity" without registration, and GSQ Labs publishes a CKAN API builder. A third party lists the Action API base as `https://geoscience.data.qld.gov.au/api/3/action` (package_search, package_show); verify against GSQ's own docs. The listing shows about 184,000–190,000 datasets. — [Business Qld GSQ Open Data Portal](https://business.qld.gov.au/industries/mining-energy-water/resources/minerals-coal/online-services/gsq-open-data-portal); [GSQ Labs CKAN API builder](https://geological-survey-of-queensland.github.io/gsq-labs/pages/ckan-api-builder); [apis.io listing](https://apis.io/providers/geoscience-data-qld-gov-au/); [data.qld.gov.au GSQ org](https://www.data.qld.gov.au/organization/about/geological-survey-of-queensland)
- GA and Mineral Resources Tasmania have flown high-resolution magnetic/radiometric surveys across parts of Tasmania; per-survey grids (e.g. North Central Tasmania thorium ppm grid) are on data.gov.au. — [data.gov.au N Central Tasmania Th grid](https://www.data.gov.au/data/dataset/north-central-tasmania-ppm-thorium-grid-geodetic/resource/502740f6-e252-45a2-9e20-dd34c7642bb7)

**Finland (GTK), UK (BGS), global**
- GTK Open Licence: compatible with CC BY 4.0, valid from 1 Dec 2025, and permits commercial use. **Not everything is open.** Some products are under a "Basic" licence; GTK's 2026 price list puts the mineral prospectivity modelling dataset under Basic. Hakku is the download gateway for deposits, mines, geophysical maps and observation data. The National Drill Core Archive holds about 4 million metres of core. GTK also publishes an MPM demo map service. — [GTK open licence](https://www.gtk.fi/en/open-licence/); [GTK data policy](https://www.gtk.fi/en/data-policy/); [GTK price list 2026](https://www.gtk.fi/app/uploads/2026/05/gtk_paikkatietoaineistot_hinnasto_price_list_for_digital_data_products_2026_05_27.pdf); [GTK drill core archive](https://www.gtk.fi/en/current/gtks-geological-sample-archive-one-of-the-largest-in-the-world-contains-around-4-million-metres-of-drill-cores-and-millions-of-other-samples/); [GTK MPM demo service](https://gtkdata.gtk.fi/arcgis/rest/services/MPM/MPM_DemoFiles/MapServer/layers)
- BGS publishes datasets as OGC web feature services. OneGeology provides dynamic geological map data for the world at about 1:1M. — [BGS](https://www.bgs.ac.uk/?p=10351)
- BGS and IBM Hartree built an AI pipeline over about 40,000 pages of 1970s–80s UK mineral exploration reports (typed, handwritten, maps, tables). It uses a multimodal vision-language model without OCR. The source is a lecture abstract for June 2026, so treat it as provisional. — [NORA (NERC) abstract](https://nora.nerc.ac.uk/id/eprint/542159/)

**Mindat**
- The Mindat API requires an API key. The OpenMindat Python package (alpha, PyPI v0.0.x–0.9) and the OpenMindat R package (CRAN v1.0.0, MIT) wrap it. There are about 400,000 localities, and docs warn that broad locality queries can exceed server limits. — [OpenMindat GitHub](https://github.com/ChuBL/OpenMindat); [PyPI](https://pypi.org/project/openmindat/); [CRAN OpenMindat](https://search.r-project.org/CRAN/packages/OpenMindat/index.html); [GMD 2025 Mindat data paper](https://gmd.copernicus.org/articles/18/4455/2025/)

**Remote sensing**
- EnMAP (DLR hyperspectral): the DLR geoservice marks data as restricted under an EnMAP Data License ("EnMAP data ©DLR … All rights reserved"). A 2025 review describes it as freely accessible and used to map white mica, kaolinite and alunite (alteration minerals relevant to epithermal and porphyry gold). These descriptions conflict, so check current terms. — [DLR geoservice](https://geoservice.dlr.de/data-assets/rlyibn8gjc58.html); [DGGV EnMAP mineral mapping](https://www.dggv.de/e-publikationen/hyperspectral-airborne-and-satellite-data-from-enmap-for-mineral-mapping-of-raw-material-at-gamsberg-aggeneys-area-south-africa/); [EarthDaily EnMAP vs airborne](https://earthdaily.com/blog/hyperspectral-imaging-for-mining-enmap-satellite-data-versus-spectir-airborne-data)

**Formats (proprietary lock-in evidence)**
- The Geosoft GDB is a binary, object-oriented format designed in 1992. A Pangeo thread on converting GDB "at scale" to Zarr/HDF5 for ML calls it "a proprietary format from a company that has been bought by a company and then another company". — [Pangeo discourse](https://discourse.pangeo.io/t/geosoft-gdb-converstion-at-scale/4662); [Seequent help – About the Geosoft Database](https://help.seequent.com/Oasismontaj/2026.1/Content/ss/prepare_om/work_with_databases/c/oasis_databases.htm)
- A Geosoft-grid-to-raster converter project notes that you "need Geosoft/login access to use the converter" and that the free viewer can't export. Its author argues governments should publish open-format versions. — [GitHub RichardScottOZ/Geosoft-Grid-to-Raster](https://www.github.com/RichardScottOZ/Geosoft-Grid-to-Raster)
- An Oasis montaj licence is needed to export SEG-Y into GDB, Geosoft voxel and GRD. — [Seequent GM-SYS SEG-Y Reader help](https://help.seequent.com/GMSYS/2024.2/Content/ss/gmsys_2d/utilities/SEG-Y/c/segy_welcome.htm)

### Inferences
- The minimum viable ingest set for gold/REE is: GeoTIFF, ERS, NetCDF and Geosoft GRD grids; ASEG-GDF2, CSV and (ideally) GDB line data; collar/survey/assay/lithology CSV plus LAS for drillholes; shapefile/GeoPackage/WFS for geology and deposits; and PDF/TIFF reports. The repo already has LAS and SEG-Y.
- For REE in particular, radiometric thorium and uranium channels (GA national grid, state surveys, Earth MRI), carbonatite/alkaline-intrusion mapping and deposit databases (MRDS/USMIN/MinMod/Mindat) are the open evidence layers. For gold: magnetics (structure), gravity, AEM, alteration mapping (ASTER/EnMAP), geochemistry and structural geology.
- Licences vary at the product level, not the agency level (AusAEM "not specified", GTK Basic vs Open, EnMAP restricted). A product must therefore track licence per layer.

### Gaps
- Could not fetch usgs.gov pages directly (network block), so exact Earth MRI file formats and line-km totals are unconfirmed. Background, unverified: USGS releases usually ship Geosoft GDB/GRD plus CSV/XYZ and sometimes GeoTIFF; USGS data is public domain.
- NURE HSSR (stream-sediment geochemistry) and NURE aerial radiometrics: no source retrieved this session. Background, unverified: available from USGS mrdata, public domain, useful for U/Th (REE proxies).
- Not verified this session: Macrostrat API (background: a free REST API at macrostrat.org, CC BY 4.0), Copernicus Sentinel-2 (background: free and open, via the Copernicus Data Space Ecosystem with STAC/OData APIs), ASTER (background: free via NASA Earthdata/LP DAAC since 2016), USGS 3DEP (background: public domain, via AWS/OpenTopography/TNM), OpenTopography API (background: free API key), NRCan/Ontario OGSEarth (background: Ontario Open Government Licence, OGS AFRI assessment files), MRT Tasmania (background: open-file reports via the MRT Document Search).
- No current, authoritative licence statement for GA's national magnetic/radiometric grids was retrieved (background: GA data is generally CC BY 4.0).

## (b) Open-source tools

### Takeaway
A mature open Python stack covers almost every exploration computation: implicit geological modelling (GemPy, LoopStructural), geophysical inversion (SimPEG, pyGIMLi), gridding and potential fields (Fatiando a Terra), geostatistics, GIS (QGIS/GDAL) and MPM (EIS Toolkit plus a QGIS plugin). What is missing is a usable integrated front end, especially a web one. The OSS pieces are libraries or desktop plugins that require Python environments.

### Cited Findings
- GemPy: open-source implicit potential-field geomodelling. It is explicitly a response to "powerful methods being locked behind commercial paywalls" and implements the 3D GeoModeller co-kriging algorithm. — [GMD 2019 GemPy paper](https://gmd.copernicus.org/articles/12/1/2019/gmd-12-1-2019.pdf)
- LoopStructural (Loop project, OneGeology-affiliated): implicit modelling of multiple stratigraphic groups, faults, folds and unconformities. Its focus is "hard-rock regional modelling scenarios, which are generally data-poor". — [GMD 2021 LoopStructural](https://gmd.copernicus.org/articles/14/3915/2021/)
- map2loop (Hamersley Basin case study) automates export of a single input file for both GemPy and LoopStructural from survey map data. — [GMD preprint gmd-2020-400](https://gmd.copernicus.org/preprints/gmd-2020-400/gmd-2020-400.pdf)
- SimPEG is a geophysical inversion framework, not a geomodeller. It was benchmarked alongside pyGIMLi, BERT and ResIPy on geoelectric inversion. — [Geoscience Letters 2022](https://link.springer.com/10.1186/s40562-022-00214-1)
- EIS Toolkit (Horizon Europe grant 101057357) is a Python backend combining ML and spatial analysis for MPM. The EIS QGIS Plugin (Wizard plus Processing algorithms; v1.0.6, 3 Jul 2025, QGIS 3.16–3.99) needs the toolkit installed in a separate Python environment. Both are still in active development. — [GitHub eis_qgis_plugin](https://github.com/GispoCoding/eis_qgis_plugin); [QGIS plugin page](https://plugins.qgis.org/plugins/eis_qgis_plugin/); [CORDIS](https://cordis.europa.eu/article/id/461087-advanced-tools-support-low-impact-mineral-prospectivity-mapping)
- USGS/SRI (CriticalMAAS) used LLMs to parse historical USGS mining reports for location labelling and deposit-type classification. QueryPlot (arXiv 2026) generates evidence layers from natural-language queries and summarises reports into deposit models. — [SRI](https://www.sri.com/press/story/can-ai-help-us-find-valuable-minerals/); [arXiv QueryPlot](https://arxiv.org/html/2602.17784v1)

### Inferences
- The OSS ecosystem is Python-centric and the workbench is TypeScript/browser. The pragmatic architecture is a browser front end with a Python compute service (or Pyodide/WASM for light tasks). Rewriting GemPy, SimPEG or EIS in TS is not realistic.
- A credible open interchange is valuable. OMF (Open Mining Format), PyVista/VTK and Zarr/NetCDF are candidates.

### Gaps
- No sources retrieved this session for Verde/Harmonica (background, unverified: Fatiando a Terra, BSD-3), pyGIMLi licence, GeostatsPy/gstools/pyGSLIB, PyVista (MIT), OMF (background: Seequent-originated open spec, MIT, v2 in development), Datamine "Studio" free versions. No search hit on OMF practitioner sentiment.
- No GitHub activity metrics (stars, release cadence) were gathered.

## (c) Commercial tools, competitive landscape, pricing, M&A

### Takeaway
The market has consolidated into a few strategic owners: Bentley (Seequent: Leapfrog, Oasis montaj/Geosoft, GeoStudio, Evo cloud), Weir (Micromine, about US$826–840M, 2025), and others (Datamine, Maptek, Deswik, Sandvik). Seequent is moving to a cloud platform (Evo) with open APIs. Licence pricing is mostly "contact sales". Published day rates (Leapfrog Geo about US$156/day, capped at US$2,340/month; Oasis montaj Ultimate US$245/day) imply annual seats in the tens of thousands of dollars, a real burden for juniors.

### Cited Findings
- Bentley agreed in March 2021 to acquire Seequent for about US$1.05B (US$900M cash plus 3,141,361 BSY Class B shares). Bentley expected Seequent to add more than US$80M ARR in 2021 and about 10% to its key metrics. — [Business Wire, Bentley release](https://www.businesswire.com/news/home/20210311006015/en/Bentley-Systems-Enters-into-$1.05-Billion-Agreement-to-Acquire-Seequent-Global-Leader-in-3D-Modeling-Software-for-the-Geosciences); [Yahoo/Reuters](https://uk.finance.yahoo.com/news/bentley-systems-buy-software-maker-213648198.html)
- Weir Group agreed in February 2025 to buy Micromine (Mining Software Holdings, Perth) for £657M (about US$826M) cash. It completed on 30 April 2025 at about £624M EV (about US$840M reported). — [Mining.com](https://www.mining.com/weir-group-to-acquire-mining-tech-company-micromine-for-826m); [Mining.com completion](https://www.mining.com/?p=1177786); [Morningstar](https://www.morningstar.co.uk/uk/news/AN_1746010165679438500/in-brief-weir-completes-acquisition-of-mining-software-firm-micromine.aspx)
- Seequent Evo was launched at PDAC in March 2025. It is a cloud platform to centralise geoscience data, with "open APIs" and opt-in AI/ML, plus native apps BlockSync (block-model system of record) and Driver (ML exploratory data analysis). It extends Leapfrog into the cloud. — [Business Wire Evo](https://www.businesswire.com/news/home/20250303514532/en/Introducing-Seequent-Evo-Redefining-Geoscience-Collaboration-and-Data-Management-for-Faster-and-Smarter-Decision-Making); [Seequent](https://www.seequent.com/introducing-seequent-evo/)
- Leapfrog Geo pricing is not published ("enquire"). The Consultants Daily plan costs US$156/day, capped at US$2,340/month, plus a US$400 activation fee. Oasis montaj Ultimate on Pay & Go costs US$245/day, with daily, weekly and 12-month named or shared licences. — [Seequent Consultants Daily](https://www.seequent.com/help-support/seequent-id/consultants-daily); [Seequent Oasis montaj Pay and Go](https://www.seequent.com/products-solutions/geosoft-oasis-montaj/pay-and-go); [Seequent pricing](https://seequent.com/pricing)
- KoBold Metals (AI exploration, owner-operator model) raised a US$537M Series C in January 2025 at about US$2.96B valuation, with about US$1.2B raised in total. A further about US$200M raise was reported in November 2025; amounts are inconsistent across sources. — [TechCrunch](https://techcrunch.com/2025/01/02/kobold-used-ai-to-find-copper-now-investors-are-piling-in-to-the-tune-of-537m); [Axios Nov 2025](https://www.axios.com/pro/climate-deals/2025/11/17/kobold-200-million-minerals); [CB Insights](https://www.cbinsights.com/company/kobold-metals/financials)
- DARPA CriticalMAAS (now complete) ran about a dozen pilot critical-mineral assessments with USGS. Hackathons cut the workflow to about 2.5 days, against about 2 years for a typical assessment, but outputs must still pass USGS scientific standards and peer review. — [DARPA news 2025](https://www.darpa.mil/news/2025/usgs-ai-mineral-assessment); [DARPA program](https://www.darpa.mil/research/programs/critical-mineral-assessments-with-ai-support); [HPCwire](https://www.hpcwire.com/aiwire/2025/01/16/darpa-usgs-accelerate-critical-mineral-mapping-with-ai-powered-workflow/)
- VerAI (founded 2020, Massachusetts) runs an AI mineral asset portfolio model focused on concealed deposits; no funding figures were found. — search results only (no primary source retrieved)

### Inferences
- The well-funded AI players (KoBold, VerAI, Earth AI) are **explorers that own projects**, not software vendors. The software layer for everyone else is Seequent/Micromine/Datamine plus OSS. A new tool sells to juniors, consultants, prospectors, surveys or investors, not to KoBold.
- Seequent Evo's "open APIs" make integrating with Evo, rather than competing head-on, a plausible strategy.
- At about US$2,340/month capped (Leapfrog consultant plan), a full-year seat is plausibly US$15–30k+. That is an inference from day rates; real annual quotes are not public.

### Gaps
- No public pricing found for Micromine, Datamine Discover/Studio, Maptek Vulcan, Deswik, MX Deposit, acQuire, ioGAS or Mira Geoscience. No primary source was retrieved for Datamine ownership (background, unverified: Datamine owned by Constellation Software, 2019) or Deswik (background, unverified: acquired by Sandvik, 2022). No source on Earth AI funding.
- Bentley does not appear to break out Seequent revenue after the acquisition; no 2025–26 Seequent ARR figure was found.

## Market size estimates (2024–2026)

### Takeaway
Estimates for "geology and mine planning software" cluster around **US$0.8–2.3B in 2025, growing about 7–10% per year**. Broader "mining software" estimates range from US$3.4B to US$19.8B depending on definition. All figures come from syndicated market-research summaries with opaque methods. The one hard anchor is Seequent at about US$80M+ ARR in 2021.

### Cited Findings
- Geology and mine planning software: US$792M (2025) to US$1,338M (2031), 9.1% CAGR; US$885M (2025) to US$1,920M (2034); US$988M (2025) to US$1,642M (2032), 7.6% CAGR; and a high of US$2.34B (2025) to US$4.92B (2033). — [MarketResearch.com (APO/LP Information)](https://www.marketresearch.com/LP-Information-Inc-v4134/Global-Geology-Mine-Planning-Software-41868552); [Global Growth Insights](https://www.globalgrowthinsights.com/market-reports/geology-and-mine-planning-software-market-125032); [DataHorizzon](https://datahorizzonresearch.com/geology-and-mine-planning-software-market-73029); [Intel Market Research](https://www.intelmarketresearch.com/geologymine-planning-software-market-market-21388)
- "Geological modelling software" is put at about US$2.12B (2025) to US$4.18B (2032), 10.2% CAGR. — [360iResearch via MarketResearch.com](https://www.marketresearch.com/360iResearch-v4164/Geological-Modelling-Software-Technology-2D-43515640)
- Broader mining software is estimated at US$3.38B to US$19.75B (2025), with one estimate of US$12.06B and 8.22% CAGR. — [Fortune Business Insights](https://www.fortunebusinessinsights.com/mining-software-market-116898); [Market Research Future](https://www.marketresearchfuture.com/reports/mining-software-market-29412); [Spherical Insights](https://www.sphericalinsights.com/reports/mining-software-market)
- Seequent was expected to contribute more than US$80M ARR in 2021. — [Business Wire](https://www.businesswire.com/news/home/20210311006015/en/Bentley-Systems-Enters-into-$1.05-Billion-Agreement-to-Acquire-Seequent-Global-Leader-in-3D-Modeling-Software-for-the-Geosciences)

### Inferences
- The exploration-only slice (geology, geophysics, prospectivity, excluding mine planning and operations) is likely a few hundred million US$ per year. That is an inference from the about US$1B geology/mine-planning figure and Seequent's scale. A niche web tool aimed at juniors and consultants is a small-business-scale opportunity unless it captures data or services revenue.
- Exits are real: about US$1B (Seequent) and about US$0.8B (Micromine). Strategic acquirers exist for differentiated geoscience software.

### Gaps
- No vendor-neutral, methodologically transparent market sizing was found. Treat all figures as order-of-magnitude.

## Practitioner gaps and pain points

### Takeaway
The best-evidenced pains are (1) proprietary formats and licence-gated conversion (Geosoft GDB/GRD), (2) unstructured legacy reports (WAMEX alone has more than 100k open-file reports; BGS has about 40k pages of legacy reports), and (3) overconfident MPM with weak handling of uncertainty and negative samples. Collaboration and cloud are being addressed by incumbents (Seequent Evo). Licence cost for juniors is plausible given day rates, but no direct survey evidence was found.

### Cited Findings
- Geosoft GDB lock-in is a pain point: practitioners convert to Zarr/HDF5 for ML, and conversion needs a Geosoft login or licence. — [Pangeo](https://discourse.pangeo.io/t/geosoft-gdb-converstion-at-scale/4662); [GitHub Geosoft-Grid-to-Raster](https://www.github.com/RichardScottOZ/Geosoft-Grid-to-Raster)
- Legacy report extraction is an active problem area across BGS (VLM pipeline), USGS/SRI (LLMs on historical reports), the Mindat/GSA multi-agent LLM PDF-to-structured-data workflow (GSA Connects 2025), and Québec SIGÉOM (human-guided AI extraction with quality control, 2025). — [NORA BGS](https://nora.nerc.ac.uk/id/eprint/542159/); [SRI](https://www.sri.com/press/story/can-ai-help-us-find-valuable-minerals/); [GSA 2025 abstract](https://gsameetings.secure-platform.com/connects25/solicitations/103002/sessiongallery/schedule/items/95194/application/11011); [MRNF Québec](https://mrnf.gouv.qc.ca/en/quebec-mines/program/sigeom-30-years-innovation-from-data-integration-machine-learning)
- Accuracy caveat: an LLM (Llama 2) extracting well location and depth from historical records dropped to about 70% accuracy on unstructured image-based records. — [Sci Rep 2024 (Ma et al.)](https://digitaltools.labcd.unipi.it/wp-content/uploads/2025/06/ZhiweiMA-et-al_Information-Extraction-Historical-wells_s41598-024-81846-5.pdf)
- A BERT model fine-tuned on geoscience text reduced the prospectivity search space by about 87% on average for targeted deposit types (Natural Resources Research 2025). GA also published on NLP for geoscience text in prospectivity modelling. — [Springer s11053-025-10564-0](https://link.springer.com/article/10.1007/s11053-025-10564-0); [data.gov.au GA NLP](https://data.gov.au/data/dataset/87f483eb-b73b-4283-90c9-21028cebe672)
- MPM uncertainty: most deep-learning MPM "overlook inherent sources of uncertainty, resulting in overconfident predictions". In a gold case study (Henan), data uncertainty contributed more than model uncertainty. Negative samples are hard because "absence of known mineralization does not reliably indicate barren ground"; random background negatives add uncertainty. This is a 2026 EGUsphere preprint, not yet peer-reviewed. — [EGUsphere 2026-1293](https://egusphere.copernicus.org/preprints/2026/egusphere-2026-1293/egusphere-2026-1293.pdf)
- "Workflow-induced uncertainty": choices of feature-space dimensionality and ML method change MPM maps materially, and this is not captured by the aleatoric/epistemic decomposition. — [Natural Resources Research 2024, s11053-024-10322-8](https://link.springer.com/article/10.1007/s11053-024-10322-8)

### Inferences
- "Honest uncertainty" MPM (ensembles across workflows, explicit negative-sample sensitivity, data-coverage masks) is a differentiator backed by the research literature, and it matches the repo's existing "range not point" rule.
- Levelling and merging of surveys, drillhole-grid integration and web 3D viewing are plausible pains, but this session did not find direct practitioner quotes for them.

### Gaps
- No direct sources retrieved on survey levelling/merging complaints, Software Underground (SWUNG) discussion threads, or junior-explorer licence-cost surveys.

## (d) Realistic product opportunity areas and limits

### Takeaway
The most defensible wedges for subsurface-workbench, given its browser 3D stack, adapter-based normaliser and honesty ethos, are:
1. An **open-data ingestion and normalisation layer**: GA/GSQ/WAMEX/USGS/GTK to cloud-native formats with per-layer licence tracking.
2. A **web 3D viewer for drillholes, grids and models** that reads open formats (ERS/GRD/GDB/OMF/LAS) without a desktop licence.
3. **Report mining with human-in-the-loop QC and provenance.**
4. **MPM with explicit uncertainty**, using EIS Toolkit/sklearn as a backend.

Hard limits:
- Outputs cannot be public "Exploration Results/Targets" without a Competent Person.
- Prospectivity cannot replace field validation and drilling.
- Positive training labels are scarce and negative labels are unreliable.
- Licences vary per dataset.
- Incumbents (Seequent Evo) are moving into cloud collaboration.

### Cited Findings
- JORC public reporting requires formal sign-off by a Competent Person. The Code is principles-based. The draft review allows Competent Persons to rely on "specialist inputs subject to there being a reasonable basis". JORC aimed to finalise the revised Code with ASX/ASIC/CRIRSCO by Q1 2026, followed by mandatory ASX Listing Rules consultation. No AI-specific guidance was found. — [AusIMM CP baseline review 2022](https://www.ausimm.com/globalassets/downloads/jorc-competent-person---a-baseline-review-in-a-global-context-june-2022-final.pdf); [JORC draft feedback 2024–25](https://www.jorc.org/docs/Draft-JORC-Code-Summary-Feedback-Changes-2024-2025.pdf); [JORC review webinar Sep 2025](https://www.jorc.org/docs/20250910-An-Update-on-the-JORC-Code-Review-WebinarSlides.pdf)
- Even with DARPA-funded AI, USGS says outputs must still pass scientific standards and peer review. — [DARPA](https://www.darpa.mil/news/2025/usgs-ai-mineral-assessment)
- Negative samples and data uncertainty dominate MPM error. — [EGUsphere 2026-1293](https://egusphere.copernicus.org/preprints/2026/egusphere-2026-1293/egusphere-2026-1293.pdf)
- Seequent Evo already targets centralised data, collaboration, block-model system of record (BlockSync) and ML EDA (Driver). — [Business Wire Evo](https://www.businesswire.com/news/home/20250303514532/en/Introducing-Seequent-Evo-Redefining-Geoscience-Collaboration-and-Data-Management-for-Faster-and-Smarter-Decision-Making)
- Government programs (USGS CriticalMAAS/MinMod, the EU EIS Toolkit, GSQ CKAN API) are publishing free tools and knowledge graphs. The "free baseline" keeps rising. — [USC ISI](https://www.isi.edu/news/80189/ai-is-powering-the-search-for-americas-critical-minerals/); [EIS plugin](https://github.com/GispoCoding/eis_qgis_plugin); [GSQ](https://business.qld.gov.au/industries/mining-energy-water/resources/minerals-coal/online-services/gsq-open-data-portal)

### Inferences
Opportunities are ranked by fit and defensibility; all are inferences from the findings above.
1. **Open-data ingestion and normalisation ("area pack" builder).** Given a polygon, pull GA GADDS grids, GSQ CKAN packages, WAMEX report metadata, USGS ScienceBase releases, GTK Hakku, MRDS/USMIN/Mindat points and Sentinel/ASTER scenes. Reproject, convert to Cloud-Optimised GeoTIFF/Zarr/GeoParquet, and record source, licence and hash. This reuses the repo's adapter/normaliser and source-record discipline directly. Risk: governments and Evo may close the gap. Moat: breadth of adapters, provenance and QC.
2. **Web 3D viewer (drillholes, grids, voxels, surfaces) reading proprietary and open formats without a licence.** ERS/GRD/GDB readers are the wedge. The evidence is that conversion is licence-gated. The WebGPU/three.js stack and the existing trajectory (desurvey) math are direct reuse. Integrate with OMF and Evo's APIs rather than fight them.
3. **Legacy report mining with provenance.** Extract collars, assays, intercepts and geophysics specs from WAMEX/GSQ/MRT/OGS PDFs into tables. Every value is linked to its page, and a reviewer approves it, because of the about-70% accuracy on image records. Sell as a data product per region (e.g. "all open-file gold intercepts in the Yilgarn"). Watch for report-specific copyright and terms beyond the CC BY metadata.
4. **MPM with honest uncertainty.** Use EIS Toolkit/sklearn in a Python worker. Run ensembles across workflows and negative-sample schemes. Show variance and entropy maps and data-coverage masks. Output "relative ranking with uncertainty", never "targets". This fits the repo's honesty rule.
5. **Scenario economics (cut-off, grade-tonnage, NPV) linked to block models.** This is lower priority for discovery-stage gold/REE and overlaps with Micromine/Datamine/Deswik and Evo BlockSync. Better as a lightweight "what-if" on a Competent Person's published resource than as an estimation tool. It mirrors the repo's existing what-if/apply/undo pattern.

Limits and risks:
- Liability and positioning: market the tool as decision support for qualified professionals. Public statements need a Competent Person (JORC/NI 43-101).
- Ground truth: MPM outputs are only as good as known-deposit labels. REE deposits are few, so expect high uncertainty.
- Data rights: per-layer licences (Not Specified, Basic, restricted EnMAP). Company report copyright.
- Commercial: a small exploration-software TAM. Incumbents are consolidating. Free government tools raise the baseline. Credible revenue likely needs data products or services, or an Evo/QGIS integration, not seat licences alone.
- Technical: the core OSS stack is Python, so a server-side compute component is needed. The repo's "packages fetch nothing" design means ingestion lives in the host app or service.

### Gaps
- No interviews or survey data on willingness to pay among juniors.
- No evidence retrieved on how well existing web viewers (e.g. Seequent Central/Evo viewers, Geoscience ANALYST free viewer, MX Deposit) serve juniors. Background, unverified: Geoscience ANALYST (Mira Geoscience) has a free viewer tier, and MX Deposit is Seequent's cloud drillhole data capture tool.
- NI 43-101 (Canada) Qualified Person requirements were not retrieved this session.
