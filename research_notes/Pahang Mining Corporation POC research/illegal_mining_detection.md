# Illegal Mining Detection in Tropical Forest from Satellite (and Drone) Data, for a Pahang, Malaysia Demo and Product

Research date: 6 Dec 2026. Method: about 22 web searches and fetches. The session's network blocked direct page fetches from earthgenome.org, thestar.com.my, nst.com.my, wur.nl and ncbi.nlm.nih.gov. For those, facts come from search-result summaries of the pages, not from reading the full text, and are marked "(search summary)". The only primary page read in full was the GitHub README of Earth Genome's `mining-detector`. The earlier note `Malaysia jungle discovery and mining app/drone_airborne_under_canopy.md` already covers drone LiDAR/magnetics, NISAR launch and data-release dates, and PALSAR-2 structural mapping. This note does not repeat them except where they bear on illegal-mining monitoring.

---

## 1. Data sources: Sentinel-2, Sentinel-1, NISAR, ALOS-2, Planet NICFI, Landsat, commercial high-res (availability, revisit, cloud, cost)

### Takeaway
The free backbone for a Pahang watch product is **Sentinel-1 C-band SAR** (sees through cloud; two satellites, 1C and 1D, back to a 6-day revisit since mid-2026) plus **Sentinel-2** optical (10 m, best for recognising what a mine looks like, but often cloud-blocked in Southeast Asia). Add **NISAR/ALOS-2 L-band** as a second, slower radar layer. The free **Planet NICFI tropical basemaps are no longer a dependable free source**: the contract ended January 2025, and a vendor reports the next phase was cancelled in September 2025. Planet now sells the same product as the paid "Tropical Forest Observatory". Very-high-resolution tasking, such as SkySat at roughly $12–40/km², is for confirming specific alerts, not for wall-to-wall monitoring.

### Cited Findings
**Sentinel-1 (C-band SAR)**
- Sentinel-1D launched November 2025, and its data opened to users on **17 April 2026** — [Copernicus Data Space: Sentinel-1D user data opening](https://dataspace.copernicus.eu/node/3210); [ESA Sentinel Online](https://sentinels.copernicus.eu/-/sentinel-1d-user-data-opening-from-17-april-2026); [ASF notice](https://asf.alaska.edu/notices/sentinel-1d-data-are-available-for-download-at-asf-daac/)
- Sentinel-1C was manoeuvred in June 2026 to give a 6-day revisit with 1D. ESA confirmed it reached target position on **24 June 2026**, and **Sentinel-1A ended operations 29–30 June 2026**. **Sentinel-1C and 1D are now "fully operational"** — [CDSE: S1C/D final orbital configuration](https://dataspace.copernicus.eu/node/4010); [CDSE: Sentinel-1A end of operations](https://dataspace.copernicus.eu/node/4026); [ESA: Time to say goodbye to Sentinel-1A](https://www.esa.int/Applications/Observing_the_Earth/Copernicus/Sentinel-1/Time_to_say_goodbye_to_Sentinel-1A); [EC DEFIS, 30 Jun 2026](https://defence-industry-space.ec.europa.eu/sentinel-1a-concludes-its-mission-leaving-lasting-legacy-copernicus-2026-06-30_en)
- Two-satellite constellation revisit: **6 days at the equator** — [ESA Sentinel-1 facts and figures](https://www.esa.int/Our_Activities/Observing_the_Earth/Copernicus/Sentinel-1/Facts_and_figures). The new orbit shifts acquisition timing by one day relative to the old 1A/1B pattern — [NASA Earthdata alert](https://www.earthdata.nasa.gov/data/alerts-outages/sentinel-1d-data-available-download-asf-daac)
- Over the tropics Sentinel-1 gives observations "every 6–12 days at 10 m" (RADD documentation, written before 1D) — [WUR RADD page](https://www.wur.nl/en/research/products-services/radd-forest-disturbance-alert) (search summary)
- Caveat from Ghana: about **25% of Sentinel-1 scenes from 2015–2019 were unusable** because of atmospheric effects from intense rainfall, mostly at the start and end of the rainy season (March and October). Monsoon rain cells can therefore degrade C-band too — [search summary of a 2020 Ghana SAR study, Würzburg OPUS, Remote Sensing 12:911](https://opus.bibliothek.uni-wuerzburg.de/files/20320/remotesensing-12-00911.pdf)

**Sentinel-2 and the cloud problem**
- Flores-Anderson et al., *Scientific Data* (Aug 2023), mapped cloud-free Landsat 7/8 + Sentinel-2 observations per pixel per year over the tropics. **Median over tropical forest: about 12 clear observations/year (2017–2018), about 40/year (2019–2021)** once full Sentinel-2 data were available. **Asia and Oceania deforestation fronts had the fewest cloud-free observations and the longest waits between them.** The dataset is downloadable at 30 m — [Flores-Anderson et al. 2023, PMC10444863](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC10444863/) (search summary; fetch blocked)
- "Persistent cloud cover, cloud shadows and haze frequently result in no exploitable images over large areas for weeks or even months" in the tropics — [Simonetti et al. 2021, Data in Brief, pan-tropical Sentinel-2 composites](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC8545689/) (search summary)
- A 2026 study of 281,124 Sentinel-2 scenes (2017–2023) maps pixel-level cloud frequency for **mainland** Southeast Asia (not Peninsular Malaysia) — [Geo-spatial Information Science, doi 10.1080/10095020.2026.2668787](https://www.tandfonline.com/doi/10.1080/10095020.2026.2668787) (search summary)
- Earth Genome's mining model uses **multi-month Sentinel-2 median composites with Google's Cloud Score+ cloud mask**. It warns that its quarterly products are "not directly comparable because of seasonal cloud cover" — [earthrise-media/mining-detector README](https://github.com/earthrise-media/mining-detector)

**L-band: NISAR and ALOS-2 (from the earlier note, unchanged)**
- NISAR launched 30 Jul 2025. Provisional global L-band products became public from 20 Jul 2026, and validated products cover acquisitions after 21 Oct 2026, via ASF DAAC. It has a 12-day repeat — [NASA Earthdata](https://www.earthdata.nasa.gov/data/alerts-outages/nisar-l-band-data-now-publicly-available); [ASF NISAR guide](https://nisar-docs.asf.alaska.edu/availability-overview/)
- JJ-FAST (below) uses ALOS-2 PALSAR-2 ScanSAR at about 50 m — [JAXA JJ-FAST system page](https://www.eorc.jaxa.jp/jjfast/system.html) (search summary)

**Planet NICFI tropical basemaps**
- NICFI's contract with Planet ended **23 January 2025**. PlanetScope Tropical Mosaics stopped being part of the NICFI program on 24 January 2025. NICFI said at the time it was developing a new phase — [NICFI, 28 Jan 2025](https://www.nicfi.no/2025/01/28/nicfi-satellite-data-program-enters-new-phase/); [Planet community notice](https://community.planet.com/tropical-mosaics-85/nicfi-satellite-data-program-prolongs-public-access-to-high-resolution-rainforest-satellite-images-6020)
- Planet imagery was removed from Global Forest Watch on **1 April 2025**, and NICFI imagery was also removed from Collect Earth Online — [GFW blog](https://www.globalforestwatch.org/blog/data-and-tools/planet-imagery-changes-gfw); [CEO](https://www.collect.earth/planet-imagery-via-nicfi-is-no-longer-available-on-ceo/)
- A vendor blog says the Norwegian government **cancelled the procurement for the next phase in September 2025**. It also says Planet launched a paid **Tropical Forest Observatory (TFO)** with "all of the same imagery as the previous Planet NICFI offering", still updated monthly — [Nimbo blog](https://nimbo.earth/stories/end-nicfi-satellite-tropical-forest-monitoring-alternative/) (vendor source, not confirmed by a government notice in this session)
- The Earth Engine NICFI catalog pages list date ranges running to 2026 (Africa to 2026-02-01; one listing to 2026-09-01). That reflects the catalog entry only and does not confirm continued free access — [GEE NICFI Africa catalog](https://developers.google.com/earth-engine/datasets/catalog/projects_planet-nicfi_assets_basemaps_africa); [GEE NICFI Americas](https://developers.google.com/earth-engine/datasets/catalog/projects_planet-nicfi_assets_basemaps_americas)

**Commercial high-res costs**
- Planet SkySat (about 50 cm) self-serve tasking: **Flexible Tasking $12/km², Assured Tasking $40/km²** — [Planet Pulse: Agile EO webinar](https://www.planet.com/pulse/agile-eo-webinar-fast-flexible-tasking/) (post date unclear in snippet)
- SkySat minimum polygon for tasking and archive has historically been **25 km²** — [Apollo Mapping](https://apollomapping.com/blog/an-update-on-skysat-tasking-pricing-and-video-capabilities) (older post); UP42 also cites a 25 km² minimum charge — [UP42 SkySat docs](https://docs.up42.com/data/skysat)
- UK G-Cloud 14 (May 2024) lists SkySat Flexible Tasking at **£27,000/yr (25 km² minimum)** and SkySat Archive at **£29,250/yr** as subscription bundles — [G-Cloud pricing document](https://assets.applytosupply.digitalmarketplace.service.gov.uk/g-cloud-14/documents/93283/624361565153865-pricing-document-2024-05-06-2002.pdf)
- Reseller SkyFi sells Planet SkySat archive per km² with "no contracts or minimums" — [SkyFi Pricing Aug 2025](https://skyfi.com/files/SkyFi_Pricing_August_2025.pdf); [SkyFi Planet Select](https://skyfi.com/en/products/planet-select)

### Inferences
- Since mid-2026 there are two Sentinel-1 satellites again, so Pahang should get a Sentinel-1 image roughly every 6 days per orbit direction (often more often when ascending and descending passes are combined). That is enough for **weekly radar change checks**. This is an inference from ESA's 6-day figure; check Pahang's actual acquisition plan in the CDSE browser.
- Sentinel-2 in Pahang should be treated as **"a clear view a few times per quarter"**, not every 5 days, especially in the Northeast Monsoon (Nov–Mar), when the east coast is cloudiest. Build the optical layer as monthly or quarterly cloud-masked composites. Use Sentinel-1 for timely alerts and Sentinel-2 to confirm and classify. (Monsoon seasonality is general knowledge, not sourced here.)
- For the demo, avoid depending on NICFI. Use Sentinel-2 for visuals and buy a few SkySat or archive scenes over 1–3 known hotspots for the "zoom-in". At $12/km² with a 25 km² minimum, a single confirming tasking is around **$300** (inference from the quoted rates).
- L-band (NISAR 12-day, ALOS-2) is mainly useful as a second opinion under persistent cloud and for spotting canopy-thinning/forest-road precursors. Its alerts are coarser and slower than Sentinel-1 for small pits.

### Gaps
- No Peninsular Malaysia or Pahang-specific count of cloud-free Sentinel-2 scenes per month was found. The Flores-Anderson dataset could be clipped to Pahang to get one; this was not done.
- Whether Planet TFO pricing or terms suit a Malaysian state agency or startup, and whether NICFI's 2015–2024 archive stays freely viewable, is unconfirmed.
- No Maxar/Vantor (WorldView/Legion) small-order archive or tasking price was found.
- NISAR-based forest-disturbance or mining alert products (if any) were not found. The mission's data only became public in mid-2026.

---

## 2. Existing alert systems covering Malaysia: GLAD-L, GLAD-S2, RADD, GFW integrated alerts, JJ-FAST (latency and accuracy)

### Takeaway
The free forest-disturbance alerts that cover Malaysia are **RADD** (Sentinel-1, 10 m, insular Southeast Asia including Malaysia, with low- and high-confidence levels), **GLAD-L** (Landsat), **GFW Integrated Alerts** (which merge the systems available at each location), and **JAXA JJ-FAST** (ALOS-2, about 1.5-month cycle, roughly 1–1.5 ha minimum). None of these is mining-specific. They flag any forest loss, and a product must add a "is this mining?" classification on top. GLAD-S2 coverage of Malaysia is unconfirmed; the validation literature found is from the Amazon.

### Cited Findings
- **RADD**: covers **44 tropical countries across South America, Africa and insular Southeast Asia**. A new alert can trigger from a **single** new Sentinel-1 observation. Alerts are **low confidence when disturbance probability is above 85%**, and **confirmed (high confidence) above 97.5% within at most 90 days** — [WUR RADD page](https://www.wur.nl/en/research/products-services/radd-forest-disturbance-alert) (search summary)
- RADD was first scaled to **Indonesia and Malaysia in 2019** with Satelligence — [GFW blog: RADD radar alerts](https://www.globalforestwatch.org/blog/data/radd-radar-alerts) / [WUR](https://www.wur.nl/en/research/products-services/radd-forest-disturbance-alert) (search summary). A separate WUR news item announces RADD for **continental** Southeast Asia — [WUR news](https://wur.nl/en/research-results/chair-groups/environmental-sciences/laboratory-of-geo-information-science-and-remote-sensing/news/show/radd-forest-disturbance-alerts-now-available-for-continental-southeast-asia.htm) (title only)
- RADD accuracy (Congo Basin, Reiche et al. 2021, *Environmental Research Letters*): confident detection of disturbances **≥0.2 ha**; one summary gives **2% false positives and 5% false negatives** for events >0.2 ha. Smaller events are excluded — [ERL 2021 via DOAJ](https://doaj.org/article/322b5b1914b64f76b45d07c5c91f3c56); [Reiche LPS22 slides](https://earth.esa.int/living-planet-symposium-2022-presentations/26.05.Thursday/Geneva/1330-1510/02Reiche_LPS22_meeting_20220422_final.pdf) (search summaries)
- **GFW Integrated Alerts** combine GLAD-L, GLAD-S2 and RADD. In Peru (2020), users were alerted **on average 11 days earlier** than by any single system — [GFW blog: integrated alerts](https://www.globalforestwatch.org/blog/data-and-tools/integrated-deforestation-alerts); [WUR news](https://www.wur.nl/en/newsarticle/looking-for-the-quickest-signal-of-deforestation-turn-to-gfws-integrated-alerts.htm)
- In the Amazon, **GLAD-S2 had no false detections but lower producer's accuracy (84.88%)** than Sentinel-1-based systems (**about 90%**). Combining systems exceeded the producer's accuracy of all single methods. The most gain came from **integrating RADD + GLAD-S2** — [ERL Jan 2024 via DOAJ](https://doaj.org/article/a415d09ce4ac4e15b08777badbcbec55); [WUR edepot](https://edepot.wur.nl/584318) (search summaries)
- **JJ-FAST**: JAXA/JICA system using ALOS-2 for tropical forests in **78 countries every ~1.5 months**. The Technical Note **v11 (27 Apr 2026)** lists Malaysia as a target country and says reliable polygons go online **about 3 days after ALOS-2 acquisition** — [JJ-FAST Technical Note v11](https://www.eorc.jaxa.jp/jjfast/support/JJ-FAST_Technical%20Note_v11_20260427.pdf); [JJ-FAST system page](https://www.eorc.jaxa.jp/jjfast/system.html) (search summaries)
- JJ-FAST minimum size: **>1.5 ha** (algorithm v4.0, Apr 2023, per Technical Note v10, Jan 2024). Earlier versions: >2 ha (v3.0, Jun 2020); the 2017 goal was 5 ha → 1 ha — [JJ-FAST note v10](https://www.eorc.jaxa.jp/jjfast/note.html); [JAXA 2020 notice](https://www.eorc.jaxa.jp/jjfast/topics/20200602.html). A Sumatra study describes a **1 ha** minimum mapping unit, which conflicts with JAXA's own 1.5 ha figure — [WUR edepot 662576](https://edepot.wur.nl/662576) (search summaries)

### Inferences
- For the 1-month demo, **ingest RADD (via GFW API or the GEE community asset) and GLAD-L/Integrated Alerts for Pahang forest reserves**, then add a mining-likelihood score on top. This gives a credible, independently validated "something changed" signal on day one.
- Malaysian forestry officials say illegal gold clearings are typically **≥ about 0.1 ha (a quarter acre)** (§4). RADD's ≥0.2 ha confident-detection floor and JJ-FAST's 1–1.5 ha minimum will **miss the smallest new pits**. A custom Sentinel-1/Sentinel-2 detector tuned to about 0.1 ha clusters is the main technical differentiator.
- JJ-FAST's ~1.5-month cycle and ≥1–1.5 ha floor make it a cross-check, not a primary alert source.

### Gaps
- No Malaysia- or Peninsular-Malaysia-specific validation of RADD, GLAD or Integrated Alerts (latency or accuracy) was found.
- RADD's exact current latency (days from acquisition to publication) and the current GFW API endpoints were not confirmed; wur.nl and the GFW docs were not fetched.
- Whether GLAD-S2 covers Malaysia was not confirmed. The validation sources found cover the Amazon only.

---

## 3. Mining-specific detection: existing projects, spectral/SAR signatures, ML architectures, open code and datasets, reported accuracy

### Takeaway
The most reusable open asset is **Earth Genome's Amazon Mining Watch `mining-detector`** (MIT code, CC BY 4.0 data). It is an ensemble of small CNNs classifying 48×48-pixel, 13-band Sentinel-2 patches built in Google Earth Engine, with a 2026 rebuild reporting **sensitivity about 0.92 and specificity about 0.998** on holdouts. MAAP/ACCA in Peru pair a Sentinel-1 radar mining alert tool (RAMI, roughly 15-day updates) with Planet 3 m imagery for confirmation. Published U-Net/ResNet segmentation of mines on Sentinel-2 reaches **IoU about 0.83** (Ukraine). No mining model trained on Malaysian or Southeast Asian data was found, so local labels are essential.

### Cited Findings
**Amazon Mining Watch / Earth Genome `mining-detector` (primary source, README read in full)**
- Architecture: **ensemble of six CNNs trained from scratch**, mostly about 800k parameters (`CNN800k`) plus a about 100k-parameter CNN. Member scores are averaged. Input is **48×48×13 Sentinel-2 L1C patches** (about 480 m square). Postprocessing uses a **dual threshold (t_main = 0.43, t_iso = 0.75)** to exploit mine-scar clustering. Area is estimated with a **fine-tuned SAM2** on RGB — [GitHub: earthrise-media/mining-detector](https://github.com/earthrise-media/mining-detector)
- Training data: **23,463 labelled patches (2,968 mine, ~20,495 not-mine)**, an eight-fold increase over the 2024 set — [same](https://github.com/earthrise-media/mining-detector)
- Reported performance (2026 model), as sensitivity/specificity against labelled sites, not a census:
  - Venezuela holdout: **sensitivity 0.895, specificity 0.994**
  - Combined validation + two geographic holdouts (723 mines / 3,156 not-mines): **sensitivity 0.924, specificity 0.998**
  - Cumulative 2024 detections: **sensitivity 0.989–0.991, specificity 0.976–0.991**
  - Source: [same](https://github.com/earthrise-media/mining-detector)
- Earlier (2023–2025) model: **precision 99.6%, recall 79.6%** at threshold 0.925; a 2023 check of 500 random detections estimated **99.6% precision** — [Earth Genome blog](https://www.earthgenome.org/blog/a-gold-rush-worth-stopping-ai-does-its-part) / [Mozilla Foundation](https://www.mozillafoundation.org/blog/a-gold-rush-worth-stopping-ai-does-its-part/) (search summaries)
- Cadence: **annual detections 2018–2025, quarterly from 2025** (Q1-2025 to Q3-2026 per an October 2026 data notice; model name `48px_v4.10b-…-ensemble`). Quarterly detections are **provisional until corroborated by the annual product**. The README says the model "has also been observed to transfer to other tropical biomes" but tests only within the Amazon. Sentinel-2's 10 m resolution **limits detection of the smallest operations** — [GitHub README](https://github.com/earthrise-media/mining-detector); [source.coop data](https://source.coop/earthgenome/amazon-mining-watch); [Earth Genome Aug 2026 update](https://www.earthgenome.org/blog/amazon-mining-watch-august-2026-update) (title and summary only)
- Pipeline: GEE builds the composites. Inference strides half a patch width, requiring **over 100 million patch assessments per period** across the 8.2 million km² basin. The code needs only a free GEE account — [GitHub README](https://github.com/earthrise-media/mining-detector); [search summary](https://science.ecosyste.ms/projects/75222)

**MAAP / ACCA (Peru)**
- **RAMI (Radar Mining Monitoring Tool)** flags new mining using Sentinel-1 C-band. Alerts are **updated every 15 days** depending on data. It was co-developed with ACCA, Peru's Ministry of Environment and its national forest conservation programme, under NASA/USAID SERVIR-Amazonia. Radar is chosen because it "penetrates through clouds … year-round" — [NASA Earth Observatory: Finding gold mining hotspots in Peru](https://earthobservatory.nasa.gov/images/148439/finding-gold-mining-hotspots-in-peru); [NASA SERVIR](https://www.nasa.gov/missions/servir/teaming-up-to-track-illegal-amazon-gold-mines-in-peru)
- Tiered workflow: Landsat 30 m and Sentinel 10 m alerts "go wide", then Planet 3 m (and higher) "go deep" on clusters. MAAP's Matt Finer: "Planet has been at the core of our methodology since 2016." Reports go privately to Peruvian authorities — [Planet Pulse: Amazon Conservation](https://www.planet.com/pulse/?p=146215); [Axios 2021](https://www.axios.com/2021/02/02/gold-mining-amazon-satellite-data)
- A published Sentinel-1 gold-mining change-detection tutorial uses calibrated, terrain-corrected multi-look amplitude time series with an **omnibus Q-test** for change alerts — [Springer chapter](https://link.springer.com/chapter/10.1007/978-3-031-26588-4_39) (search summary; not confirmed as MAAP's internal method)

**Ghana (galamsey)**
- A University of Exeter study applies a deep CNN to Sentinel-2 to detect artisanal mining in Ghana "with a high degree of accuracy at minimal cost" (exact figure not seen) — [Exeter ORE](https://ore.exeter.ac.uk/rest/bitstreams/166929/retrieve) (search summary)
- Sentinel-1-only (Stellenbosch): best single-date **overall accuracy 90.93%** (binary water scheme). Multi-temporally filtered kappa was **0.65 (multi-class) and 0.82 (binary water)** — [Stellenbosch thesis](https://scholar.sun.ac.za/items/3c0630fd-3fa6-48c1-967d-931029a32531/full) (search summary)
- A country-wide galamsey map was made with deep learning on Sentinel-1 + Sentinel-2, 10 m, Nov 2021–Feb 2022 — [Aalborg MSc thesis](https://projekter.aau.dk/projekter/files/473993126/TrilloMarcia_MSc_Thesis.pdf) (search summary; metrics not seen)
- A Maynooth thesis combines SAR change-point detection with deep learning. It notes speckle and atmospheric effects as Sentinel-1 problems — [Maynooth thesis](https://mural.maynoothuniversity.ie/id/eprint/21766/1/Isaac%20Obour%20Mensah%20Thesis.pdf) (search summary)
- A claim of "92% detection accuracy" from a Ghana pilot appears in an opinion piece without a peer-reviewed source; treat it as unverified — [Modern Ghana](https://www.modernghana.com/news/1488005/eyes-in-the-sky-harnessing-satellite-surveillance.html)

**Other architectures and indices**
- **U-Net/ResNet-34** on Sentinel-2 mining areas (Ukraine): **IoU 0.826**. A simple SWIR2/NIR ratio was usable only with a manual expert mask — Kashtan & Hnatushenko, [CEUR-WS Vol-4346](https://ceur-ws.org/Vol-4346/paper4.pdf) (search summary)
- **ADSMS U-Net** beat a standard U-Net for artisanal mines in semi-desert Africa. **RGB + NIR** was the best input composite — [Nava et al., Univ. Twente](https://research.utwente.nl/en/publications/artisanal-and-small-scale-mine-detection-in-semi-desertic-areas-b/) (search summary)
- Senegal: the **SEaTH separability analysis** was used to choose optimal Sentinel-2 bands/indices to separate gold-mining sites from other land use, on GEE — [IRD document](https://horizon.documentation.ird.fr/exl-doc/pleins_textes/divers21-01/010080517.pdf) (search summary)
- Amazon alluvial gold-mining change detection with deep learning on Sentinel-2 — [Remote Sensing 14(7):1746](https://www.doi.org/10.3390/rs14071746) (title only). Madre de Dios, Peru: a **U-Net on multi-temporal Sentinel-2 plus Hansen forest-loss** input, with a section on the effect of spectral indices — [NOVA IMS dissertation](https://run.unl.pt/bitstreams/9ead56f9-1e58-49ff-ae70-5bc61337a140/download) (search summary)

### Inferences
- **Rule-based layer (weeks 1–2), unsourced standard practice.** Inside forest-reserve polygons, flag pixels where:
  - NDVI drops sharply relative to a 12-month baseline (forest → bare);
  - the Bare Soil Index, BSI = ((SWIR1+Red) − (NIR+Blue)) / ((SWIR1+Red) + (NIR+Blue)), rises;
  - and/or new water appears (NDWI/MNDWI > 0) with high red/green reflectance, a turbidity proxy such as the Red/Green ratio or NDTI = (Red − Green)/(Red + Green).

  Alluvial gold pits typically look like **clusters of small turbid ponds plus bare tailings next to streams**. That separates them from oil-palm/durian clearing (rows, then regreening) and logging (roads, patchy canopy). On Sentinel-1, new open water gives a very low VV/VH backscatter drop, and bare disturbed ground loses VH volume scattering. These are general remote-sensing heuristics, not validated for Pahang here.
- **ML layer (months 2–6).** Fine-tune Earth Genome's patch CNN ensemble (MIT, GEE-ready) on Pahang/Kelantan labels. Alternatively, train a U-Net (ResNet-34 encoder) on Sentinel-2 composites plus Sentinel-1 VV/VH stacks. Hotspots named in the press (Kechau, Sungai Yu in Lipis; Kelantan reserves) and drone/field confirmations can seed labels. Expect a few hundred positive patches to be needed; the Amazon model used ~3,000 positives.
- Reported Amazon accuracy will not carry over automatically. Malaysian confounders differ: oil palm, rubber and durian replanting, bauxite and tin mining legacy, sand mining, quarries, and landslides in steep terrain. Any accuracy claim in the product should be **locally validated** against field-checked sites.
- The Amazon Mining Watch design is a good template for presentation: an annual "confirmed" product plus quarterly "provisional" detections.

### Gaps
- No Southeast Asian (Malaysia, Indonesia, Philippines) open mining-detection dataset or trained model was found. Indonesia's ASGM monitoring (e.g., Kalimantan, Sulawesi) was not researched within the call budget.
- MapBiomas mining-class methods and accuracy (Brazil, and whether MapBiomas Indonesia has a mining class) were not covered. Guyana monitoring (e.g., GFC/MRVS) was also not covered.
- No published F1 for turbid-pond-specific detection was found.
- No SAR texture/GLCM-specific mining paper was retrieved.

---

## 4. Malaysian context: Pahang and Kelantan illegal gold mining in forest reserves; agencies, systems, studies

### Takeaway
Illegal gold mining in Pahang and Kelantan forest reserves is an active, publicly acknowledged enforcement issue (2025–2026). The Forestry Department (JPSM) says it detects it through satellite-tracked clearing (≥ about a quarter acre), drones and patrols, using MySA's **FMRS Plus** satellite monitoring system (in use since 2012). No peer-reviewed study of satellite detection of illegal mining in Pahang or Kelantan was found. The public "state of the art" in Malaysia is generic forest-encroachment detection, which leaves room for a mining-specific layer.

### Cited Findings
- April 2025: JPSM's secretary-general said syndicates target **remote forest reserves rich in gold** in Pahang and Kelantan. Satellite technology monitors forest clearing. Illegal gold mining "often requir[es] the felling of trees covering at least a quarter of an acre, which can be tracked via satellite". Officials say they can pinpoint mining areas where gold is concentrated — [The Star, 5 Apr 2025](https://www.thestar.com.my/news/nation/2025/04/05/illegal-gold-mining-in-malaysia039s-forest-reserves); [Malay Mail, 5 Apr 2025](https://www.malaymail.com/news/malaysia/2025/04/05/syndicates-illegally-mining-gold-in-pahang-kelantan-protected-forests-says-forestry-dept-chief/171955) (search summaries; fetch blocked)
- June 2025: authorities named **nine illegal gold-mining hotspots, seven in Kelantan forest reserves and two in Pahang (Kechau and Sungai Yu, Lipis district)** — [NST, Jun 2025](https://www.nst.com.my/amp/news/nation/2025/06/1231847/authorities-sound-alarm-over-illegal-gold-mining-kelantan-and-pahang); [AIDI summary](https://aidi.org/kelantan-revokes-gold-mining-leases-nine-hotspots-identified/) (search summaries)
- Enforcement examples:
  - RM50,000 fine (Oct 2023) for illegal gold mining in **Kechau Permanent Forest Reserve**, Pahang — [Malay Mail, 4 Oct 2023](https://www.malaymail.com/news/malaysia/2023/10/04/self-employed-man-fined-rm50000-for-conducting-illegal-gold-mining-in-pahang-forest-reserve/94364)
  - Six men arrested in Pahang in Nov 2025 under the **Pahang State Minerals Enactment 2001** — [search summary of Bernama/press](https://www.bernama.com/en/region/news.php?id=2600942)
  - Illegal gold mine uncovered in the Aur Gading forest reserve (2020) — [NST via PressReader](https://www.pressreader.com/malaysia/new-straits-times/20200315/281719796653337)
- Pahang bauxite: a June 2026 raid near **Felda Bukit Goh** led to nine arrests and about 10,000 t of bauxite-bearing soil seized — [AlCircle](https://www.alcircle.com/news/illegal-bauxite-mining-bust-nine-arrested-923-000-in-assets-confiscated-120104); [NST Jul 2026](https://www.nst.com.my/amp/news/nation/2026/07/1477509/illegal-bauxite-mining-hampers-felda-bukit-goh-redevelopment). A **drone** led enforcement officers to an illegal bauxite mine in 2023 — [NST Jul 2023](https://nst.com.my/amp/news/nation/2023/07/928490/drone-leads-enforcement-officers-illegal-bauxite-mine)
- Aug 2026: Pahang's Menteri Besar said the state "won't compromise on mineral resource enforcement" — [The Star, 30 Aug 2026](https://www.thestar.com.my/news/nation/2026/08/30/pahang-wont-compromise-on-mineral-resource-enforcement-reserve-degazettement-says-mb) (headline only)
- Kelantan, Jul 2026: six held and RM2.98m of iron ore and equipment seized at a Kuala Krai site operating beyond licensed boundaries — [Malay Mail, 29 Jul 2026](https://www.malaymail.com/amp/news/malaysia/2026/07/29/six-held-rm298m-worth-of-iron-ore-and-equipment-seized-in-kelantan-mining-raid/229315)
- **MySA FMRS Plus (Forest Monitoring Remote Sensing System)**: in use **since 2012**, supplying satellite imagery to detect forest activity nationwide, with coordinates passed to field teams. In May 2025 the aim was technology-based monitoring of **100% of high-risk forest areas**. The system helped detect **about 250 encroachment cases** in the previous year. The image archive runs from **2015 to present** — [The Sun: EAIC, JPSM and MySA expand satellite use](https://thesun.my/malaysia-news/eaic-jpsm-and-mysa-expand-satellite-technology-use-to-boost-forest-monitoring-DB14155574); [Bernama, May 2025](https://www.bernama.com/en/news.php?id=2428980) (search summaries)
- Evidence admissibility: Sabah Forestry Department wanted MySA recognised as a **subject-matter expert** so that satellite images are credible as **prosecution exhibits** in court — [NST, Nov 2024](https://nst.com.my/amp/news/nation/2024/11/1132932/msian-space-agency-deserves-recognition-satellite-imagery-aiding-forest) (search summary)
- Pahang JPSM also uses patrols, drones and satellite surveillance for other encroachment (59 illegal durian-farming cases since 2019) — [FMT, 11 Jun 2025](https://www.freemalaysiatoday.com/category/nation/2025/06/11/59-cases-of-illegal-durian-farming-in-pahangs-forest-reserves-since-2019)
- An independent blog claims about 85% of a Pahang forest reserve was cleared (May 2026). It is a non-authoritative source but signals that clearing is visible from public imagery — [yhlreporter blog](https://yhlreporter.github.io/site/environment/20260511/about-85-of-a-pahang-forest-reserve-has-just-been-removed/)

### Inferences
- A credible pitch to Pahang stakeholders, such as a state mining corporation, the state forestry department or the Land and Mines Office, is **"mining-specific triage on top of FMRS Plus/RADD-style clearing alerts"**. It distinguishes mining from durian or oil-palm encroachment and ranks alerts by mining likelihood and proximity to known gold belts (Raub–Kechau–Lipis–Merapoh along the Bentong-Raub suture). Geology linkage comes from the earlier notes.
- The **Kechau/Sungai Yu (Lipis)** hotspots named in 2025 are ideal demo AOIs: publicly acknowledged, likely visible in Sentinel-2 time series, and near known gold geology.
- The Sabah court-evidence comment suggests prosecutions in Malaysia may need images certified by MySA. A private product should therefore present itself as **tip-off and prioritisation**, with MySA/JPSM imagery plus drone and field evidence forming the legal record.

### Gaps
- No peer-reviewed Malaysian study detecting illegal mining with Sentinel-1/2 was found in this session; a Scopus or Google Scholar search is needed.
- FMRS Plus details (sensors, such as SPOT or Pleiades, its alert cadence and its algorithm) were not found.
- The NST, The Star and Bernama articles could not be fetched in full, so exact quotes and dates come from search summaries.

---

## 5. Practical pipeline: GEE vs open stack, commercial licensing, compute cost, change-detection workflow, alert confidence, drone verification, evidence chain

### Takeaway
For a 1-month demo, **Google Earth Engine** is fastest: Sentinel-1/2, Cloud Score+, RADD/GLAD and the Earth Genome code are all GEE-native. A commercial product must use a **paid commercial GEE project**: a monthly platform fee plus about $0.40 per EECU-hour for the first 10,000 hours. The free-quota **Copernicus Data Space Ecosystem** (openEO and Sentinel Hub, with monthly free credits) or a STAC/COG pipeline is the lock-in-free alternative for months 2–6. Present alerts as tiered confidence (provisional radar → optical-confirmed → drone/field-verified), with a hashed, timestamped evidence package for each alert.

### Cited Findings
- **GEE commercial pricing**: a monthly platform fee plus usage. Compute (batch and online) costs **$0.40/EECU-hour for 0–10,000 h, $0.28 for 10,000–500,000 h, $0.16 above 500,000 h**. Cached versions of the page list an entry plan at **$500/month** (with 100 batch and 33 online EECU-hours included) and higher tiers at about $2,000/month or "contact us". Plan names and fees differ across cached versions, so verify live — [Google Earth Engine pricing](https://cloud.google.com/earth-engine/pricing) (search summary)
- **GEE noncommercial**: from **27 April 2026** all noncommercial projects get a monthly EECU quota. The Community tier gives **150 EECU-hours**, and a Partner tier is available by application. The quota does not carry over if a project switches to commercial — [Earth Engine noncommercial tiers](https://developers.google.com/earth-engine/guides/noncommercial_tiers) (search summary)
- **Copernicus Data Space Ecosystem (CDSE)**:
  - Registered users get free monthly quotas: **10,000 openEO credits via CDSE** (5,000 via Terrascope), and **Sentinel Hub 10,000 processing units/month** (300/min). Larger needs go through the commercial Sentinel Hub on CREODIAS — [CDSE openEO credit notice](https://dataspace.copernicus.eu/node/3068); [CDSE quotas](https://documentation.dataspace.copernicus.eu/Quotas.html); [CDSE Sentinel Hub](https://dataspace.copernicus.eu/node/561)
  - Another CDSE documentation page says 20,000 credits per month, apparently for Collaborative Ground Segment/Copernicus Service users — [CDSE openEO credit usage](https://documentation.dataspace.copernicus.eu/APIs/openEO/credit_usage.html)
  - Free credits once failed to arrive for about half of users in one month — [CDSE notice](https://dataspace.copernicus.eu/node/2648)
- Earth Genome's detector needs only a free GEE account for research use. Its code is MIT and its data CC BY 4.0, which permits commercial reuse with attribution — [GitHub README](https://github.com/earthrise-media/mining-detector)
- MAAP-style tiering: free 10–30 m alerts first, then very-high-res imagery on alert clusters, then reports to authorities — [Planet Pulse](https://www.planet.com/pulse/?p=146215)
- RADD's two-level confidence model (low >85%, confirmed >97.5% within 90 days) is a ready template for alert states — [WUR RADD](https://www.wur.nl/en/research/products-services/radd-forest-disturbance-alert) (search summary)
- Amazon Mining Watch marks quarterly detections as **provisional until corroborated by the annual product** — [GitHub README](https://github.com/earthrise-media/mining-detector)
- In dense forest, ground and air surveillance of illegal mining is "often impossible", so French Guiana relies on satellite (TropiSCO) — [Space Climate Observatory](https://www.spaceclimateobservatory.org/quantifying-illegal-deforestation-french-guiana-tropiscos-invaluable-help) (from the earlier note)

### Inferences
**Suggested ~1-month demo pipeline (GEE, noncommercial or trial project):**
1. **AOI**: Pahang Permanent Forest Reserve boundaries, starting with Lipis (Kechau, Sungai Yu) and the Raub/Merapoh gold belt. Source boundaries from JPSM or OpenStreetMap; boundary-data licensing is unverified.
2. **Free alerts in**: RADD + GLAD-L/Integrated Alerts clipped to the AOI. JJ-FAST polygons as a cross-check.
3. **Sentinel-1 change**: VV/VH backscatter, a 6-month median baseline vs the latest 2–3 acquisitions (log-ratio, or omnibus Q-test); flag drops consistent with bare ground or open water.
4. **Sentinel-2 mining signature**: Cloud Score+ masked monthly/quarterly composites. Rules: NDVI loss + BSI gain + new turbid water (MNDWI > 0 and high Red/Green) near streams. Optionally run Earth Genome's CNN ensemble as-is to see how it transfers.
5. **Score and rank**: mining-likelihood score (ponds + bare + stream proximity + inside reserve + near known gold occurrences) × confidence (number of independent sensors agreeing).
6. **UI**: map with alert polygons, before/after Sentinel-2 chips, Sentinel-1 time-series plot, and states "Provisional (radar only)" → "Probable (optical confirmed)" → "Verified (drone/field)".

**Months 2–6:**
- Collect labels from field and drone checks plus historic visual interpretation.
- Fine-tune the CNN ensemble or a U-Net on Sentinel-2 + Sentinel-1 stacks, and add NISAR L-band.
- Measure precision and recall locally on a held-out set of field-verified sites.
- Move production either to a commercial GEE plan or to CDSE/openEO + STAC on a cloud VM to control cost.
- Add a SkySat/VHR tasking trigger for high-score alerts.

**Cost envelope (inference):**
- Pahang is about 36,000 km². Monthly Sentinel-2/1 compositing and patch inference over forest reserves alone is likely tens to low hundreds of EECU-hours a month. That would fit the GEE entry plan (~$500/month + overage at $0.40/h) or CDSE free quotas for a pilot. The figure is **unverified** and must be benchmarked.
- VHR confirmation is roughly $300–1,000 per alert cluster at SkySat rates.

**Evidence chain (inference, informed by the Sabah/MySA court-exhibit point):** for each alert, store:
- source scene IDs, acquisition timestamps and processing-software version;
- original pixel values or cut-outs with SHA-256 hashes;
- analyst decisions with timestamps;
- drone flight logs (GPS track, time, pilot licence/CAAM permit), geotagged photos/video and orthomosaic with hashes;
- field GPS points.

Hand this to JPSM/MySA, the state Land and Mines Office or police as **intelligence**, not as a court exhibit. Court exhibits are best sourced from or certified by MySA.

**Drone follow-up:** a short multirotor flight (RGB orthomosaic, optional LiDAR from the earlier note) over the alert polygon gives sub-decimetre confirmation of pits, sluices, excavators and camps. Satellites cannot see equipment under canopy edges reliably at 10 m. Flights need CAAM permits and safety planning, since illegal sites may be hostile.

### Gaps
- The current live Google Earth Engine commercial plan names and fees could not be confirmed; cached pages disagreed.
- Whether CDSE free quotas may be used for commercial products, and CDSE's terms of use for commercial processing, are not clearly stated in the sources found.
- No measured EECU or compute benchmark for a Pahang-scale Sentinel-1/2 mining pipeline was found.
- Malaysian legal requirements for admitting satellite or drone evidence (e.g., Evidence Act 1950 provisions on computer-generated documents) were not researched.
- Licensing of Pahang forest-reserve boundary data for commercial use was not researched.
