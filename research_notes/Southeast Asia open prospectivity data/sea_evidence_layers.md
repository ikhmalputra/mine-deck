# Southeast Asia open evidence layers for gold and REE prospectivity

Testing method: URL status and file sizes tested with curl on 2026-12-07 (marked TESTED). Items from search snippets only are marked UNTESTED. The GSJ and JAXA servers returned maintenance pages during testing, so their data could not be checked.

## Geology (regional maps, vector, downloadable)

### Takeaway
The best regional geology is the CCOP/GSJ 1:2M digital map (G-2, 2nd ed. 2004), but I found only a WMS (down for maintenance when tested) and a CD-ROM, not a confirmed download. The USGS OFR 97-470-F shapefiles (generalised, 1999) are the only regional vector geology I could confirm as a free download route. Indonesian and Philippine 1:250k sheets have no verified bulk download or WMS.

### Cited Findings
- CCOP/GSJ "Digital Geologic Map of East and Southeast Asia 1:2,000,000" is Digital Geoscience Map G-2; a 1997 CD-ROM edition and a 2004 second edition exist. No shapefile or GeoPackage download was found. — [GSJ GEOLIS / catalogue search](https://ci.nii.ac.jp/ncid/BA68134895)
- GSJ serves it as WMS 1.1.1: endpoint `https://gbank.gsj.jp/ows/GSJ_CCOP_Combined_Bedrock_and_Superficial_Geology_and_Age/wms?`, layer `EASIA_CCOP_2M_Combined_BLT_SLT_BA`, bbox W92.19 E155.96 S-11.66 N47.61, revised 2013-09-09, publisher CCOP, no licence stated. Image only (not vector). — [BGS-hosted metadata record](https://hosted-metadata.bgs.ac.uk/geonetwork/srv/api/records/60022dd4-dbc6-4837-a371-a0339c59fcee)
- TESTED 2026-12-07: GetCapabilities on that endpoint returned HTTP 200 with a Japanese maintenance page ("part of the geological information database services are suspended"), not XML. Service is currently down. — [GSJ WMS endpoint](https://gbank.gsj.jp/ows/GSJ_CCOP_Combined_Bedrock_and_Superficial_Geology_and_Age/wms?service=WMS&request=GetCapabilities&version=1.1.1)
- Note the CCOP bbox ends at 92.19E and -11.66S, so it covers Borneo, Sumatra, Java, Sulawesi, Philippines and Indochina (not Myanmar west of 92E). Inference from bbox only.
- USGS OFR 97-470-F (Asia Pacific, 1999, 16 pp.) has a "Generalized Geology of Southeast Asia (geo3bl)" shapefile (contacts with generalised age, source for Plate 2) and a geologic provinces layer (prv3bl) for Brunei, Indonesia, Cambodia, Laos, Malaysia, PNG, Philippines, Singapore, Thailand, Vietnam. Published also as ArcView shapefiles on CD-ROM. — [USGS publication page](https://pubs.usgs.gov/publication/ofr97470F); [ScienceBase item geo3bl](https://sciencebase.gov/catalog/item/60abc823d34ea221ce51e5fd) (ScienceBase returned HTTP 403 to my fetcher; content known only from search snippet); [layer metadata mirror](https://discmaster.textfiles.com/file/6250/USGS%20Maps%20Showing%20Geology,%20Oil%20&%20Gas%20Fields%20of%20Asia%20Pacific.iso/pc/ASPAC/METADATA/SEAST/HTML/GEO_ESE.HTM)
- TESTED: `https://pubs.usgs.gov/publication/ofr97470F` and `https://pubs.usgs.gov/of/1997/ofr-97-470/OF97-470F/` both return HTTP 200 (curl). The map scale is not stated in what I read; it is a small-scale (generalised) product. USGS publications are normally public domain (not confirmed on this page).
- Indonesia: Badan Geologi launched Portal Geologi Indonesia (geologi.esdm.go.id/geolindo) in Jan 2022 and GeoMap Up-Scale in Oct 2024 (60 map themes, 6,569 maps); one source says vector geology can be downloaded. No WMS URL or 1:250k bulk download verified. — [ESDM news, GeoMap Up-Scale](https://esdm.go.id/en/media-center/news-archives/transformasi-layanan-geologi-badan-geologi-hadirkan-aplikasi-geomap-up-scale-dan-perpustakaan-digital); [ESDM news, Portal Geologi](https://esdm.go.id/id/media-center/arsip-berita/percepat-layanan-informasi-kegeologian-menteri-esdm-luncurkan-portal-geologi-indonesia)
- CGMW portal ccgm.org is up (HTTP 200, TESTED), and lists WGM2012 as a product. I did not verify a CGMW "Geological Map of South and East Asia 1:5M" download. — [CCGM](https://ccgm.org/en/?p=667)

### Inferences
- For a commercial app, the realistic regional geology base is USGS geo3bl (public-domain-type, generalised, free) plus the CCOP WMS as a visual/cross-check, with licence confirmation from CCOP/GSJ needed before redistribution.
- Neither source is a substitute for large-scale geology in Sabah/Sarawak or the Central Belt; both are about 1:2M to 1:5M or coarser.

### Gaps
- No verified download for CCOP 1:2M vectors, CGMW 1:5M, GLiM (not searched), OneGeology per-country layers for Indonesia/Philippines/Thailand, or Indonesian 1:250k sheets.
- USGS geo3bl exact scale, file size and licence text not confirmed (403 and no direct fetch).

## Structure (faults, sutures, tectonic reconstructions)

### Takeaway
GEM Global Active Faults is open and downloadable, but it is very thin over Borneo and Peninsular Malaysia (single-digit features each) and its SE Asia input is an unreviewed 2017 conference abstract. No digital Metcalfe suture layer was found.

### Cited Findings
- GEM Global Active Faults: GeoJSON (version of record), GeoPackage, KML, Shapefile; licence CC-BY-SA-4.0; attributes include slip rates, dip, accuracy (map scale), activity confidence. Citation Styron & Pagani 2020, Earthquake Spectra 36(1_suppl). The README says the database is not yet "Version 1" complete. — [GEM GitHub](https://github.com/GEMScienceTools/gem-global-active-faults)
- The README lists Chan et al. (2017) AGU abstract as the only Southeast Asia constituent dataset, and the page excludes the Malay Archipelago from the "most deforming continental regions" statement. — [GEM GitHub](https://github.com/GEMScienceTools/gem-global-active-faults); [GEM database page](https://globalquakemodel.org/product/active-faults-database)
- TESTED: file `https://raw.githubusercontent.com/GEMScienceTools/gem-global-active-faults/master/geojson/gem_active_faults_harmonized.geojson` returned HTTP 200, 10.6 MB, 13,696 features. I counted features with any vertex inside rough boxes (my own count, bounding boxes crude): Borneo 8, Sabah+Sarawak 2, Peninsular Malaysia 3, Sumatra 38, Java 9, Sulawesi 26, Philippines 139, Thailand 136. — [raw GeoJSON](https://raw.githubusercontent.com/GEMScienceTools/gem-global-active-faults/master/geojson/gem_active_faults_harmonized.geojson)
- Indonesia's PuSGeN 2017 fault model: 272 fault sources in 2017, 402 in the 2025 update; published as a PDF book and the Irsyam et al. 2020 Earthquake Spectra paper. No shapefile download found. — [Irsyam et al. (ANU portal)](https://researchportalplus.anu.edu.au/en/publications/development-of-the-2017-national-seismic-hazard-maps-of-indonesia/); [PuSGeN 2017 book (UGM host)](https://luk.tsipil.ugm.ac.id/gempa/pdf/Pusgen2017PetaGempaIndonesia.pdf)
- GEM's Continental SE Asia hazard model (Myanmar, Thailand, Vietnam, Laos, Cambodia, Singapore, West Malaysia) is on the OpenQuake hazard site; it does not cover the island arc or Borneo. — [GEM hazard model SEA](https://hazard.openquake.org/gem/models/SEA)
- Metcalfe's terrane and suture definitions (Changning-Menglian, Chiang Mai/Inthanon, Bentong-Raub as Palaeo-Tethys; Jinghong-Nan-Sra Kaeo as back-arc) exist only as paper figures; no GIS download found. — [Metcalfe, Sundaland tectonic framework (Macquarie)](https://researchers.mq.edu.au/en/publications/tectonic-framework-and-phanerozoic-evolution-of-sundaland/)
- EarthByte GPlates sample data directory is reachable (HTTP 200, TESTED). Contents not inspected, so no Hall SE Asia reconstruction file is confirmed. — [EarthByte](https://www.earthbyte.org/webdav/ftp/earthbyte/GPlates/SampleData/)

### Inferences
- Active faults are weak evidence for Borneo and the Central Belt. Gold structure needs terrane/suture lines digitised by hand from Metcalfe/Hall figures, or lineaments from DEM.
- CC-BY-SA is share-alike: derived data layers distributed in the app may need to be released under the same licence. Needs legal review for a commercial app.

### Gaps
- No digital terrane/suture layer, no Hall reconstruction data, no PuSGeN shapefile. GEM `accuracy` field distribution over SE Asia not analysed.

## Geophysics (magnetics, gravity)

### Takeaway
EMAG2v3 is downloadable and free of copyright, but I could not confirm the claimed Malay Peninsula/Borneo nodata gaps from documentation; NOAA only notes that gaps are filled with MF7 in the KMZ. Gap-free options (MF7, LCS-1, WDMAM) are coarse. WGM2012 gravity has an upstream DTU10 commercial-use caveat.

### Cited Findings
- EMAG2v3: 2 arc-min grid, 4 km upward-continued and sea-level versions, dated 2017-05-30; not subject to copyright in the US; data wavelengths >300 km replaced by MF7. Files under `https://www.ngdc.noaa.gov/geomag/data/EMAG2/EMAG2_V3_20170530/`. — [NOAA NCEI metadata](https://www.ncei.noaa.gov/access/metadata/landing-page/bin/iso?id=gov.noaa.ngdc.mgg.geophysical_models:EMAG2_V3)
- TESTED: `EMAG2_V3_20170530_UpCont.tif` HTTP 200, 239.6 MB; `EMAG2_V3_20170530.zip` HTTP 200, 1.17 GB; `EMAG2_V3_20170530_UpCont_MF7fill.kmz` is the gap-filled KMZ (listed, not tested). The Code_map PNG in the same folder shows source grid per cell and is the way to see actual gaps over Borneo/Malay Peninsula. — [EMAG2 folder](https://www.ngdc.noaa.gov/geomag/data/EMAG2/EMAG2_V3_20170530/)
- WDMAM 2.0: 3 arc-min grid at 5 km altitude, from wdmam.org, licence CC BY-NC 4.0 (non-commercial). GMT lists WDMAM 2.2 (Choi et al. 2025) as a newer release. — [DataCite WDMAM 2.0](https://commons.datacite.org/doi.org/10.18715/wdmam.2.0); [GMT remote datasets](https://www.generic-mapping-tools.org/remote-datasets/earth-wdmam.html)
- LCS-1: Swarm/CHAMP lithospheric model, spherical harmonic degrees 16-185 (MF7 was 16-133), distributed from DTU Space; coherency with Australian aeromagnetics above 0.55 to wavelengths of at least 250 km. Licence not found; Swarm lithospheric products fall under ESA data policy. — [LCS-1 paper (DTU Orbit)](https://orbit.dtu.dk/en/publications/lcs-1-a-high-resolution-global-model-of-the-lithospheric-magnetic/); [ESA Swarm lithosphere](https://earth.esa.int/eogateway/catalog/swarm-lithosphere)
- WGM2012: 2 arc-min Bouguer, isostatic and free-air grids from BGI/CGMW, derived from EGM2008 and DTU10. DTU10's copyright note says commercial use requires contacting DTU Space. WGM2012 licence text not found. — [CCGM WGM2012](https://ccgm.org/en/?p=667); [DTU10 copyright](https://ftp.space.dtu.dk/pub/DTU10/copyright_DTU10.pdf)
- ICGEM tom_longtime page reachable (HTTP 200, TESTED); licence for XGM2019e/GGMplus not checked. — [ICGEM](https://icgem.gfz-potsdam.de/tom_longtime)
- BGI domain did not respond (curl no response, TESTED); WGM2012 download URL unverified.

### Inferences
- Use EMAG2v3 with its code map to mask unsupported cells, then fall back to LCS-1/MF7 for long-wavelength context only. At >250-300 km wavelengths it cannot resolve deposit-scale features.
- WDMAM is CC BY-NC, so avoid it in a commercial app unless licensed.

### Gaps
- Actual EMAG2 nodata footprint over Borneo/Central Belt not measured (prior research says gaps exist over Central Belt; I did not rerun it).
- No open airborne magnetics/radiometrics for Indonesia, Philippines or Thailand found.
- LCS-1, XGM2019e, GGMplus, WGM2012 licence texts not retrieved.

## Geochemistry

### Takeaway
Thailand DMR is the only open regional geochemistry source I found. Sample coordinates and field data are open by province; analytical element tables were not confirmed. Nothing found for Borneo or Indonesia.

### Cited Findings
- DMR open-data portal has "geochempoint" CSVs by province (Tak, Lopburi) with stream attributes, plus a survey-area index shapefile. — [DMR geochempoint](https://data.dmr.go.th/en/dataset/geochempoint); [DMR survey index](https://data.dmr.go.th/en/dataset/indexgeochemsurvey)
- Thailand mineral occurrence points mirrored at data.go.th. — [data.go.th minocc](https://data.go.th/en/dataset/gdpublish-minocc)
- A 2023 study used 5,376 DMR stream sediment samples in eastern Thailand; public availability of that table is unknown. — [Yaisamut et al. 2023, Minerals](https://www.mdpi.com/2075-163X/13/10/1297)

### Inferences
- Geochemistry will be a Thailand-only layer. For other countries, rely on proxies (geology, structure, regolith).

### Gaps
- Not searched or not found: IUGS/Global Geochemical Baselines coverage of SE Asia, EarthChem/GEOROC sample density, Indonesian or Philippine regional geochemistry, licence of the DMR data.

## Surface (DEM, land cover, SAR, rainfall, soil, regolith)

### Takeaway
All main surface layers are freely available, and most are usable commercially with attribution. Watch two items: the JAXA terms (notification versus free-use wording differs between pages) and Copernicus DEM, which has its own licence.

### Cited Findings
- Copernicus GLO-30: free worldwide licence (exceptions Armenia, Azerbaijan), DLR/Airbus copyright; available in GEE as `COPERNICUS/DEM/GLO30`. Planetary Computer collection `cop-dem-glo-30` returns HTTP 200 (TESTED) with licence field "proprietary". — [GEE catalog](https://developers.google.com/earth-engine/datasets/catalog/COPERNICUS_DEM_GLO30); [Planetary Computer STAC](https://planetarycomputer.microsoft.com/api/stac/v1/collections/cop-dem-glo-30)
- ALOS AW3D30 (v4.1 in GEE `JAXA/ALOS/AW3D30/V4_1`): GEE says free of charge under JAXA terms of use. A search snippet says commercial and non-commercial use are free; registration needed for direct download. Planetary Computer `alos-dem` license field is "proprietary" (TESTED). I could not read the JAXA terms page (maintenance). — [GEE AW3D30](https://developers.google.com/earth-engine/datasets/catalog/JAXA_ALOS_AW3D30_V4_1); [JAXA terms (UNTESTED, site down)](https://www.eorc.jaxa.jp/ALOS/en/aw3d30/terms.htm); [Planetary Computer alos-dem](https://planetarycomputer.microsoft.com/api/stac/v1/collections/alos-dem)
- ALOS PALSAR yearly Forest/Non-Forest (GEE `JAXA/ALOS/PALSAR/YEARLY/FNF4`, 2017-2021; Planetary Computer `alos-fnf-mosaic`, 2015-2020, licence "proprietary"). GEE terms: JAXA keeps ownership, credit required, no guarantee. — [GEE PALSAR FNF4](https://developers.google.com/earth-engine/datasets/catalog/JAXA_ALOS_PALSAR_YEARLY_FNF4); [Planetary Computer alos-fnf-mosaic](https://planetarycomputer.microsoft.com/api/stac/v1/collections/alos-fnf-mosaic)
- JAXA general Research Data policy: commercial use free but requires advance notice to JAXA; credit required; redistribution allowed with credit. This page does not name AW3D30 or PALSAR, so applicability is unconfirmed. — [JAXA data policy](https://earth.jaxa.jp/en/data/policy/)
- ESA WorldCover (2020-2021): CC-BY-4.0, in GEE `ESA/WorldCover/v200` and Planetary Computer `esa-worldcover` (TESTED, licence CC-BY-4.0). — [GEE WorldCover](https://developers.google.com/earth-engine/datasets/catalog/ESA_WorldCover_v200); [Planetary Computer](https://planetarycomputer.microsoft.com/api/stac/v1/collections/esa-worldcover)
- CHIRPS: GEE says public domain (copyright waived); CHIRPS v3 now available, DOI 10.15780/G2JQ0P. The CHC states a copyright waiver; inputs ERA5/IMERG carry their own terms (not checked). TESTED: `https://data.chc.ucsb.edu/products/CHIRPS/v3.0/` HTTP 200; the old `CHIRPS-2.0/global_monthly/tifs/` path returned 404. — [GEE CHIRPS](https://developers.google.com/earth-engine/datasets/catalog/UCSB-CHG_CHIRPS_DAILY); [CHC CHIRPS](https://chc.ucsb.edu/node/497)
- SoilGrids: files at `https://files.isric.org/soilgrids/latest/data/` (TESTED, HTTP 200; folders bdod, cec, cfvo, clay, nitrogen, ocd, ocs, phh2o, sand, silt, soc, wrb). Licence not retrieved (I recall CC BY 4.0; UNVERIFIED). — [ISRIC files](https://files.isric.org/soilgrids/latest/data/)
- Pelletier et al. 2016 global soil/regolith/sediment thickness: 30 arc-sec (~1 km), six GeoTIFFs, DOI 10.3334/ORNLDAAC/1304, openly shared; authors call regolith layer experimental with high uncertainty; ORNL DAAC download may require login. — [ORNL DAAC 1304](https://daac.ornl.gov/SOILS/guides/Global_Soil_Regolith_Sediment)
- JAXA EORC pages (FNF, dataset list, AW3D30 terms) returned a maintenance notice when tested. — [JAXA EORC FNF](https://www.eorc.jaxa.jp/ALOS/en/dataset/fnf_e.htm)

### Inferences
- Optical (Sentinel-2/ASTER) is limited by cloud and canopy in Borneo; SAR (PALSAR) and DEM derivatives are the usable surface layers there.
- Regolith thickness at 1 km is too coarse and flagged experimental; use only as a weak weathering proxy for REE (laterite) work.

### Gaps
- Not checked: Sentinel-2/ASTER licences, GPM IMERG terms, SoilGrids licence text, AW3D30 redistribution rule, ALOS-2 PALSAR mosaic terms for commercial redistribution.

## Google Earth Engine and Planetary Computer for a commercial app

### Takeaway
Planetary Computer serves Copernicus DEM, AW3D30, PALSAR FNF and WorldCover, but its STAC lists three of them as "proprietary", so data licences (not the platform) govern use. GEE commercial use needs a paid Earth Engine plan; I did not verify its terms in this session.

### Cited Findings
- Planetary Computer STAC licence field (TESTED 2026-12-07): cop-dem-glo-30 proprietary; alos-fnf-mosaic proprietary; alos-dem proprietary; esa-worldcover CC-BY-4.0. — [Planetary Computer STAC](https://planetarycomputer.microsoft.com/api/stac/v1/collections/cop-dem-glo-30)
- GEE catalog pages show each dataset's own terms (Copernicus free licence, JAXA terms, CC-BY-4.0, CHIRPS public domain). — [GEE catalog](https://developers.google.com/earth-engine/datasets/catalog/COPERNICUS_DEM_GLO30)

### Inferences
- Treat platform access and data licence separately: pull from the original provider where redistribution of derived tiles is planned.

### Gaps
- GEE commercial terms and Planetary Computer terms of use not fetched. Not legal advice.

## Verdict table

| Layer | Download URL | Resolution/scale | SE Asia gaps | Licence (commercial?) | Verdict |
|---|---|---|---|---|---|
| CCOP/GSJ geology | WMS `gbank.gsj.jp/ows/GSJ_CCOP_Combined_Bedrock_and_Superficial_Geology_and_Age/wms` (down when tested) | 1:2M | Bbox E92.19 to 155.96; no vector download | None stated; ask CCOP/GSJ | Use as visual base if service returns; clear licence |
| USGS OFR 97-470-F geo3bl | `pubs.usgs.gov/publication/ofr97470F` (200) | Generalised, small scale | Whole region, very coarse | Likely US public domain (unconfirmed) | Use for regional lithology/age |
| GEM active faults | raw GeoJSON above (10.6 MB, tested) | Mixed; `accuracy` field | Borneo ~8, Sabah+Sarawak ~2, Pen. Malaysia ~3 features | CC-BY-SA-4.0, share-alike | Use, but weak here; check SA impact |
| PuSGeN faults | PDF only | n/a | Indonesia only | Unknown | Skip unless shapefile obtained |
| EMAG2v3 | `ngdc.noaa.gov/geomag/data/EMAG2/EMAG2_V3_20170530/` (tested) | 2 arc-min | Gaps filled by MF7; footprint not measured | No US copyright | Use with code-map mask |
| WDMAM 2.0/2.2 | wdmam.org (untested) | 3 arc-min | Gap-free but coarse | CC BY-NC 4.0 | Avoid for commercial |
| LCS-1 / MF7 | spacecenter.dk LCS-1 folder (untested) | >250 km wavelength | Gap-free | Not found | Context only |
| WGM2012 | BGI (no response) | 2 arc-min | Global | Not found; DTU10 caveat | Hold until licence cleared |
| DMR Thailand geochem | data.dmr.go.th (tested via search) | Points | Thailand only | Not checked | Use for Thailand |
| Copernicus GLO-30 | GEE / PC / Copernicus | 30 m | None | Free licence, attribution | Use |
| AW3D30 | JAXA (down) / GEE / PC | 30 m | None | Free, JAXA terms | Use; read terms |
| PALSAR FNF / mosaic | GEE / PC | ~25 m | None | JAXA terms | Use for canopy mask; credit |
| ESA WorldCover | GEE / PC | 10 m | None | CC-BY-4.0 | Use |
| CHIRPS v3 | `data.chc.ucsb.edu/products/CHIRPS/v3.0/` (tested) | ~5 km | None | Public-domain waiver | Use |
| SoilGrids | `files.isric.org/soilgrids/latest/data/` (tested) | 250 m | None | Not verified | Use after licence check |
| Pelletier regolith | ORNL DAAC 1304 | 1 km | None | Open | Weak proxy only |
