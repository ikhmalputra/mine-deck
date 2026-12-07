# Few-label mineral prospectivity methods and honest validation (gold ~30-60 labels, REE ~0-20 labels, Peninsular Malaysia, ~2.8 km grid)

Provenance note: this session ran about 14 web calls. Several paper pages (Springer, ScienceDirect, MDPI PDF, Research Square) could not be read in full. Claims below come from search-result summaries, not full texts, unless stated. Items marked [computed] are my own arithmetic. Items under "Inferences" are engineering judgement, not sourced facts.

## Knowledge-driven methods (fuzzy gamma, index overlay, expert weights) and hybrids

### Takeaway
With zero or near-zero labels, expert-weighted fuzzy or index overlay is the standard fallback, and literature reports it can beat data-driven models when data are insufficient. Hybrid means using data-driven results to set weights, or the reverse. I found no source giving a fixed protocol for documenting expert weights.

### Cited Findings
- Knowledge-driven weighting of predictor maps is typically used in data-poor greenfield terrain where documented occurrences are lacking (Carranza 2008 cited) — [JCU repository paper](https://researchonline.jcu.edu.au/88349/1/88349.pdf)
- Hybrid methods use data-driven results to allocate weights in the knowledge-based method, or vice versa — [Shahroud JME article](https://jme.shahroodut.ac.ir/article_2358_66af45735f84fa61e533298163eaa9cf.pdf)
- One case study found that when data are insufficient, knowledge-driven fuzzy logic usually gave a better result — [Springer s11053-018-9428-x](https://link.springer.com/article/10.1007/s11053-018-9428-x) (as relayed by search summary; not read in full)
- A knowledge-based Cu study set normalized layer weights from expert decision makers and applied sum and gamma operators; gamma also gave acceptable orogenic-gold targets — [IOS Press IFS-151967](https://content.iospress.com/doi/10.3233/IFS-151967); [Shahroud JME](https://jme.shahroodut.ac.ir/article_2358_66af45735f84fa61e533298163eaa9cf.pdf)
- Carranza (2021) introduced a weighted fuzzy algebraic sum operator for uranium in British Columbia (a sibling of gamma, not gamma) — [Springer 12145-022-00803-w listing and related search](https://link.springer.com/article/10.1007/s12145-022-00803-w) (weak match; verify)

### Inferences
- Method sketch (standard, unsourced here): rescale each layer to 0-1 with a monotone fuzzy membership; fuzzy gamma = (algebraic sum)^g x (algebraic product)^(1-g), g about 0.7-0.9 for "mineral systems" layers. Data need: none for labels. Few labels: works at zero. Failure modes: weights are opinion; gamma is not calibrated to a probability; layers that are correlated get double counted. Rust size: about 50 lines.
- For REE with 0-20 labels: use expert fuzzy overlay as the headline map, and use the few known sites only as a check (capture rate in top X%), never as tuning targets beyond a coarse sensitivity sweep.
- Document weights as a table: layer, mineral-system role (source/pathway/trap/preservation), membership function breakpoints, weight, one-line geological justification, citation, who set it, date. Publish a sensitivity run (perturb weights +-30%, report rank stability of top 10% area).
- Hybrid recipe for the engine: prior = expert score; likelihood = L2 logistic on labels with the expert score as a fixed offset or a feature. With very few labels the posterior stays near the prior, which is the desired behaviour.

### Gaps
- No source found that prescribes a formal expert-elicitation protocol (e.g. AHP consistency checks) specific to prospectivity. Carranza's own gamma papers were not retrieved.

## Weights of evidence (WofE)

### Takeaway
WofE is the classic small-label method but its variances are unreliable with few deposits and it breaks when layers are conditionally dependent. Test dependence (omnibus test) or drop to logistic regression, which handles overlap better.

### Cited Findings
- Agterberg and Cheng (2002): under conditional independence the area-weighted sum of posterior probabilities equals the number of deposits, which gives an overall ("omnibus") test — [ArcSDM documentation](https://www.ige.unicamp.br/sdm/ArcSDM31/documentation/CI_Agterberg.pdf)
- WofE estimates may be unreliable when deposit counts are small, because asymptotic theory does not apply (Phatak and Fu) — [Springer BF01782111 listing](https://link.springer.com/doi/10.1007/BF01782111) (as relayed by search summary)
- Applying WofE without conditional independence corrupts predicted probabilities and their rank transforms (Schaeben and Semmler) — search-result summary of [WofE literature](https://www.ige.unicamp.br/wofe/documentation/wofeintr.htm)
- Deng (2009): under conditional dependence, WofE weight variances understate true uncertainty; conditional-dependence-adjusted WofE (CDAWE) was proposed — [Springer s11053-009-9101-5](https://link.springer.com/doi/10.1007/s11053-009-9101-5)
- In Lawley et al. 2022 (Zn-Pb MVT/CD), baseline WofE using only regional geophysics scored AUC 0.787 (MVT) and 0.870 (CD) vs gradient boosting 0.983 and 0.991 on the test set — [USGS summary](https://pubs.usgs.gov/publication/70226879). Caveat: split type and negative selection not confirmed by me.

### Inferences
- Implementation about 80 lines (binary layer, W+, W-, contrast, variance). With 30 gold labels, a class with 2-3 deposits gives a contrast with huge variance; require studentized contrast above about 1.5-2 before using a class. Failure mode: many overlapping layers produce posterior inflation. Logistic regression with L2 is the in-engine alternative and already handles dependence.
- Generalised/weighted WofE (fuzzy weights) was not sourced here; treat as optional.

### Gaps
- Studentized-contrast thresholds and generalised/weighted WofE papers were not retrieved.

## Positive-unlabelled (PU) learning and negative sampling

### Takeaway
PU bagging (random draws of unlabelled cells as pseudo-negatives, many models, averaged score) is the dominant practice in recent work (Lachlan Fold Belt, GSC/GA collaborations). Naive "all unlabelled are negative" causes label crossover. Elkan-Noto and nnPU were not confirmed in mineral applications.

### Cited Findings
- 2025 Natural Resources Research paper: random unlabelled-as-negative sampling creates "label crossover", shrinks predicted positive area and raises variance; proposes recursive relabelling using prior-round prospectivity as class prior; first round assumes SCAR; a graphite study in Canada needed only two iterations — [Springer s11053-025-10510-0](https://link.springer.com/article/10.1007/s11053-025-10510-0) (via search summaries; page not readable)
- Bagging PU with random forest for Cu-Au porphyry and lateritic Ni-Co (Lachlan Orogen, GAN for imbalance) — [ANU Cu-Au](https://researchportalplus.anu.edu.au/en/publications/machine-learning-framework-for-prospectivity-mapping-of-cuau-porp/); [ANU Ni-Co](https://researchportalplus.anu.edu.au/en/publications/lateritic-nico-prospectivity-modeling-in-eastern-australia-using-/); [Springer s11053-024-10423-4](https://link.springer.com/article/10.1007/s11053-024-10423-4)
- Wulong gold 3D study reports bagging PU outperformed commonly used predictors — [Springer s11053-023-10170-y](https://link.springer.com/article/10.1007/s11053-023-10170-y) (summary only)
- Xiong and Zuo (2021, Computers & Geosciences): PU learning for iron with 19 known deposits, ten random draws of unlabelled cells — via [Minerals 16-00886 reference trail](https://mdpi-res.com/d_attachment/minerals/minerals-16-00886/article_deploy/minerals-16-00886.pdf) (search summary)
- 2024 arXiv GFM4MPM treats MPM as imbalanced PU, undersampling unknown sites by similarity to known deposits, with the similarity range as a hyperparameter — [arXiv 2406.12756](https://arxiv.org/pdf/2406.12756)
- Nevada gold PU + random forest with spatial GroupKFold — [Research Square rs-10387437](https://www.researchsquare.com/article/rs-10387437/v1) (title read only; preprint; the "Nevada" attribution came from a search summary)
- General PU reference cited: Bekker and Davis 2020 — via search summary of [ANU Cu-Au study](https://researchportalplus.anu.edu.au/en/publications/machine-learning-framework-for-prospectivity-mapping-of-cuau-porp/)

### Inferences
- Engine fit: bagging PU is cheap to add to existing logistic regression: for b in 1..B draw N_neg unlabelled cells outside a buffer around positives (buffer >= spatial autocorrelation range, e.g. 2-3 cells = 6-8 km), fit L2, average. Rust size about 60 lines. Failure modes: score depends on N_neg ratio (calibration is arbitrary, use rank); unlabelled cells near undiscovered deposits are false negatives; random negatives place mass where exploration never looked (sampling bias).
- Target-based vs random negatives: no head-to-head source found. Practical choice: draw negatives from the same exploration-access/geology-covered domain as positives, and exclude buffers.
- Elkan-Noto (classifier c = P(labelled|positive) rescaling) gives calibrated probabilities only under SCAR, which fails because mapped gold sites follow roads and old tin-mining access. nnPU needs neural nets; not worth it with 30-60 labels.
- With 0 labels PU is impossible; use knowledge-driven. With 1-20 labels, PU bagging gives high-variance maps; blend with the expert prior.

### Gaps
- No full text read for any PU paper; no confirmed Elkan-Noto or nnPU application in mineral prospectivity; no direct test of target-based vs random negatives.

## Transfer learning and domain adaptation

### Takeaway
Reported transfer successes are between regions of similar metallogenic setting, and mostly CNN-based case studies. Cross-province transfer under differing geology is described as an open problem. I found nothing on ion-adsorption REE transfer from South China to Malaysia.

### Cited Findings
- Huayuan (Hunan) work transferred a CNN from the Minle area after demonstrating similar regional metallogenic backgrounds — [IJDE 2023, 10.1080/17538947.2023.2241432](https://informahealthcare.com/doi/full/10.1080/17538947.2023.2241432) (search summary)
- Few-shot tungsten, southern Jiangxi: data augmentation plus fine-tuning — [Preprints.org](https://www.preprints.org/manuscript/202305.0069/v1/download)
- Transfer learning with random forest for Cu in the Superior Craton, Quebec, to quantify uncertainty — [Polytechnique Montreal 2024](https://publications.polymtl.ca/57570/1/2024_Lauzon_Quantifying_Uncertainty_Improving_Prospectivity_Mapping.pdf)
- 3D deep-zone prediction treated as domain adaptation (shallow source, deep target) — [Minerals 2023](https://mdpi.com/2075-163X/13/4/504)
- Domain-adversarial networks for drilling-to-geophysics adaptation; authors say ore-deposit applications are early stage — [Geosciences 14(7) 183](https://mdpi.com/2076-3263/14/7/183)
- A 2026 survey calls cross-region transfer under non-stationarity a particularly difficult open problem (preprint, not peer reviewed) — [EGUsphere 2026-1293](https://egusphere.copernicus.org/preprints/2026/egusphere-2026-1293/egusphere-2026-1293-manuscript-version3.pdf)
- Malaysian IAC-REE data exist: weathered profiles at five sites (Kedah, Perak, Selangor) with total REE 222-677 ppm; Western Belt granite distribution reviewed — [GSM 2026](https://gsm.org.my/wp-content/uploads/2026/05/02-Fauzi-et-al-30.6.2026.pdf); [Sains Malaysiana 54(11) 2025](https://ukm.my/jsm/english_journals/vol54num11_2025/vol54num11_2025pg%201.html)

### Inferences
- A simple, defensible transfer for the engine is not a trained network but a prior: take South China IAC-REE rules (weathered biotite or two-mica granite, low relief, thick regolith, high bulk REE) as expert membership functions. That is knowledge transfer, not data transfer. Also pool a data-rich gold province only to set feature signs, never magnitudes, because Malaysian orogenic and intrusion-related gold differs in tectonics.
- Avoid naive pooling of Victoria or Yilgarn labels: feature distributions (cover, geophysics coverage) differ; no evidence it helps here.

### Gaps
- No Malaysia-specific gold or REE prospectivity ML paper found; no evidence of South China to Malaysia transfer success; Victoria/Yilgarn transfer to SE Asia not found.

## Synthetic or simulated deposits

### Takeaway
Synthetic data are used mostly for class balance (noise jitter, SMOTE, GAN, VAE). Simulation-derived features (FLAC3D strain, fluid flux) are a separate strand. None of the sources show synthetic deposits fix a label shortage honestly.

### Cited Findings
- Older Kalgoorlie gold study (Brown, Gedeon, Groves) jittered real deposits to raise training patterns from about 50 to 1,000 and reported ROC area rising 0.79 to 0.87 — [ANU repository](https://openresearch-repository.anu.edu.au/items/3bdc1524-da23-4bc4-ad28-c131ace79e19)
- VAE and SMOTE-GAN for Cu in NW India — [EGU25-5044](https://meetingorganizer.copernicus.org/EGU25/EGU25-5044.html)
- Borderline-SMOTE from 3D models with return-risk analysis — [Minerals 2023 (DOAJ)](https://doaj.org/article/a7b8e293e8f449c68cee4af6587ae66d)
- Ore-forming numerical simulation outputs as ML features for Sanshandao-Haiyu gold — [Frontiers 2026](https://www.frontiersin.org/journals/earth-science/articles/10.3389/feart.2026.1770354/full); Jiaojia via FLAC3D — [arXiv 2309.02911](https://arxiv.org/pdf/2309.02911)

### Inferences
- The 0.79 to 0.87 gain is a risk sign: jittered copies of the same deposits leak if copies fall in both train and test. Only valid if the augmentation happens inside each training fold.
- Better use of simulation for this engine: generate synthetic maps with a known planted deposit rule to unit-test the pipeline (does CV recover a known signal; does the permutation test return p about 0.5 for pure noise). That is a test harness, not training data. Rust size about 100 lines.

### Gaps
- No evidence found of simulated deposits improving real-world out-of-region prediction.

## Validation

### Takeaway
Random k-fold is optimistic on clustered deposits; use blocked or leave-cluster-out CV, report prediction-rate (capture in top X% area) with bootstrap bands, and test against a null. With under about 15 positives, the top-10% test has little power unless the model is very good.

### Cited Findings
- Spatial autocorrelation makes standard CV optimistic for spatial AUC; Airola et al. propose spatial leave-pair-out CV — [Data Mining and Knowledge Discovery, 10.1007/s10618-018-00607-x](https://link.springer.com/10.1007/s10618-018-00607-x)
- Preprint (karst bauxite, Kazakhstan, "Spatially honest validation"): reported ROC-AUC 0.984 under random k-fold, about 0.84 under spatial block, about 0.77-0.78 under stricter schemes, and 0.72 (95% CI 0.64-0.80) under leave-one-deposit-cluster-out. Numbers came via a search summary; the page itself returned only a title — [Research Square rs-10387437](https://www.researchsquare.com/article/rs-10387437/v1). Preprint, provisional. Note: the same summary labelled it "Nevada-style"; the fetched title says Kazakhstan bauxite, so the attribution is uncertain.
- 2026 Minerals paper recommends spatial validation plus an applicability-domain check — [MDPI Minerals 16-00886](https://mdpi-res.com/d_attachment/minerals/minerals-16-00886/article_deploy/minerals-16-00886.pdf) (summary only)
- Success-rate curves use training data; prediction-rate curves use test data; y axis is true positive rate, x axis proportion of area (Chung and Fabbri lineage) — [EIS Toolkit docs](https://gispocoding.github.io/eis_toolkit/validation/plot_rate_curve/); [rdrr vignette](https://rdrr.io/github/tabrasel/WetlandTools/f/vignettes/success_rate_curve.Rmd)
- Lawley et al. 2022 report gradient boosting reduces search space by more than 94% at test AUC 0.98-0.99 — [USGS](https://pubs.usgs.gov/publication/70226879). Those are very high values and likely reflect large label counts and easy continental-scale geophysics; do not use as a Malaysia target.
- A 2026 arXiv paper dropped provinces with too few deposits for 5-fold — [arXiv 2606.13695](https://arxiv.org/pdf/2606.13695)

### Binomial power table [computed]
Null: a random map captures a fraction p of positives when you flag the top p of area. Test: one-sided binomial, alpha 0.05. Hits needed (k) and power if the true capture is 50% or 35% in top 10% (p=0.10) or top 20% (p=0.20) of area. Assumes independent positives (clustered deposits make this optimistic).

| Positives n | Top % area | Min hits for p<0.05 | Power if true capture 50% | Power if true 35% |
|---|---|---|---|---|
| 5 | 10 | 3 | 0.50 | 0.24 |
| 10 | 10 | 4 | 0.83 | 0.49 |
| 15 | 10 | 5 | 0.94 | 0.65 |
| 20 | 10 | 5 | 0.99 | 0.88 |
| 30 | 10 | 7 | 1.00 | 0.94 |
| 60 | 10 | 11 | 1.00 | 1.00 |
| 10 | 20 | 5 | 0.62 | 0.25 |
| 20 | 20 | 8 | 0.87 | 0.40 |
| 30 | 20 | 11 | 0.95 | 0.49 |
| 60 | 20 | 18 | 1.00 | 0.83 |

Reading: with 5-10 REE positives you can only show a model beats random if it captures about half of them in the top 10% (about 4 of 10). With 30 gold labels, 7 of 30 in top 10% already rejects random at 5%. Grid size [computed]: 2.8 km cells are about 7.8 km2; Peninsular Malaysia about 132,000 km2 gives about 17,000 cells; top 10% is about 1,700 cells; 30-60 gold labels are about 0.2-0.35% of cells (labels may share cells, which reduces the effective n).

### Inferences
- Report in this order: (1) prediction-rate at 10% and 20% area with 95% bootstrap CI over positives (resample test positives; for clustered labels resample clusters); (2) permutation test: shuffle labels among eligible cells in a spatially restricted way (cluster-preserving, e.g. shift or rotate label clusters, or keep the number per block) and recompute capture; (3) leave-one-cluster-out as the headline, blocked k-fold as secondary; (4) AUC only as a secondary number, because with 30 positives and thousands of unlabelled cells the unlabelled "negatives" include undiscovered deposits and AUC bounds are unreliable.
- Buffered leave-one-out: exclude training cells within the autocorrelation range of the held-out positive. Pick buffer from the empirical variogram of residuals or from label clustering distance, not by default.
- Cut-the-rule test (your workflow): drop each layer and check capture falls; run the pure-noise synthetic map and check capture stays near the null.
- Never tune hyperparameters on the same folds you report; use nested or fix L2 strength a priori for n under 20.

### Gaps
- No source found on a standardised "capture efficiency" definition; Chung and Fabbri primary papers not read. The permutation-null-with-spatial-structure method has no cited prospectivity source here.

## Uncertainty display

### Takeaway
Bootstrap or ensemble spread is the usual route and is easy for logistic regression. Show the mean score and a spread (SD or 5-95 range) together, and mark high-score low-spread cells as robust targets.

### Cited Findings
- Bootstrap plus naive Bayes ensemble to measure training-site selection uncertainty — [Springer s11053-021-09891-9](https://link.springer.com/doi/10.1007/s11053-021-09891-9) (summary)
- Bayesian CNN with Monte Carlo dropout for gold, western Henan: separates data and model uncertainty, reports mean, variance, entropy; high prospectivity with low uncertainty marks robust targets; data uncertainty contributed more than model uncertainty — [GMD 19, 8755 (2026)](https://gmd.copernicus.org/articles/19/8755/2026/)
- Logistic regression applied to each sample of perturbed input layers to propagate evidence uncertainty (iron) — [AGU abstract](https://ui.adsabs.harvard.edu/abs/2019AGUFMPA41E1151Y)
- Ensemble LASSO, Ridge, Elastic Net for VHMS — [Springer s11053-022-10133-9](https://link.springer.com/10.1007/s11053-022-10133-9)
- Zuo et al. 2021 classify MPM uncertainty sources (geological model, predictor data and others) — [JCU repository](https://researchonline.jcu.edu.au/70103/); [Springer 11053-021-09871-z](https://dx.doi.org/10.1007/s11053-021-09871-z)

### Inferences
- Bootstrap logistic: B=200 resamples of positives (cluster bootstrap) and negatives; per cell store mean, SD, 5th and 95th percentile; add a rank-stability map (fraction of bootstraps with cell in top 10%). About 40 lines. Bayesian logistic (Laplace approximation from the L2 Hessian) is cheaper than MCMC and gives a posterior SD; it understates uncertainty from wrong labels, so keep the bootstrap as primary.
- Add a third layer: extrapolation or applicability mask (cells whose layer values are outside the training range), as recommended by the 2026 Minerals paper.

### Gaps
- No source found comparing bootstrap vs Bayesian logistic calibration for few-label MPM.

## Reviews and what a 2.8 km grid with few layers can and cannot support

### Takeaway
Reviews stress uncertainty, no standard workflow, and the need for deposit-model-driven predictors. The Lawley GSC/GA/USGS programme uses large label sets and gradient boosting; its success does not transfer to 30 labels.

### Cited Findings
- No canonical methodology or SOP; workflow choices add uncertainty (Yousefi and colleagues, NRR 2024) — [Springer s11053-024-10322-8](https://link.springer.com/article/10.1007/s11053-024-10322-8) (summary)
- Zuo et al. 2021 review of MPM uncertainty types and mitigation — [JCU repository](https://researchonline.jcu.edu.au/70103/)
- Lawley et al. 2022 used public datasets from Canada, the US and Australia on a discrete global grid system, with surface-wave tomography and satellite gravity derivatives as paleo-tectonic proxies — [USGS](https://pubs.usgs.gov/publication/70226879) (Ore Geology Reviews 141, DOI 10.1016/j.oregeorev.2021.104635)
- The Lawley GSC/GA/USGS Ni-Co work flagged few positives and choosing negatives as the main challenge, and used PU bagging — via [ANU Ni-Co](https://researchportalplus.anu.edu.au/en/publications/lateritic-nico-prospectivity-modeling-in-eastern-australia-using-/)

### Inferences
- Can support: regional ranking of favourable belts and granite or fault domains; a map showing top 10-20% of area that holds a majority of known deposits; relative, not absolute, probabilities.
- Cannot support: deposit-scale targeting (a 7.8 km2 cell is larger than most gold prospects); absolute probabilities from PU or bagged scores; interactions among more than 3-4 layers at 30 positives (rule of thumb of about 10 positives per parameter: 30 labels support about 3 effective parameters, so L2 shrinkage is mandatory); discovering new deposit types; any trained REE model at 0-20 labels beyond a knowledge-driven overlay.
- Practical stack for the Rust engine: (a) expert fuzzy gamma overlay for both commodities; (b) L2 logistic with PU bagging and exclusion buffer for gold, using the expert score as offset; (c) REE: overlay only, with known sites used for capture checking; (d) headline validation: leave-one-cluster-out capture at 10% and 20% area with cluster-bootstrap CI and binomial/permutation p-value; (e) uncertainty: bootstrap mean/SD/top-10% frequency plus extrapolation mask.

### Gaps
- Nykanen, Porwal and Carranza review texts were not retrieved; I could not confirm the exact review recommendations by those authors. The Lawley 2022 full text (negative sampling and validation split) was blocked (HTTP 403).
