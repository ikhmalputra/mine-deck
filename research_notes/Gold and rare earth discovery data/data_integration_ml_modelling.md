# Data Integration, Machine Learning and 3D Modelling for Gold and REE Targeting

Research date: 2026-12-06. Scope: mineral prospectivity mapping (MPM), geophysical inversion and 3D modelling, AI-exploration companies and their verified results, government national-scale models, LLMs and foundation models, and data-fusion workflow. Method note: about 15 web searches. Two direct page fetches (koboldmetals.com, africa-legal.com) were blocked by this session's network allowlist, so several company facts rest on search-result summaries of the cited pages and were not read in full. Claims marked "background (unverified this session)" come from general domain knowledge, not from a source checked here.

## 1. Mineral prospectivity mapping: methods, evaluation metrics and known pitfalls

### Takeaway
MPM has moved from knowledge-driven and weights-of-evidence (WofE) methods to gradient boosting and random forests, and now to deep learning (CNNs, GNNs) and early "foundation model" work. The best documented gain over WofE is a jump in test AUC, for example 0.79 to 0.98 for MVT Zn-Pb in Lawley et al. 2022. These numbers measure how well a model ranks known deposits, not how often new drilling succeeds. The 2025-2026 literature says reported performance is often inflated by random (non-spatial) validation, arbitrary negative sampling and extreme class imbalance.

### Cited Findings
- **Best quantified ML vs. traditional comparison (continental scale):** Lawley et al. (2022, *Ore Geology Reviews* v.141) modelled MVT and clastic-dominated (CD) Zn-Pb systems across Canada, the USA and Australia on a discrete global grid. Gradient boosting gave test-set AUC = 0.983 (MVT) and 0.991 (CD) and reduced the search space by >94%. Baseline weights-of-evidence models gave AUC = 0.787 (MVT) and 0.870 (CD) on a spatially independent test set. — [USGS pub 70226879](https://pubs.usgs.gov/publication/70226879); [USGS summary](https://www.usgs.gov/publications/data-driven-prospectivity-modelling-sediment-hosted-zn-pb-mineral-systems-and-their); [GA eCat record](https://ecat.ga.gov.au/geonetwork/srv/api/records/77b41f4d-cc22-47f6-9677-62261819d3bb). The output GeoTIFF grids are public — [data.gov](https://catalog.data.gov/dataset/prospectivity-models-clastic-dominated-cd-and-mississippi-valley-type-mvt-geotiff-grids-fo)
- **Hybrid knowledge- and data-driven mineral-systems MPM for REE:** Geoscience Australia's national carbonatite-related REE assessment (Ford et al., *Ore Geology Reviews* 2023) used a hybrid knowledge- and data-driven approach. It "successfully predicts the location of known carbonatites and carbonatite-related REE deposits in Australia while reducing the exploration search space." — [data.gov.au](https://data.gov.au/data/en/dataset/2ce6b8b4-d083-4f85-a0b3-43afef11ecc5); [GA eCat](https://ecat.ga.gov.au/geonetwork/home/api/records/48fab843-d291-440a-88f7-f15be686a7e0)
- **Mineral systems framing in US programs:** Earth MRI uses a mineral-systems framework covering 23 types of US mineral systems that may contain critical minerals. — [USGS Earth MRI](https://usgs.gov/programs/mineral-resources-program/science/earth-mapping-resources-initiative-earth-mri)
- **Negative-sample bias:** A 2026 review of deep-learning MPM (*Minerals* 16(10):1066) says negative-sample construction, class imbalance, generalisation, spatial validation and uncertainty-aware evaluation "can materially influence the credibility of reported model performance." It warns that choosing negatives by distance from known deposits or by arbitrary spatial constraints imports label-generation bias. — [MDPI Minerals 2026 review](https://www.mdpi.com/2075-163x/16/10/1066)
- **Spatial autocorrelation and validation design:** A 2026 *Ore Geology Reviews* study of magmatic Ni-sulphide MPM says exploration data show "strong spatial clustering of known mineral occurrences and severe class imbalance," which violates the i.i.d. assumption. It concludes that validation design "strongly shapes both apparent predictive performance and the interpretation" of ML-based MPM, and it tests transferability across clusters. — [ScienceDirect S016913682600212X](https://www.sciencedirect.com/science/article/pii/S016913682600212X)
- **Class imbalance:** Imbalanced data biases ML models toward the majority (barren) class and gives inaccurate predictions for the mineralised minority. A dedicated *Ore Geology Reviews* (2024) paper addresses remedies. — [ScienceDirect S0169136824004037](https://www.sciencedirect.com/science/article/pii/S0169136824004037). A 2026 paper uses contrastive embeddings, balanced learning and integrated uncertainty analysis for "extreme imbalance." — [Springer 2026](https://link.springer.com/article/10.1007/s10791-026-10192-z)
- **Positive-only and positive-unlabelled direction:** A 2026 preprint (GeoCFM) frames occurrence sampling as positive-only conditional flow matching, which avoids hard negative labels. — [arXiv 2609.34398](https://arxiv.org/pdf/2609.34398)
- **Vendor claims to discount:** Vendor blogs (Sky Mineral) say random cross-validation inflates accuracy by "10–30" or "20–40" percentage points, but give no source. Treat these as unverified. — [skymineral.com](https://skymineral.com/knowledge/how_does_mineral_prospectivity_mapping_with_machine_learning_actually_work_and_can_it_find_rare_earth_deposits.php)
- **Transfer learning to REE:** A 2026 review (*Minerals* 16(6):584) discusses transferring models from data-rich porphyry and orogenic-gold terranes to data-scarce REE provinces. It reports no drilled REE discovery from this approach. — [doi:10.3390/min16060584](https://doi.org/10.3390/min16060584)
- **Gold deep-learning validation pattern:** McMillan et al. (ASEG extended abstract, 2019) trained a VNet deep CNN for orogenic gold in the Committee Bay greenstone belt in Nunavut. They validated it on a separate nearby region against gold assays from drilling. The model reproduced the team's existing targets and flagged new ones. This is validation against drilling, not a reported new deposit. — [EarthDoc](https://www.earthdoc.org/content/journals/10.1080/22020586.2019.12073020)

### Inferences
- AUC and success-rate curves on held-out *known* deposits measure how well a model ranks existing deposits. They do not measure the discovery rate on new drilling. Even the Lawley et al. figures (AUC 0.98, >94% search-space reduction) are retrospective. Their training labels mostly come from outcropping or near-surface deposits, so the models learn "look-alikes of known deposits," which is the label-bias problem.
- The biggest jump in the Lawley comparison (0.79 to 0.98 AUC) is between WofE and gradient boosting on the same data. This suggests most of the value comes from careful data curation plus nonlinear, interaction-aware models, more than from deep learning as such.
- For REE, labelled examples are very scarce (dozens of carbonatite or ionic-clay deposits per continent at most). Hybrid knowledge-driven or mineral-systems weighting (GA's approach) is therefore more defensible than purely data-driven deep models.
- Interpretability (SHAP, feature importance) and uncertainty (ensembles, Bayesian or bootstrap maps) are increasingly expected. The reviews treat uncertainty-aware evaluation as a credibility requirement, not an option.

### Gaps
- I found no peer-reviewed, prospective (forward-in-time) study that quantifies how much ML-based MPM raises drill hit rates or discovery rates compared with conventional targeting. Every metric found is retrospective (AUC, area reduction).
- Background (unverified this session): typical knowledge-driven methods (fuzzy logic, index overlay, AHP), WofE (Bonham-Carter, Agterberg), Carranza's fractal and success-rate curve evaluation, and GNN-based MPM papers (2022-2025, mostly Chinese case studies). No sources were fetched for these.

## 2. Geophysical inversion and 3D geological modelling

### Takeaway
Open-source tools (SimPEG for inversion; GemPy and LoopStructural for implicit geological modelling) now let you couple geological models with geophysical inversion. The 2024 Solid Earth paper by Giraud et al. embeds LoopStructural implicit modelling inside deterministic potential-field inversion. Non-uniqueness remains the main limit: petrophysical and geological constraints and joint or multi-physics inversion are the main remedies.

### Cited Findings
- **SimPEG for multi-physics inversion:** SimPEG is "a modular, extensible framework for simulations and inversions of geophysical data." A gravity-magnetic joint inversion is built by defining each data-misfit term independently and summing them. The cited paper adds petrophysically and geologically guided inversion with a dynamic Gaussian mixture model (PGI). — [arXiv 2002.09515 (Astic et al.)](https://arxiv.org/pdf/2002.09515)
- **Implicit geology inside inversion:** Giraud, Caumon, Grose, Ogarko and Cupillard (2024, *Solid Earth* 15:63) integrate automatic implicit geological modelling (LoopStructural) into deterministic geophysical inversion. Unit boundaries are the zero iso-values of signed-distance implicit functions, and the focus is potential-field (gravity) inversion. — [Solid Earth 15:63](https://se.copernicus.org/articles/15/63/2024/)
- **GemPy:** GemPy 1.0 is "open-source stochastic geological modeling and inversion," *Geosci. Model Dev.* 12, 1–32 (2019), doi:10.5194/gmd-12-1-2019. A 2022 EGU abstract coupled it with pyGIMLi for structure-based inversion. — cited via [Solid Earth 15:63 references](https://se.copernicus.org/articles/15/63/2024/); [EGU22-8876](https://meetingorganizer.copernicus.org/EGU22/EGU22-8876.html)
- **Muon tomography:** Ideon Technologies (a TRIUMF spin-off) uses cosmic-ray muon tomography to image density anomalies down to about 1 km. In 2021 it deployed the first borehole muon detector with Orano on a compact high-grade uranium deposit at about 300 m depth. In May 2023 Ideon reported that the muon density data "corresponds well to the existing geological model," delineating structure and alteration. — [Ideon 2023](https://ideon.ai/post/2023/05/17/ideon-delivers-worlds-first-borehole-muon-tomography-results/); [Business Wire](https://www.businesswire.com/news/home/20230517005055/en/Ideon-Delivers-Worlds-First-Borehole-Muon-Tomography-Results); [NEI Magazine](https://www.neimagazine.com/news/ideon-and-orano-deploy-worlds-first-borehole-muon-tomography-solution-8879394/)
- **Muon tomography in Quebec:** Power Metallic engaged Ideon for borehole muon imaging below 200 m at the Nisk Lion Zone in Quebec. Later drilling hit mineralised intersections down to 900 m, but Power Metallic's update does not attribute them to the muon survey. — [PR Newswire](https://www.prnewswire.com/news-releases/power-metallic-partners-with-ideon-technologies-to-unlock-deep-discovery-potential-at-nisk-lion-zone-using-muon-tomography-302770339.html); [IRW-Press update](https://irw-press.com/en/power-metallic-provides-exploration-update)
- **Ambient-noise tomography (ExoSphere):** Fleet Space's ExoSphere uses satellite-connected geophones for passive ambient-noise seismic tomography. Inflection Resources started an 1,800 km² survey in New South Wales (Macquarie Arc porphyry Cu-Au under cover). — [Inflection Resources](https://inflectionresources.com/inflection-resources-and-fleet-space-initiate-1800-km%C2%B2-ambient-noise-tomography-survey-across-portfolio-of-projects-in-new-south-wales/); [International Mining 2024](https://im-mining.com/2024/06/13/inflection-resources-to-tap-fleet-spaces-exosphere-solution-for-undercover-exploration/)

### Inferences
- Potential-field inversions (magnetics, gravity) have no intrinsic depth resolution. Unconstrained 3D susceptibility or density models are non-unique, and depth and geometry of targets depend heavily on regularisation. Geology-coupled inversion (LoopStructural, GemPy) and PGI-type petrophysical clustering narrow the solution space. They do not remove the problem.
- Newer passive or novel methods (ambient-noise seismic, muons) mostly add structural or density context under cover. Public evidence that they directly found an ore body is so far limited to company releases (see section 3).

### Gaps
- Background (unverified this session): the UBC-GIF codes (MAG3D, GRAV3D, DCIP3D, E3D), Mira Geoscience Geoscience ANALYST / VPmg, Seequent Oasis montaj and Leapfrog, Noddy forward modelling, and MT/EM 3D inversion practice. No sources were fetched for vendor capabilities or comparisons.
- I found no independent quantitative study of inversion depth or geometry errors measured against drilled gold or REE bodies.

## 3. Companies: verified results versus marketing

### Takeaway
KoBold Metals is the only "AI-first" explorer with a large, independently reported deposit that is moving to construction (Mingomba copper, Zambia). However, Mingomba was a known, previously drilled deposit before KoBold, so its "AI discovery" status is about delineation and extension, not a greenfield find. Earth AI has the best-documented greenfield drill hits in Australia (Mo, Pd, Au), but these are early-stage intercepts, not defined resources. Most other vendor claims (Fleet, Ideon, GoldSpot) are company-sourced "target validations," not discoveries.

### Cited Findings
**KoBold Metals**
- **Series C:** KoBold raised a $537 M Series C (announced around 1–2 Jan 2025) at a $2.96 B valuation, co-led by Durable Capital and T. Rowe Price, with a16z, Breakthrough Energy Ventures, Equinor and Mitsubishi participating. Total capital raised passed $1 B. — [Axios](https://www.axios.com/pro/climate-deals/2025/01/02/kobold-537m-round-series-c); [TechCrunch](https://techcrunch.com/2025/01/02/kobold-used-ai-to-find-copper-now-investors-are-piling-in-to-the-tune-of-537m); [Bloomberg Law](https://news.bloomberglaw.com/private-equity/gates-backed-kobold-metals-raises-537-million-in-funding-round); [Northern Miner](https://www.northernminer.com/news/gates-bezos-backed-kobold-metals-raises-us537m-in-race-for-critical-minerals/1003874430/)
- **Later valuation (conflicting):** Secondary trackers report a later round of about $292 M (Series C-1, Oct 2025) at about $4.2 B, and other trackers give $4.4 B. Another tracker still marks KoBold at about $3.0 B. These are unverified secondary-market sources. — [Premier Alts](https://www.premieralts.com/companies/kobold-metals/valuation); [Private Market View](https://privatemarketview.com/companies/kobold-metals); [Tracxn](https://tracxn.com/d/companies/kobold-metals/__KK3gPYnO6jr7fYSlEpK6nkY-72DH8gB2QJpVVQGuNZg)
- **Mingomba resource (company estimate):** The widely repeated figure is 247 Mt at 3.64% Cu, a KoBold estimate reported around 2023, with parts of the deposit above 5% Cu. — [Mining.com](https://www.mining.com/gates-bezos-backed-kobold-metals-to-build-copper-cobalt-mine-in-zambia/); [Mining Technology](https://www.mining-technology.com/news/kobold-zambian-copper-mine/)
- **Mingomba groundbreaking (2026):** KoBold and ZCCM-IH (80/20 JV) broke ground on shaft construction at Chililabombwe in late April or May 2026; sources disagree on the date. Capex is about $2.3–2.5 B for roughly 300 kt/yr Cu, with first production in the early 2030s. Shaft sinking proper is reported for early 2027. Smelting and refining, power, water and offtake are unresolved. — [Mining Indaba](https://miningindaba.com/articles/kobold-metals-breaks-ground-on-23-billion-min); [KoBold blog, 21 May 2026 (title only; fetch blocked)](https://koboldmetals.com/2026/05/21/breaking-ground-at-mingomba-a-new-chapter-for-the-copperbelt/); [African Mining Market](https://africanminingmarket.com/kobold-sets-early-2030s-first-copper-production-at-mingomba-project/25142/); [GBC](https://gbc1.net/index.php/2026/06/01/kobold-kicks-off-shaft-construction-at-mingomba-mine-in-zambia/)
- **Other KoBold activity:** KoBold has expanded to lithium and nickel exploration in Namibia, and it is linked to the Manono lithium project in the DRC. — [Mining.com](https://www.mining.com/gates-bezos-backed-kobold-expands-lithium-and-nickel-exploration-to-namibia/); [Wikipedia: Manono-Kitolo](https://en.wikipedia.org/wiki/Manono-Kitolo_mine)

**Earth AI** (Australia; vertically integrated: model, tenure and its own drill rigs)
- **Molybdenum:** In October 2023 Earth AI claimed the "first greenfield mineral deposit discovery using AI," a porphyry molybdenum system in NSW. — [Business Wire](https://businesswire.com/news/home/20231026831502/en/Earth-AI-Makes-the-First-Greenfield-Mineral-Deposit-Discovery-Using-AI)
- **Palladium:** A palladium discovery with Legacy Minerals (Fontenoy, NSW) was described as one of Australia's largest Pd mineral systems. — [Mining.com](https://mining.com/?p=226506); [Axios Nov 2024](https://www.axios.com/2024/11/21/australia-metals-ai-palladium-platinum-clean-energy)
- **Willow Glen gold (Dec 2024 / Jan 2025):** About 650 m of drilling returned seven gold-mineralised intercepts averaging ~1.14 g/t Au, interpreted as an Au-Cu-Mo porphyry-style system. The project was split into WG_Gold and WG_Moly. — [Northern Miner](https://www.northernminer.com/news/earth-ai-finds-gold-near-willow-glen-molybdenum-project/1003874184/); [Global Mining Review](https://www.globalminingreview.com/exploration-development/02012025/earth-ai-discovers-new-gold-system-at-willow-glen/)
- **March 2025:** Earth AI announced six new prospects, including Cu-Co-Au in the Northern Territory and Ag-Mo-Sn in NSW. TechCrunch framed these as targets in "places everyone else ignored." — [Mining.com](https://www.mining.com/earth-ai-unveils-six-new-mineral-prospects-in-australia/); [TechCrunch](https://techcrunch.com/2025/03/25/earth-ais-algorithms-found-critical-minerals-in-places-everyone-else-ignored)

**Fleet Space (ExoSphere)**
- **Uranium (company-sourced only):** Fleet's newsroom says Standard Uranium's 2026 Davidson River campaign, partly targeted with ExoSphere, returned the project's highest radioactivity to date. IsoEnergy drilling of ExoSphere targets near Hurricane (Athabasca) intersected alteration and structure "consistent with potential uranium mineralisation." That is described as validation, not a discovery. — [Fleet newsroom](https://www.fleetspace.com/newsroom); [IsoEnergy / Fleet](https://www.fleetspace.com/newsroom/isoenergy-identifies-new-high-priority-targets-with-exosphere-near-athabasca-basins-hurricane-deposit)
- **Earlier deployments:** Core Lithium's BP33 trial was called an "outstanding success" by Core, and Inflection's Duck Creek work generated targets under thick cover. — [SatNews 2022](https://satnews.com/2022/11/07/fleet-space-signs-contract-with-core-lithium-to-provide-sat-based-lithium-exploration-services/); [Fleet / Inflection](https://www.fleetspace.com/newsroom/fleet-space-inflection-resources-advance-sustainable-data-driven-copper-exploration-with-spacetech-ai-in-australias-macquarie-arc)

**OZ Minerals Explorer Challenge (Unearthed, 2019)**
- **Data and prizes:** OZ opened terabytes of previously confidential data for the Mount Woods tenements near Prominent Hill (SA), including 678 drillholes and 115,000 assays. Winners were announced on 28 June 2019: Team Guru (A$500k), DeepSightX (A$200k), and a student prize to deCODES (UTAS). SRK won a fusion prize, and one winning approach produced three highly ranked IOCG targets plus seven secondary targets. Top targets were scheduled for drilling by the end of 2019. — [MiningNews](https://www.miningnews.net/exploration-development/news/1366362/oz-awards-usd1m-prizes-explorer-challenge); [SRK](https://www.srk.com/en/press-releases/srk-consulting-wins-oz-minerals-explorer-challenge-fusion-prize); [Mining.com](https://www.mining.com/web/1m-mining-exploration-crowdsourcing-competition/); [UTAS CODES](https://www.utas.edu.au/codes/whats-new/news-item/decodes-explorer-challenge-student-team-prize-winners)

**Unreliable or unverified claims found**
- Sky Mineral's blog says "8 significant REE discoveries from 11 holes at Sheep Creek, Montana" and that an "8% to 34%" success-rate uplift came from AI. Neither claim is sourced. — [skymineral.com](https://skymineral.com/knowledge/what_are_the_key_ai_mineral_exploration_case_studies_and_breakthroughs_for_2026.php)
- A blog credits machine learning for Predictive Discovery's Bankan gold deposit and places Bankan in "Western Australia." Bankan is in Guinea, so this source is unreliable. — [ashganda.com](https://ashganda.com/blog/ai-in-mining-advancing-exploration-and-extraction/)
- GoldSpot reportedly ranked 8,400 targets for Evolution Mining at Mungari. This appears only in a blog summary and was not verified. — [saiwa.ai blog](https://saiwa.ai/blog/ai-in-mineral-exploration/)

### Inferences
- "Discovery" in AI-exploration marketing spans a ladder: a new target, a drill intercept, a "mineral system," a resource estimate (JORC or NI 43-101) and finally a mine decision. In this research only KoBold–Mingomba sits near the top, and its pre-KoBold history (see Gaps) means AI's marginal contribution is debatable. Earth AI's claims are real drill intercepts but have no published JORC resources that I found.
- KoBold's business advantage looks as much like capital (more than $1 B raised) plus aggressive, data-rich drilling as like algorithms. Its own framing ("discovery infrastructure") is consistent with that.
- Gold- and REE-specific AI discoveries that are verified and resource-backed are notably absent from the evidence found. The flagship cases are copper (KoBold), Mo/Pd/Au early-stage (Earth AI) and uranium (Fleet partners).

### Gaps
- **Mingomba history:** Background (unverified this session) says Mingomba was drilled by earlier operators before KoBold acquired it in 2022, so KoBold's role was re-interpretation plus step-out drilling. Fetching an article on this (africa-legal.com) failed. The report writer should frame this cautiously or verify it.
- KoBold has published no JORC or NI 43-101 compliant resource for Mingomba that I found; the 247 Mt @ 3.64% Cu figure is a company estimate.
- **OZ Explorer Challenge drilling outcomes:** No public report was found on whether the 2019 crowd-sourced targets were drilled or what they hit. OZ Minerals was acquired by BHP in 2023 (background, unverified this session), so follow-up reporting may never surface.
- **Not researched this session:** GoldSpot Discoveries' current status (rebrand or acquisition), VerAI, Minerva Intelligence, and BHP/Rio/Barrick/Newmont AI programs.
- **Fleet Space corporate status:** Not verified. The brief's suggestion that "GoldSpot is now Fleet Space?" was not confirmed by any source found.

## 4. Government national-scale prospectivity models (Geoscience Australia, USGS)

### Takeaway
Geoscience Australia has published open national mineral-potential maps (carbonatite REE, IOCG, sediment-hosted base metals, alkaline-rock REE). USGS works through Earth MRI data collection plus the CriticalMAAS ML program (with DARPA and ARPA-E) and the tri-national (US–Canada–Australia) Zn-Pb models. These are public screening layers validated retrospectively, not drill-proven targeting tools.

### Cited Findings
- **GA national maps:** Geoscience Australia's Exploring for the Future program lists national mineral-potential maps for IOCG, carbonatite-related REE, alkaline-rock-related REE and sediment-hosted base metals, intended "as a guide for mineral explorers on the most prospective parts of Australia." — [GA EFTF mineral potential mapping](https://eftf.ga.gov.au/mineral-potential-mapping)
- **GA ongoing work:** Further national assessments, for high-purity silica and other REE mineral systems, are under way via the Critical Minerals R&D Hub. — [data.gov.au: national-scale critical mineral assessments](https://data.gov.au/data/dataset/ee6af570-056e-4e20-87eb-24ea0801c243)
- **Tri-National Critical Minerals Mapping Initiative:** USGS released harmonised national-scale geophysical, geological and mineral-resource grids for the US, Canada and Australia (ver. 1.1, March 2025). These underpin the basin-hosted Pb-Zn prospectivity models. — [USGS data release](https://www.usgs.gov/data/national-scale-geophysical-geologic-and-mineral-resource-data-and-grids-united-states-canada)
- **CriticalMAAS:** A USGS–DARPA–ARPA-E collaboration developing ML tools to speed up critical-mineral assessments, including map digitisation and prospectivity. A 2024 hackathon reproduced national-scale assessments for Zn, Cu and Ni. — [Metal Tech News, Jan 2025](https://www.metaltechnews.com/story/2025/01/22/mining-tech/usgs-leverages-ai-to-achieve-criticalmaas/2108.html); [USGS workshop story](https://www.usgs.gov/news/featured-story/collaborative-workshop-spotlights-machine-learning-accelerate-usgs-critical)
- **USGS status (May 2026):** The *Mining Engineering* review of 2025 activities reports continued deployment and testing of prospectivity-mapping tools, including AI and ML approaches. — [SME Mining Engineering May 2026 PDF](https://me.smenet.org/wp-content/uploads/sites/3/2026/04/MIN_042_057_USGS_Critical_Minerals_Review_May_2026.pdf)
- **USGS assessment approaches:** USGS distinguishes qualitative three-part assessments from quantitative data-driven prospectivity mapping. — [USGS Assessing Mineral Resources](https://www.usgs.gov/programs/mineral-resources-program/science/assessing-mineral-resources)

### Inferences
- The national products are best read as first-pass area selection (reducing search space by about 90% or more) for juniors and governments. Their resolution (km-scale cells or discrete global grids) is far coarser than drill targeting.

### Gaps
- No single USGS "national ML prospectivity model for REE or gold" released in 2023–2026 was found. Searches found program descriptions, the Zn-Pb models and tools in testing.
- GA's IOCG national model details (method, AUC) were not retrieved.

## 5. Large language models and foundation models in geoscience (2024–2026)

### Takeaway
Domain LLMs for geological text (GeoMinLM, QHGeoGPT, K2) and multimodal remote-sensing agents (MineAgent) exist, mostly from Chinese research groups. A 2026 survey says only the text-to-prospectivity pathway has shown end-to-end integration with exploration, and that no foundation model yet exists for gravity, magnetic or EM survey data. I found no documented drilled discovery attributable to an LLM.

### Cited Findings
- **GeoMinLM:** Built on Baichuan-2 and trained on Yunnan geological reports and a mineral-deposit knowledge graph for geological question answering (*Ore Geology Reviews*, 2025). — [ScienceDirect S0169136825001982](https://sciencedirect.com/science/article/pii/S0169136825001982)
- **QHGeoGPT:** A DeepSeek-based model for the Qin-Hang belt using LoRA, retrieval-augmented generation (RAG) and a knowledge graph, evaluated on 1,201 expert questions. — [ScienceDirect S0952197625036838](https://www.sciencedirect.com/science/article/abs/pii/S0952197625036838)
- **K2:** A foundation language model for geoscience knowledge. — [arXiv 2306.05064](https://arxiv.org/pdf/2306.05064)
- **MineAgent:** Uses multimodal LLMs for remote-sensing mineral exploration. — [arXiv 2412.17339](https://arxiv.org/pdf/2412.17339)
- **2026 survey of Earth-science foundation models:** Only geological-text-to-prospectivity has demonstrated end-to-end integration with mineral exploration, and no foundation model exists yet for gravity, magnetic or EM survey data. — [arXiv 2605.12542](https://arxiv.org/pdf/2605.12542)
- **MPM foundation models:** A 2025 Chinese review (*Earth Science*, doi:10.3799/dqkx.2025.190) covers language, visual and multimodal approaches and their challenges. — [earth-science.net](http://www.earth-science.net/en/article/doi/10.3799/dqkx.2025.190). See also a 2026 preprint, "AI for Mineral Exploration: Methods, Foundation Models, and Future Directions." — [Preprints.org 202607.2303](https://www.preprints.org/manuscript/202607.2303)
- **GeoLLM:** A curated community list notes "GeoLLM," a fine-tune on Western Australian exploration (WAMEX) reports, with limited detail. — [GitHub RichardScottOZ list](https://github.com/RichardScottOZ/mineral-exploration-machine-learning)

### Inferences
- The most credible near-term use is mining legacy reports: extracting historical drill intercepts, assays, alteration descriptions and coordinates from scanned company reports (WAMEX, NI 43-101 filings, state archives). This produces training labels and features for MPM, which is also part of what CriticalMAAS targets.

### Gaps
- No peer-reviewed, quantified evidence was found that LLM-derived features improve prospectivity models, or of any LLM-attributed drilled discovery.

## 6. Data fusion workflow (grids, drillholes, uncertainty)

### Takeaway
Practical fusion means harmonising heterogeneous layers onto a common grid or discrete global grid, deriving features from geophysics and geology, and treating drillholes and point occurrences differently from continuous grids. Uncertainty from survey levelling, interpolation, inversion non-uniqueness and label scarcity should be carried through to the final map.

### Cited Findings
- **Discrete global grid:** The tri-national Zn-Pb work integrated public geoscience datasets on a discrete global grid (H3-style hexagonal cells), so heterogeneous national data could be combined across three countries. — [USGS pub 70226879](https://pubs.usgs.gov/publication/70226879); [USGS tri-national data release](https://www.usgs.gov/data/national-scale-geophysical-geologic-and-mineral-resource-data-and-grids-united-states-canada)
- **Petrophysical link:** Petrophysical data (density and susceptibility distributions per rock unit) can be fused into inversion as Gaussian-mixture priors, linking drillhole and rock-property data with grid geophysics. — [arXiv 2002.09515](https://arxiv.org/pdf/2002.09515)
- **Geological models as inversion constraints:** Implicit geological models built from drillhole contacts and orientations can be used directly as constraints on inversion. — [Solid Earth 15:63](https://se.copernicus.org/articles/15/63/2024/)
- **Uncertainty-aware evaluation:** The 2026 review stresses uncertainty-aware evaluation and geological reliability in deep-learning MPM. — [MDPI Minerals 2026](https://www.mdpi.com/2075-163x/16/10/1066)

### Inferences
- Background (unverified this session), standard practice:
  - Reproject everything to one CRS (UTM or equal-area for national work).
  - Level and micro-level airborne lines, and merge surveys with overlap-based shifts.
  - Derive features: RTP or analytic signal, tilt derivative, vertical gradients, worms or edge detection, and distance-to-structure or distance-to-contact rasters.
  - Composite drillhole assays to fixed lengths and use them as 3D labels, or as maximum-value 2D projections.
  - Use spatial block cross-validation.
- A common leakage path is feature grids smoothed over the very deposit locations used as labels (for example, geochemical anomaly grids interpolated from the deposits' own samples).

### Gaps
- No single authoritative source was retrieved that documents an end-to-end gridding, levelling and feature-engineering protocol for gold or REE MPM.
- No quantitative study was found on how much levelling or gridding choices change prospectivity outputs.
