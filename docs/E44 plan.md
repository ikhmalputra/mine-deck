# E44 · How to get the rare earths out of the clay: plan

Status: plan, 14 December 2026. Waiting for Ikhmal's OK. No code is changed.

## The gap

REE step 4 says how to treat the leach solution (E18 front end, E19 SX). It does not say how
to leach the clay. There are three ways:

- **In-situ leach:** inject ammonium sulfate through wells and collect it below. Nothing is dug.
- **Heap leach:** dig the clay and leach it on lined pads.
- **Tank leach:** dig the clay and leach it in tanks in a plant.

The choice moves the cost a tonne, the recovery, the land disturbed, and the risk to
groundwater. Step 5 now uses one fixed cost (US$11.5 a tonne). DEMO row J7.5 is the last J7 row
marked missing.

## What the public record says

- **Malaysia (JMG):** in-situ leaching may only be used on clay above the groundwater level,
  with monitoring wells for leaks. The Hulu Perak pilot (Mukim Kenering) used it.
  Environmental groups dispute that it is safe.
  ([FMT, Oct 2023](https://www.freemalaysiatoday.com/category/nation/2023/10/14/in-situ-leaching-to-extract-rare-earths-in-hulu-perak-complies-with-sops),
  [Malaysiakini](https://m8.malaysiakini.com/en/news/684941))
- **China:** 719 of 890 rare-earth mine landslides in the Ganzhou area happened during in-situ
  leaching. Residual ammonium stays in the soil profile for years. China's 2012 entry rules
  banned heap and pool leaching for heavy rare earths.
  ([PubMed 33254692](https://pubmed.ncbi.nlm.nih.gov/33254692/),
  [Frontiers 2025](https://www.frontiersin.org/articles/10.3389/feart.2025.1489870/full))
- **Projects outside China:** Aclara (Brazil, Chile) leaches off site, in a plant. BCM's Ema
  (Brazil) uses in-situ recovery with magnesium sulfate.
  ([Benchmark](https://source.benchmarkminerals.com/article/site-visit-report-aclaras-carina-project-shows-progress-towards-rare-earths-supply-diversification))
- **No public thresholds** were found for slope, bedrock or groundwater depth. So the deck
  states these numbers and flags them, but it does not invent cut-offs.

The first build step finds public cost and recovery figures for each method. Each figure needs
a cited study, such as a scoping study, a PFS or a pilot report. If a method has no cited
figure, the deck shows "not costed" for it and does not rank it.

## What the deck does

A new app module, `ree_leach` (E44). It is not an engine module, because `ENGINES_AT_FREEZE`
blocks new ones while DEMO gaps remain.

For each method, the deck shows:

1. **The hard screen:**
   - In-situ leach is out where the clay is not above the groundwater level (JMG).
   - Until a groundwater depth is entered, in-situ leach is "not confirmed", not out.
   - Every method is out on ground the law closes (E13, as now).
2. **Flags, with the numbers:**
   - In-situ leach: the hillside slope from the DEM (landslides, Ganzhou), and the depth to
     fresh rock from the HVSR or auger data (the floor that holds the solution).
   - Heap and tank leach: the land cleared, and the clay moved for each tonne of oxide.
3. **Recovery and cost a tonne**, from the cited figures.
4. **The pick:** the method with the best margin among those not screened out.

Step 4's REE answer names the method and its flags. Its next line asks for what the method still
needs, for example: "Drill monitoring wells to find the groundwater level before in-situ
leaching." Step 5 takes the method's cost and recovery in place of the fixed US$11.5.

One new optional input: the depth to groundwater, m. It is a slider on `/processing?tab=ree`,
and it is saved with "Save as my settings" like the other REE inputs.

## Tests

1. Clay at or below the groundwater level screens out in-situ leach. With no depth entered,
   in-situ leach is "not confirmed".
2. Every method is out on closed ground.
3. The pick is the best margin among the methods left. Its cost and recovery reach step 5's
   value.
4. Step 4 names the method, and J7.5 shows `in-situ` on `/processing?tab=ree`.
5. A reference test: the cited figures give each method its published cost and recovery.

Cut each rule and see its test fail.

## Not in this slice

- **A proof on the sample district.** The district has no groundwater, and the public record
  sets no thresholds to score against. The REE side stays screening only, and the page says so.
- **Slope and bedrock screens.** These stay as flags until a public threshold is found.
- **A groundwater model.** The depth is an input, not an estimate.

## Size

M. The risk is in the research: if public cost figures are thin, the pick may cover only two
methods.
