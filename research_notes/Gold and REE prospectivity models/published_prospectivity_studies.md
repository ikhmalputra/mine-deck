# Published gold and REE prospectivity studies: Malaysia, SE Asia, South China IAC

Scope note: this pass used web search snippets and a few fetches. Most publisher full texts (Springer, MDPI, De Gruyter) returned 403, 405 or redirects. Almost all numbers below come from abstracts or search summaries. No table or page reference could be read. Fields marked "not retrieved" are unknown, not zero. No like-for-like [computed] conversion was possible, because no study reported % of deposits in top X% of area.

## 1. Malaysian studies (Peninsular Malaysia first)

### Takeaway
Only two Malaysian gold prospectivity papers were found (both Kelantan, both UPM, both GIS-statistical). They report AUC-style "accuracy" of 62.67% to 81%. Validation design, deposit counts and data sources were not retrievable, so none can be called honest or inflated yet. No Malaysian REE prospectivity model was found.

### Cited Findings
- Yusoff, Pradhan, Manap, Shafri (2015), "Regional gold potential mapping in Kelantan (Malaysia) using probabilistic based models and GIS", Open Geosciences 7(1), DOI 10.1515/geo-2015-0012. Commodity gold; area Kelantan; evidence: lithology, faults, geochemical and geophysical data; methods: frequency ratio (FR) and weights of evidence (WofE); validation: ROC/AUC against known gold deposits; reported: FR 80%, WofE 74% (abstract-level, stated as "accuracy"). Deposit count, cell size, split method: not retrieved. — [DOAJ record](https://doaj.org/article/75b7be91b4284f6382b59b9569cfca5c)
- Yusoff (UPM thesis, 2015), "Gold potential mapping using bivariate and multivariate statistical models in GIS at Gua Musang, Malaysia": evidential belief function (EBF) 81% prediction accuracy; logistic regression (LR) 62.67%; lithology most influential, then Cu, W, fault, K, Pb. Deposit count and split: not retrieved. — [UNISZA/UPM record](https://cendekia.unisza.edu.my/neuaxis-e/Record/upm-65490/Description)
- Ghasemi, Pradhan, Jena (2018), ASTER and Landsat 8 alteration mapping at Selinsing gold mine, NW Pahang (Raub-Bentong Suture). This is alteration mapping (band ratios, PCA), not a prospectivity model. It checked against field and XRD, with no AUC. Notes dense vegetation and cloud limit results. — [Springer s12524-018-0776-0 (via search summary)](https://link.springer.com/article/10.1007/s12524-018-0776-0)
- Pour and Hashim: PALSAR lineament analysis, Bentong-Raub Suture Zone (ISPRS Archives XLI-B8, 2016): trends N-S, NNE-SSW, NE-SW, NW-SE; gold linked to fault intersections and shear zones. Structural mapping only, no deposit-based score. — [ISPRS 2016](https://isprs-archives.copernicus.org/articles/XLI-B8/409/2016/)
- Pour and Hashim: PALSAR plus ASTER fusion, eastern Central Belt (ISPRS Annals II-2-W2, 2015): geological mapping, no prospectivity score. — [ISPRS 2015](https://isprs-annals.copernicus.org/articles/II-2-W2/105/2015/)
- JMG has a second edition of "REE Exploration Guidelines" covering IAC-REE as a strategic resource (Geological Society of Malaysia item; date not verified). — [GSM PDF](https://gsm.org.my/wp-content/uploads/2026/08/GN-1-5.8.2026.pdf)

### Inferences
- Both Kelantan papers use the same group, same era (2015) and same method family. Score definitions ("accuracy") look like AUC on a single deposit set. If validation reused training deposits it is a success rate, not a prediction rate. This is unconfirmed.
- Their layers (lithology, fault, stream geochemistry, geophysics) imply JMG-type data. Not confirmed.

### Gaps
- Deposit counts, cell size, train/test split, data provider (JMG or not), and whether deposit lists were published: not retrieved for any Malaysian paper. Open the Open Geosciences PDF (open access) or UPM eprint 46113 / 65490 directly.
- No Malaysian REE prospectivity model found. No Pahang/Central Belt prospectivity paper with a scored model found.

## 2. SE Asia (Indonesia, Philippines, Vietnam, Laos, Thailand, Myanmar, Cambodia)

### Takeaway
Philippines (Baguio, Catanduanes) is the best-documented, with Random Forest compared to WofE, EBF and LR, but exact scores were not retrievable. Indonesia has a West Java WofE study. Nothing found for Vietnam, Laos, Thailand, Myanmar REE or Cambodia.

### Cited Findings
- Carranza and Laborte (2015), Baguio gold district, Philippines, Ore Geology Reviews, DOI 10.1016/j.oregeorev.2014.08.010: Random Forest vs WofE, evidential belief, logistic regression; RF success-rate superior to all three; RF prediction-rate better than WofE and about equal to EBF and LR; RF sensitivity to different non-deposit training sets tested. Counts, layers, AUC values: not in abstract. — [JCU repository](https://researchonline.jcu.edu.au/40027/)
- Carranza and Laborte also applied RF to Catanduanes Island (Philippines); no numbers retrieved. — [search summary, Springer s11053 listing](https://link.springer.com/doi/10.1007/s11053-015-9268-x)
- West Java, Indonesia: WofE gold study with lineaments, host rocks, heat sources, alteration; 107 gold occurrences (search summary; citation and score not retrieved). — [UGM journal listing](https://journal.ugm.ac.id/jag/article/download/26980/16618)
- Bangka (Indonesia): Sentinel-2 study of REE-bearing tailings and an ion-adsorption clay study are listed; no prospectivity score. — [Lemigas listing](https://journal.lemigas.esdm.go.id/index.php/LPMGB/article/view/2169)
- Sanematsu et al. on ion-adsorption REE in Southeast Asia is the key regional geology reference (content not verified). — [GSJ GEOLIS](https://gbank.gsj.jp/geolis/geolis_link/201120217/en)

### Inferences
- The RF-vs-WofE ranking by success rate and prediction rate in Baguio is a within-district, random-split result in the usual Carranza design. Treat as inflated relative to leave-cluster-out until the paper is read.

### Gaps
- Searches found nothing for Vietnam, Laos, Thailand, Cambodia gold prospectivity, nor Myanmar (Kachin) REE prospectivity. This may be a search limit, not absence.

## 3. South China ion-adsorption clay (IAC) REE

### Takeaway
No scored IAC prospectivity model with AUC was confirmed. The nearest items are a stream-sediment geochemical delineation (Han et al.), a regolith-hosted REE CNN+GAN paper (Li et al. 2022), and a tungsten model in the same Jiangxi area.

### Cited Findings
- Han et al. (2022/2023), "Delineating preliminary prospective areas of ion-adsorption rare earth deposits with stream sediments geochemical mapping in South China", Journal of Asian Earth Sciences 243: 5,244 stream sediment samples, 76-element regional geochemical mapping; more than 95% of IAREDs sit in granitic REE anomalies; difficulty separating LREE from HREE deposits. No AUC. — [Peeref/AMiner search summary](https://www.aminer.org/pub/63c204a790e50fcafd33a3c2/delineating-preliminary-prospective-areas-of-ion-adsorption-rare-earth-deposits-with-stream)
- Li et al. (2022), "Mapping prospectivity for regolith-hosted REE deposits via convolutional neural network with generative adversarial network augmented data", Ore Geology Reviews 142, 104693: CNN on geological, geochemical, geomorphological data, GAN-augmented. Study area, counts and AUC: not retrieved. — [AGRIS/search summary](https://agris.fao.org/search/en/records/687a71db57862e55fc7a97d9)
- Sun et al. (2020), Minerals 10(2): southern Jiangxi, tungsten (not REE), 118 occurrences, 8 layers, RF/SVM/ANN/CNN, 10-fold cross-validation (a random split); CNN accuracy 92.38%, RF 87.62%; RF picked for highest AUC (value not in abstract). — [AGRIS record](https://agris.fao.org/search/en/records/687a71db57862e55fc7a97d9)
- Review of IAC exploration in South China (China Geology 2018) says high-resolution remote sensing supports rapid survey. — [China Geology](http://en.cgsjournals.com/article/doi/10.31035/cg2018022?viewType=HTML)
- Non-China comparison: a 2025 EGUsphere preprint on REE prospectivity in South Australia reports 86% of known REE deposits in the top 2% of area; published in GMD 19 (2026) as DEEP-SEAM, semi-supervised. Not IAC. — [GMD 2026](https://gmd.copernicus.org/articles/19/2593/2026/)

### Inferences
- IAC models in China rely on dense 1:200,000 stream-sediment geochemistry (76 elements) and granite maps. Malaysia's equivalent coverage is a likely gap. Not confirmed from Malaysian sources.
- Random k-fold (Sun et al.) with clustered occurrences leaks space; their 92% and 87% are likely inflated.

### Gaps
- No exact AUC for any IAC REE model. Code or data release: none confirmed for any study above.

## 4. Honesty ranking and comparison with mine-deck (5/32 top 10%, 12/32 top 20%, blocked leave-cluster-out)

### Takeaway
No retrieved study reports a spatially blocked score, and none reports % deposits in top X% of area, so no honest like-for-like comparison is possible from this pass. mine-deck's blocked result is stricter than anything found.

### Cited Findings
- mine-deck: 5/32 = 15.6% [computed] in top 10% area; 12/32 = 37.5% [computed] in top 20% area (from the task brief).
- Only comparable top-X% figure found: 86% of REE deposits in top 2% area, South Australia (GMD 2026), validation design not checked, not Southeast Asia. — [GMD 2026](https://gmd.copernicus.org/articles/19/2593/2026/)

### Inferences
- Likely inflated or unverified: Yusoff 2015 (80%, 74%), Yusoff thesis (81%, 62.67%), Sun 2020 (random 10-fold). AUC and "accuracy" from same-region deposit sets typically reward spatial clustering.
- Cannot be called honest: all others, as the split design was not read.
- None of the Malaysian papers is known to have published its deposit list or code.

### Gaps
- Read full texts of Yusoff 2015, Carranza and Laborte 2015, Li 2022, Han 2022 to fill counts, cell size, split design, and scores. Check for ICDD/JMG data statements and supplementary deposit lists.
