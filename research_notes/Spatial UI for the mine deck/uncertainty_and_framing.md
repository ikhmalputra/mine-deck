# Uncertainty visualisation and plain-language decision framing for a mining-exploration deck

Method note: ~17 web calls, mostly search snippets plus two page fetches (Wilke chapter; one failed fetch). Most items below rest on abstracts and secondary summaries, not full papers. Items marked (snippet) were not checked in full text. Effect sizes are given only where a source stated them.

## 1. Map techniques: which work in user studies, which mislead

### Takeaway
Evidence is thinner than the technique list suggests. The best-supported map findings: showing uncertainty usually helps accuracy and does not slow people down; value-suppressing palettes make people weigh uncertainty more; ensembles (many draws) are read more accurately than summary shapes, but each has its own bias. There is no consensus that every uncertainty display helps decisions.

### Cited Findings
- Systematic review of geospatial uncertainty-visualisation user studies: most studies found uncertainty display affects task performance; accuracy gains are common; speed results are inconsistent but display does not clearly slow people; no consensus that it always helps decision-makers (secondary summary of the 2017 review, snippet) — [Penn State GEOG 486 summary](https://courses.ems.psu.edu/geog486/node/907); review itself: [Kinkeldey et al. 2017, CaGIS](https://reposit.haw-hamburg.de/handle/20.500.12738/13450)
- Earlier review: most uncertainty-visualisation work proposes new depictions and few evaluate them empirically; authors urge task-centred evaluation. — [Kinkeldey, MacEachren, Schiewe 2014, Cartographic Journal](https://repos.hcu-hamburg.de/handle/hcu/758?locale=en)
- A 2022 review argues uncertainty-visualisation reviews rarely give tried-and-tested rules. — (snippet via) [NHESS 2022 aftershock-forecast study](https://nhess.copernicus.org/articles/22/1499/2022/nhess-22-1499-2022.pdf)
- Value-Suppressing Uncertainty Palettes (VSUP, CHI 2018): give the data a wide colour range when uncertainty is low and a narrow range when high. A crowdsourced study found that, compared with a traditional bivariate map, VSUP led people to give uncertainty more weight in decisions. Stated claim: more cautious decisions under high uncertainty. (abstract-level) — [Tableau Research page](https://www.tableau.com/research/publications/value-suppressing-uncertainty-palettes); [CMU DIG page](https://dig.cmu.edu/publications/2018-vsup.html)
- Same source states the problem VSUP targets: bivariate maps that use two separate visual variables for value and uncertainty suffer channel interference and are hard to read. — [Tableau Research](https://www.tableau.com/research/publications/value-suppressing-uncertainty-palettes)
- Hurricane-forecast study (Padilla, Ruginski, Creem-Regehr 2017): salient visual features of both ensemble and summary displays sway judgement. Summary shapes (e.g. a cone) can be misread as showing size or intensity. In ensembles, people may overweight individual members. — [Padilla et al. 2017, Cognitive Research](https://link.springer.com/10.1186/s41235-017-0076-1)
- Same line of work: summary displays cause more misinterpretation than ensemble displays (Ruginski et al., cited; 2016 paper not retrieved); sources agree the right display depends on the task. — [Padilla et al. 2017](https://link.springer.com/10.1186/s41235-017-0076-1)
- Hypothetical outcome plots (HOPs; animated single draws): beat error bars and violin plots for judgments about two or three quantities (e.g. reliability of ordering). For one quantity, accuracy was similar across displays. — [Hullman, Resnick, Adar 2015, PLOS ONE](https://pmc.ncbi.nlm.nih.gov/articles/PMC4646698)
- HOPs help untrained viewers judge trends in noisy data; smooth transitions between draws make probabilities harder to judge, so use very fast transitions or fade styles; make sure the shown draws are representative; HOPs do not work in print but suit screens and live presentation. — [Wilke, Fundamentals of Data Visualization, ch. on uncertainty](https://clauswilke.com/dataviz/visualizing-uncertainty.html) (citing Kale et al. 2018)
- Another study found designs that give the least-biased effect-size estimates are not the same designs that give the best decisions. — (snippet) [HOPs project/Kale et al. search result](https://pmc.ncbi.nlm.nih.gov/articles/PMC4646698)
- Transparency as the uncertainty channel on a colour map was one of three designs tested in a 2022 aftershock-forecast study (result not retrieved). — [NHESS 2022](https://nhess.copernicus.org/articles/22/1499/2022/nhess-22-1499-2022.pdf)
- Wilke on confidence strips / explicit confidence distributions: they convey how probable values are, but readers cannot locate where a given confidence level ends and draw wrong conclusions. — [Wilke](https://clauswilke.com/dataviz/visualizing-uncertainty.html)

### Inferences
- For the prospectivity map (200 weight draws), the best-supported options are (a) a VSUP-style palette where low-confidence cells wash out, and (b) a short fast HOP animation of a few dozen draws, plus a static "how often is this cell in the top class" map (probability-of-exceedance). Both are my inference from the sources above; no study tests them on prospectivity maps.
- Blur/fuzziness, hatching, glyphs, contour bands, small multiples: I found no user-study evidence in this pass. Treat any claim about them as opinion. Small multiples of draws are, in effect, a static HOP; plausible but untested here.
- Risk (opinion, consistent with Padilla): a single "uncertainty" overlay can be read as a size or severity signal. Label what the overlay means in words on the map.
- Because accuracy-optimal and decision-optimal displays differ, test with a decision task ("which target do you drill first?"), not only a read-the-value task.

### Gaps
- Full text of the VSUP paper (sample size, effect sizes, whether it hurt value-reading accuracy) not retrieved; the first arXiv fetch returned the wrong paper.
- No user-study evidence found for blur, hatching/texture, glyphs, contour bands, or bivariate colour vs VSUP in geology or mineral prospectivity.
- No mineral-prospectivity-specific study on ensemble animation.

## 2. 3-D techniques: block models and geological surfaces

### Takeaway
I found little user-study evidence for 3-D uncertainty displays in geoscience. What exists argues for showing many realisations, not one, and notes users of conditional simulation often look at a single draw. Practical 3-D choices (opacity by confidence, P10/P50/P90 shells) are untested in what I retrieved.

### Cited Findings
- Geostatistical simulation produces tens to thousands of equally probable models. — [GMD 2023 paper context](https://gmd.copernicus.org/articles/16/289/2023/gmd-16-289-2023.html) (snippet)
- Srivastava (1994): many new users of conditional simulation work with only one realisation and ignore the others; he proposed dynamic displays of changing models. — [AAPG abstract 1994](https://www.searchanddiscovery.com/abstracts/html/1994/annual/abstracts/0264a.htm) (snippet)
- A study of adjacent vs coincident uncertainty displays for well design, with 123 geology graduate students and accuracy of decisions as the measure. It notes empirical assessment of uncertainty visualisation for decisions was limited to 2-D map data. — [HAL record](https://hal.archives-ouvertes.fr/insu-00593625) (snippet; result direction not retrieved)
- A 2020 web experiment found different types of interpretation uncertainty are rarely communicated, and when used are often not understood. — [Springer 2020](https://link.springer.com/10.1007/s41651-020-00071-6) (snippet)
- A 2025 arXiv paper proposes VR interactions for geological uncertainty analysis. — [arXiv 2504.09355](https://arxiv.org/abs/2504.09355v1) (snippet; proposal, not a validated finding)

### Inferences
- The conditional-simulation "flicker" idea is the 3-D version of HOPs. The HOP evidence (section 1) supports it for judging ranges; Srivastava supports it as a fix for single-draw reliance. Apply the HOP cautions: fast cuts, representative draws, screen only.
- Opacity by kriging variance is the 3-D cousin of the transparency channel; no evidence retrieved on whether lay viewers read faded blocks as "less ore" or "less sure". Opinion: likely both. Pair with a legend in words.
- Kriging variance depends on data spacing, not on grade. A non-expert may read "low variance" as "high grade". Opinion; state it in the UI.

### Gaps
- Computers & Geosciences or Mathematical Geosciences papers on visualising block-model or surface uncertainty were not found. No user study of isosurfaces at P10/P50/P90.
- No study on lay comprehension of kriging variance.

## 3. Number techniques: ranges, quantile dotplots, fan charts, frequencies, calibrated words

### Takeaway
Strongest evidence of the whole brief: show counts of outcomes (quantile dotplots, icon arrays, natural frequencies), give numeric ranges not vague caveats, and attach numbers to verbal probability words. Trust cost of showing a numeric range is small.

### Cited Findings
- Quantile dotplots (CHI 2016): reduced variance of probability estimates by about 1.15x vs density plots and raised user confidence; authors recommend low-density dotplots. — [Kay et al. 2016, UW IDL](https://idl.uw.edu/papers/when-ish-is-my-bus)
- Decision follow-up (Fernandes et al. CHI 2018): quantile dotplots with 50 outcomes gave better, more consistent bus-catching decisions than no uncertainty; expected payoff 97% of optimal. — [Hullman lab page](https://www.hullmanlab.northwestern.edu/paper%20discrete-outcome/2018/01/01/uncertainty-bus.html)
- Wilke: use a small to moderate number of dots; too many read as a continuum. Frequency framing (waffle/grid charts) makes probability tangible; a bar or single dot does not. Error bars are misread as min/max ("deterministic construal"); graded error bars reduce this but add clutter. State what any bar represents. Confidence intervals are often misread. — [Wilke](https://clauswilke.com/dataviz/visualizing-uncertainty.html)
- Ibrekk and Morgan (1987): of nine displays tested on nontechnical people, a cumulative distribution function alone could badly mislead on the mean; suggested a CDF above a PDF on one shared axis with the mean marked. — [Risk Analysis 1987](https://econpapers.repec.org/RePEc:wly:riskan:v:7:y:1987:i:4:p:519-529)
- Spiegelhalter, Pearson, Short (Science 2011): probabilities are hard for lay audiences; best visual depends on goal, context, audience. Fan-chart details not verified. — [Science 2011](https://ui.adsabs.harvard.edu/abs/2011Sci...333.1393S)
- Natural frequencies: broad consensus they improve Bayesian reasoning; icon arrays add benefit beyond natural frequencies for doctors and patients. — [Editorial 2015](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC4667080/); [Review, PubMed 25873904](https://pubmed.ncbi.nlm.nih.gov/25873904)
- Trust cost: five experiments (n=5,780, including a BBC News field test). Showing a numeric range cost little trust; a long verbal caveat cost more. Uncertainty was perceived. A follow-up found bare statements that uncertainty exists, without numbers, can lower trust in the number and its source. — [van der Bles et al. 2020 PNAS](https://pmc.ncbi.nlm.nih.gov/articles/PMC7149229); [Winton Centre](https://wintoncentre.maths.cam.ac.uk/projects/communicating-uncertainty)
- IPCC words: "very likely" is defined as above 90%, but lay readers do not hear it that way (24 countries, 17 languages). Adding the numeric range next to the word reduces misunderstanding (reported 40% vs 27% mean consistency with bracketed guidelines). — [Budescu et al. 2014 Nature Climate Change](https://link.springer.com/10.1038/nclimate2194); [Budescu IPCC Oslo 2016](https://www.ipcc.ch/site/assets/uploads/2016/02/Budescu_IPCC_Communication_Meeting_OSLO_February_2016.pdf)
- Forecasts with uncertainty gave better weather decisions than deterministic ones, and increased trust in the forecast. — [Joslyn and LeClerc 2012 (abstract-level)](https://ams.confex.com/ams/91Annual/webprogram/Paper182589.html)

### Inferences
- Wording for P90/P50/P10 (my proposal, untested): drop the "P" labels in the main view. Say "We are 9 in 10 sure there are at least X ounces" (P90), "about even odds of more or less than Y" (P50), "1 in 10 chance of more than Z" (P10). Always put the numbers beside the words, per Budescu. Show a 50-dot quantile dotplot or a 10-by-10 icon array under it.
- Warning (background knowledge, not sourced here): P90/P10 conventions differ between oil-and-gas (P90 = low case, exceeded with 90% probability) and some mining/statistics usage (P10 = 10th percentile = low). Define the direction once in the UI and test it with a non-expert. Verify against the company's own convention.
- Use "chance of exceeding a threshold" for QA/QC and NPV: "8 in 10 draws give NPV above zero" is a natural frequency. Replace "pass/fail" with pass rate across batches where data allow.
- Fan chart for NPV over time or price is plausible; I did not verify user evidence for fan charts. Opinion.

### Gaps
- No full-text check of the Bank of England fan-chart evidence; no study found on fan charts with lay users.
- No source for the exact P90/P50/P10 mining convention.
- No study found on ounces/tonnes ranges specifically with executives.

## 4. Mining-specific: JORC, NI 43-101, investor decks, value of information

### Takeaway
JORC and sister codes already give a three-step confidence ladder (Inferred, Indicated, Measured). Inferred cannot be turned straight into a reserve. Value-of-information is an established method and the BHP paper frames "is another drill hole worth it" as a maximum justified drilling spend.

### Cited Findings
- JORC 2024 edition exists as a draft dated 1 Aug 2024 in my sources; definitions at clauses 8.12 (Inferred), 8.16 (Indicated), 8.18 (Measured), with the reasonable-prospects test at 8.6. Definitions are aligned with CRIRSCO's June 2024 template; guidance notes are optional, not part of the Code. — [Draft JORC Code 01Aug2024](https://jorc.org/docs/Draft_JORC_Code_01Aug2024_readonly.pdf); [Draft Guidance Note](https://www.jorc.org/docs/Draft_JORC_Guidance_Note_01Aug2024_readonly.pdf)
- Secondary summary: Inferred = lower geological confidence, not enough to convert directly to Ore Reserve; Indicated = enough to support mine planning and economic evaluation. Non-authoritative. — [Umbrex JORC summary](https://umbrex.com/resources/frameworks/metals-mining-frameworks/jorc-code/)
- Early-2026 company announcements still report under JORC 2012, so adoption of the 2024 edition may be partial. — [ASX announcement Feb 2026](https://announcements.asx.com.au/asxpdf/20260212/pdf/06w7hw6qt095lb.pdf)
- Value of information: drilling value can be framed as the NPV gain from conditional-simulation-based planning minus drilling cost; BHP-linked paper derives the maximum justified spend on extra drilling. — [Froyland et al., AIMM paper](https://web.maths.unsw.edu.au/~froyland/AIMM-voidipaper-ref-modified3.pdf)
- Arizona work combined geological models, Bayesian decision theory, and economics to value porphyry copper exploration surveys. — [Univ. of Arizona record](https://repository.arizona.edu/handle/10150/186863)
- Decoupled-NPV method to estimate the minimum value drilling adds. — [AusIMM 2022 abstract 89](https://www.ausimm.com/globalassets/conferences-and-events/international-mining-geology/mg-2022/abstract-89---quantifying-the-value-of-drilling-using-decoupled-net-present-value-analysis.pdf)
- Dissertation finding: the best first borehole can change when the decision-maker values the option of a second hole. — [Springer 2025](https://link.springer.com/article/10.1007/s13563-025-00539-1) (snippet)

### Inferences
- Map the deck's classes onto JORC words only where the data meet the Code. A deck for a new company is not a Competent Person's report; label model outputs "model confidence", not "Inferred/Indicated", unless a Competent Person signs them. (Opinion; check with a Competent Person.)
- Framing "is another hole worth it": show current NPV spread, spread after the hole (preposterior), and cost. Decision rule in plain words: "Drill if it is likely to change the go/no-go call."

### Gaps
- No full reading of the JORC 2024 final text, or NI 43-101 / CIM definitions.
- No source on how investor presentations show uncertainty (typical practice: single-case resources and sensitivity tables; this is background knowledge, not verified here).
- No pit-and-schedule uncertainty visualisation studies found.

## 5. Decision framing: decision, then confidence, then next action; risks

### Takeaway
Evidence supports showing uncertainty with decision aids rather than hiding it; trust loss is small when numbers are given. The decision-first layout is common practice but I found no study that tests it for mining. False precision and anchoring on P50 are real risks supported only indirectly.

### Cited Findings
- Forecasts with uncertainty improved non-experts' decisions and attenuated effects of forecast error (weather); some expressions of uncertainty work better in some situations than others. — [Joslyn and LeClerc 2012](https://ams.confex.com/ams/91Annual/webprogram/Paper182589.html); [UW LeClerc dissertation record](https://digital.lib.washington.edu/researchworks/items/5005f5c9-f791-4882-84fd-5ec28581d181/full)
- Winton Centre: no method tested increased trust, but numeric ranges cost little. — [Winton Centre](https://wintoncentre.maths.cam.ac.uk/projects/communicating-uncertainty)
- Different visual designs lead to different decisions; the task matters. — [Padilla et al. 2017](https://link.springer.com/10.1186/s41235-017-0076-1)
- Ensemble/HOP caution: individual draws can be overweighted. — [Padilla et al. 2017](https://link.springer.com/10.1186/s41235-017-0076-1)

### Inferences
- Suggested card order (opinion): 1) the decision in one sentence ("Drill target A next"); 2) confidence in words plus numbers ("about 7 in 10 chance it beats B"); 3) why it could be wrong (the 1-2 inputs that move it); 4) next action with cost and what it would change.
- Anchoring on P50: show the dotplot first and put P50 as one marker inside it, not as the headline. Always show the downside (P90) next to the headline. Opinion, consistent with the "deterministic construal" evidence.
- False precision: round ounces and NPV to two significant figures in the main view; keep full figures in a detail drawer. Opinion.
- Weather-app, finance-app, and Winton medical-risk layouts: I did not retrieve evidence on these layouts, so the "how they do it" claim is untested here.

### Gaps
- Winton Centre medical risk-communication guidance (e.g. icon-array and decision-aid studies) not retrieved in detail.
- No study of decision-first layouts with executives or in mining.
- Anchoring-on-P50 evidence in this domain not found.
