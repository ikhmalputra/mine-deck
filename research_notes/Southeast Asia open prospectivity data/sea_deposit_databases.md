# Open databases of gold and REE deposits in Southeast Asia (training labels)

Research date: 2026-12-07. About 14 web calls plus one local download. Several sources (sciencebase.gov, data.go.th, mdpi.com, nature.com) returned HTTP 403 or a Cloudflare challenge to my fetch tool, so those items rest on search snippets or catalog mirrors and are marked "unverified".

## 1. USGS Indo-Pacific GIS compilation (doi:10.5066/P13YRCDU)

### Takeaway
The 2024 USGS geodatabase covers only 19 countries. Of the ASEAN set it includes Brunei, Burma (Myanmar), Malaysia, Philippines, Singapore, Timor-Leste, Vietnam and Papua New Guinea. It leaves out Indonesia, Thailand, Laos and Cambodia. Its layers are industry facilities and exploration sites, not a deposit-type database. I could not read layer names or record counts, because ScienceBase blocked me.

### Cited Findings
- Countries (19): Bangladesh, Bhutan, Brunei, Burma, Fiji, Malaysia, Mongolia, Nauru, New Caledonia, New Zealand, Papua New Guinea, Philippines, Singapore, Solomon Islands, South Korea, Sri Lanka, Taiwan, Timor-Leste, Vietnam — [USGS data page](https://www.usgs.gov/data/compilation-geospatial-data-gis-mineral-industries-select-countries-indo-pacific); same list at [data.gov](https://catalog.data.gov/dataset/compilation-of-geospatial-data-gis-for-the-mineral-industries-of-select-countries-in-the-i)
- Seven feature classes: production and processing facilities; exploration sites; facilities under development; undiscovered Cu tracts; coal occurrence areas; hydrocarbon resources by province; cumulative production by province group — [USGS data page](https://www.usgs.gov/data/compilation-geospatial-data-gis-mineral-industries-select-countries-indo-pacific)
- Format: Esri geodatabase. Licence: CC0 1.0. Released 2024-03-25 (data.gov shows "last updated" 2024-10-16). The companion GeoPDF map is OFR 2024-1066 ([pubs.usgs.gov](https://pubs.usgs.gov/publication/ofr20241066)). Source: [USGS data page](https://www.usgs.gov/data/compilation-geospatial-data-gis-mineral-industries-select-countries-indo-pacific)
- Download: https://doi.org/10.5066/P13YRCDU. Metadata XML: https://data.usgs.gov/datacatalog/metadata/USGS.65caa1aed34ef4b119cb3427.xml (both returned 403 to my fetch tool, so the file list is unverified) — [data.gov](https://catalog.data.gov/dataset/compilation-of-geospatial-data-gis-for-the-mineral-industries-of-select-countries-in-the-i)
- Malaysia is in this set, so it covers Peninsular Malaysia (same source).

### Inferences
- Indonesia, Thailand, Laos and Cambodia must come from other sources (MRDS, national data).
- Exploration-site records probably carry commodity but not deposit-type. This is unverified.

### Gaps
- Per-layer record counts, attribute fields, and location accuracy: not retrievable. Open the geodatabase in QGIS to count them.
- Whether the facilities layer separates gold, and what share of records are gold: unknown.

## 2. USGS MRDS and Mineral Facilities of Asia and the Pacific (OFR 2010-1254)

### Takeaway
MRDS is public, directly downloadable, and gives about 300 gold records in SE Asia and PNG. Most have no deposit-type or model field, so it works for presence labels only. OFR 2010-1254 is a small (over 1,500 records, Asia-wide) facilities list, mostly operating plants and mines.

### Cited Findings
- MRDS CSV: https://mrdata.usgs.gov/mrds/mrds-csv.zip, 25.8 MB, last modified 2022-08-23. I downloaded and counted it myself (see Inferences). USGS stopped systematic updates in 2011; non-US coverage is incomplete — [USGS MRDS service description](https://energy.usgs.gov/arcgis/rest/services/Hosted/Mineral_Resource_Data_System/FeatureServer/layers)
- MRDS licence: listings disagree (public domain, no restrictions, or "acknowledge"). USGS data are US-government works, so commercial use is very likely fine, but confirm on the download page — [NETL listing](https://edx.netl.doe.gov/dataset/usgs-mineral-resources-mineral-resources-data-system-map)
- OFR 2010-1254: shapefiles in asia_shape.zip, plus Excel and PDF tables. Over 1,500 facility records, built from the USGS Minerals Yearbook. Download page https://pubs.usgs.gov/of/2010/1254 and README https://pubs.usgs.gov/of/2010/1254/ASIA_DD/README.txt (README reachable, HTTP 200). README gives no licence beyond a liability disclaimer — [USGS](https://pubs.usgs.gov/of/2010/1254/ASIA_DD/README.txt); [summary](https://www.usgs.gov/publications/mineral-facilities-asia-and-pacific)
- The Table 1 PDF title says 2007 data, but the metadata cites the 2008 Yearbook — [USGS](https://pubs.usgs.gov/of/2010/1254)

### Inferences
My own count from the downloaded mrds.csv (country field; commodity fields 1-3 containing "gold"; all "dev_stat" values):
- Gold records by country: Philippines 113, Papua New Guinea 65, Laos 56, Indonesia 25, Thailand 19, Burma 12, Cambodia 9, Malaysia 5, Vietnam 2. About 306 in all; about 241 excluding PNG.
- Total MRDS records (all commodities): Philippines 359, Thailand 253, Laos 244, Malaysia 111, Indonesia 107, Burma 92, PNG 82, Cambodia 52, Vietnam 33.
- Philippines gold by status: 43 producer, 30 past producer, 30 prospect, 7 occurrence, 3 plant. Laos gold: 45 of 56 are "occurrence".
- REE (rare earth, monazite, xenotime in commodity fields): only Philippines 4, Malaysia 2, Thailand 1. MRDS is useless for REE in SE Asia.
- Rows in the 5-country sample I inspected had empty dep_type and model fields (unchecked for all rows). Treat as presence-only labels. Coordinates are decimal degrees with no accuracy field.
- Indonesia, 25 gold records, is badly under-covered compared with the real number of districts.

### Gaps
- Fill rate of dep_type, model, and score fields across all gold rows: not checked.
- OFR 2010-1254 gold count: not extracted.

## 3. National sources

### Takeaway
No ASEAN country offers a clean, open, deposit-type-labelled gold point dataset I could confirm. Thailand has the best open portal (DMR). Indonesia and the Philippines publish mostly maps and PDFs, or release data on request. Vietnam, Laos, Cambodia, Myanmar and Brunei: I found nothing open.

### Cited Findings
- Thailand: DMR portal https://data.dmr.go.th has datasets for mineral occurrence points ("จุดพบแร่"), mineral potential areas 1:250,000 and geochemical surveys, with an ArcGIS REST service and download URLs. Several are tagged Creative Commons Attribution. Also on data.go.th: https://data.go.th/en/dataset/gdpublish-minocc and https://data.go.th/en/dataset/gdpublish-minepotential (both 403 to me). Record counts, commodity split, and fields: not seen — [search listing](https://data.dmr.go.th/en/dataset/minepotential); GIS portal gis.dmr.go.th/DMR-GIS/
- Indonesia: ESDM One Map holds geological potential layers (mineral, coal, geothermal) and is integrated with Minerba One Map (MOMI). MODI is a company and licence database. Badan Geologi publishes resource data mainly as PDF reports — [ESDM](https://esdm.go.id/en/media-center/news-archives/esdm-one-map-indonesia-wujud-sistem-data-yang-terintegrasi); MOMI portal https://momi.minerba.esdm.go.id. I did not confirm any downloadable gold occurrence layer.
- Philippines: MGB has released shapefiles (mineral resources of Palawan and Cebu, Aug 2023; national geologic map, Oct 2023) through the Freedom of Information portal, request by request — [FOI portal](https://www.foi.gov.ph/agencies/mgb/?page=6). No open geoportal found. Major gold districts appear in Garwin et al. 2005 (figure only) — [planetGOLD report](https://www.planetgold.org/sites/default/files/planetGOLD%20-%20PH%20Technical%20Report%20-%20FINAL_0.pdf)
- Vietnam, Laos, Cambodia, Myanmar (DGSE), Brunei: no open source found in my searches. Only Vietnam and Laos appear in USGS or MRDS (Vietnam in 2024 GDB; Laos in MRDS only).

### Inferences
- The Philippines FOI route could give the best national gold layer, but it needs a request and the licence is unknown.
- Thailand DMR occurrence points are the highest-value thing to test next, because the portal is open and tagged CC.

### Gaps
- Direct URLs and counts for Badan Geologi, MGB, VIGMR, DGSE, Cambodia (MME), Laos (DGM), Brunei: not found. Needs Indonesian, Thai, and Vietnamese-language searching and manual portal inspection.

## 4. Regional and global compilations

### Takeaway
AMDIS exists but I could not confirm any downloadable occurrences. Mindat is not safely open for commercial use. The two global mine-polygon datasets show where mines are, not deposit type, so they can only help with placer and artisanal gold targets.

### Cited Findings
- AMDIS: launched Nov 2013 at the 4th ASEAN Ministerial Meeting on Minerals, built by the Geological Survey of Japan on CCOP geospatial tools, portal https://geohazards-info.gsj.jp/amdis. Contains data on mineral resources, trade, regulation and company profiles. A Philippines mineral ore occurrence WMS layer appears in a Japanese presentation. The abstract notes many data gaps — [AGU abstract](https://ui.adsabs.harvard.edu/abs/2014AGUFMPA31A4054O); [GSJ portal](https://geohazards-info.gsj.jp/amdis). A separate site, ASEAN Minerals Information System (https://amis.asean.org), has a similar name.
- A 2022 ASEAN document lists mineral occurrences as a pre-competitive dataset to be shared (a planning table, not confirmation) — [DMR Thailand PDF](https://www.dmr.go.th/wp-content/uploads/2024/08/Strengthening-ASEAN-Cooperation-in-Minerals-2022.pdf)
- Mindat: its copyright page says it is working toward a CC share-alike licence for core data, and that Mindat cannot itself use the data commercially without clearing it with contributors. API licence terms not found. Locality coordinates are included in the API — [Mindat copyright page](https://app1.fnc.mindat.org/copyrights.php); mindat.org/a/terms returned 403.
- Maus et al. 2022, global mining polygons v2: 44,929 polygons, 101,583 km2, from Sentinel-2 2019, accuracy 88.3 percent. DOI 10.1594/PANGAEA.942325. Licence CC BY-SA 4.0, which allows commercial use with attribution and share-alike (confirm on the PANGAEA page). Paper: Sci Data 9, doi:10.1038/s41597-022-01547-4 — [IIASA](https://pure.iiasa.ac.at/18508); [PANGAEA v1](https://doi.pangaea.de/10.1594/PANGAEA.910894)
- Tang and Werner 2023, Commun Earth Environ, doi:10.1038/s43247-023-00805-6. Manually digitised, about 74,548 polygons, about 66,000 km2. The download page is listed at the EU Africa Knowledge Platform. I did not obtain the data repository URL or licence (page blocked) — [Springer](https://link.springer.com/10.1038/s43247-023-00805-6); [EU platform](https://africa-knowledge-platform.ec.europa.eu/dataset/global-mining-footprint)
- A 2026 ESSD paper on mining is listed but I did not open it ([ESSD vol 18](https://essd.copernicus.org/articles/18/6293/2026/)); its relevance is unknown.

### Inferences
- Polygons carry no commodity. Pair with MRDS or USGS points to infer gold or tin placer. This helps artisanal and placer labels only.

### Gaps
- OpenStreetMap mine features (landuse=quarry, man_made=mineshaft, resource=gold): not researched. Licence is ODbL, which has share-alike duties for derived databases.
- CCOP mineral database specifics, SEATEC, S&P Capital IQ (commercial, not examined): no data found.

## 5. REE in SE Asia

### Takeaway
There is no open, coordinate-bearing REE occurrence table for SE Asia that I could find. The best candidate label set is Global Witness satellite-mapped Kachin ion-adsorption sites, but I found no published coordinates.

### Cited Findings
- Myanmar, Kachin: over 2,700 collection pools at almost 300 locations (March 2022 imagery) — [Global Witness via Mongabay](https://news.mongabay.com/2022/08/toxic-rare-earth-mines-fuel-deforestation-rights-abuses-in-myanmar-report-says/)
- Kachin Special Region 1 (Pangwa and Chipwe): over 300 sites by 2023, up more than 40 percent from 2021. Momauk township: 9 sites in 2021, over 40 by end 2023. The page does not say coordinates are published — [Global Witness](https://www.globalwitness.org/en/campaigns/natural-resource-governance/fuelling-the-future-poisoning-the-present-myanmars-rare-earth-boom/)
- Unattributed: nearly 400 sites in Kachin by end 2024; 26 mines in the UWSA enclave (Shan Human Rights Foundation, 2025) — [Mongabay](https://news.mongabay.com/2025/09/satellite-data-show-burst-of-deforestation-in-myanmar-rare-earth-mining-hotspots/); [Al Jazeera](https://www.aljazeera.com/news/2025/8/7/satellite-images-show-surge-in-rare-earth-mining-in-rebel-held-myanmar)
- Deposit types: carbonatite almost only in the Red River Fault Zone, northern Vietnam; ion-adsorption in Myanmar, Vietnam and Thailand; placer monazite and xenotime in Malaysia, Thailand and Indonesia (small production) — [Sanematsu, PACRIM 2015 abstract](https://www.ausimm.com/publications/conference-proceedings/pacrim-2015/rare-earth-element-deposits-and-prospective-areas-in-south-east-asia/)
- Thailand weathered granites 60 to 1,100 ppm REE — [EGU 2012 abstract](https://meetingorganizer.copernicus.org/EGU2012/EGU2012-7418.pdf)
- Laos: resources in Xieng Khouang and Houaphanh, estimated up to 600,000 t in the two provinces (single 2022 study, by Lu Liang et al.) — [DOAJ record](https://doaj.org/article/d06b4dfc9fee4897a3cebb5852a030ce); trade commentary at [Rare Earth Exchanges](https://rareearthexchanges.com/?p=97436)

### Inferences
- Realistic REE label counts: Myanmar ion-adsorption several hundred sites (derived from satellite, needs digitising); Laos, Thailand and Vietnam ion-adsorption roughly single to low double digits each; Vietnam carbonatite and hard-rock about 5 to 10 (Yen Phu, Nam Xe, Dong Pao area); placer monazite a few dozen at best. These are my estimates, not sourced counts.

### Gaps
- No coordinate tables found for any REE deposit in the region. The Springer and MDPI 2025 to 2026 reviews (https://link.springer.com/article/10.1007/s00126-026-01437-4, https://www.mdpi.com/2075-163X/15/11/1160) may contain lists, but I could not open them.
- Whether Global Witness or Sentinel-based work has released the site points: not found. Request from Global Witness or digitise from Sentinel-2.

## 6. Label-count estimate by deposit style (region ex-Peninsular Malaysia)

### Takeaway
Open labelled counts are small and mostly lack deposit type. Counts below are rough estimates from the MRDS tally plus general knowledge, not sourced figures. Treat them as order of magnitude.

### Inferences
- Gold, all styles, presence-only from MRDS: about 240 points (PNG adds 65). Add Thailand DMR occurrences (count unknown) and MGB FOI layers.
- Orogenic: tens (Thailand Chatree is epithermal; Myanmar, Laos Phu Kham-type belts). Epithermal: likely the largest class, tens in Philippines, Indonesia, PNG. Porphyry Cu-Au: the USGS SE Asia porphyry assessment lists 23 deposits with identified resources of 84 Mt Cu and 6,000 t Au ([USGS search summary](https://pubs.usgs.gov/sir/2010/5090/d/index.html)). Skarn: single digits to low tens (Phu Kham, Thailand Khao Sai). Carlin-like: near zero in SE Asia (a USGS set of 123 global sediment-hosted gold deposits exists, SE Asian share not checked). Placer gold: derive from Maus and Tang polygons plus MRDS; no deposit labels.
- Deposit-type assignment would need expert classification of each MRDS point. This is the main cost.

### Gaps
- No per-style counts could be sourced. Next step: open the USGS GDB and the Thai DMR layers, then classify manually.
