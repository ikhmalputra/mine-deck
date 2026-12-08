# E5: test the gold model on Thai ground of the same type (plan)

Status: stopped at the step 0 gate on 8 December 2026. The result is below; steps 1 to 4 are not
done.

## Result of step 0

- The DMR layer `MIN_OCC` is listed on data.dmr.go.th as dataset `minocc` under Creative
  Commons Attribution. Its 237 gold points were read on 8 December 2026.
- Points within 6 km merge into centres, and centres within 25 km form groups, as in E5. Counted
  as an upper bound, with every point in a zone taken as the right type:

| Zone (provinces) | Points | Centres | Groups |
| --- | --- | --- | --- |
| Sa Kaeo–Chanthaburi (Sa Kaeo, Prachinburi, Chachoengsao, Chanthaburi, Rayong) | 20 | 12 | 4 |
| Nan–Uttaradit (Phrae; Nan and Uttaradit have none) | 35 | 6 | 1 |
| Inthanon (Chiang Mai, Lamphun, Mae Hong Son) | 10 | 5 | 4 |
| All candidate zones as one belt (with Lampang, Sukhothai and Tak) | 104 | 36 | 9 |
| All of Thailand, any type | 237 | 94 | 24 |

- No candidate zone reaches 10 groups, even before the typing drops any point. Taken together as
  one belt they give 9. The gate fails, and the typing is not needed.
- To count again: `python3 tools/thailand/count_groups.py tools/thailand/thai_gold.geojson`.
- The stop is recorded on the E5 page. A stronger E5 test needs survey data that is not public.

## Why

E5 scores 8 of 20 hidden Malaysian gold sites in its best 20% of ground. With the sites moved to
random ground the same test reaches 8 or more in 23 of 200 runs, so the chance is about 12%
(`fixtures/e5_moved_sites`). The test rests on about 10
independent groups of sites. More Malaysian place names do not add groups: of 9 places from two
GSM papers and GeoNames, 8 fall within 25 km of a site we have. Only more districts of the same
type can make the test stronger. This plan finds them, with public data only.

## What the research found

- **Sumatra is out.** No open gold point set exists for Indonesia (MRDS has 25 records for the
  whole country, with no type). Sumatra's known gold is mostly arc epithermal, not the orogenic
  gold of the Central Belt.
- **The USGS Indo-Pacific database does not cover Thailand or Indonesia.** The repo report
  `reports/Southeast Asia open prospectivity data.md` says so.
- **Thailand has open points.** The DMR map service `MINERAL/MIN_OCC` holds 5,597 mineral
  occurrence points, 237 of them gold (233 named gold, 4 more with only the Au symbol), each
  with a province. Other DMR datasets carry CC-BY. The
  licence of this layer is not yet confirmed.
- **Most Thai gold is of another type.** Gold points by province: Loei 65, Phrae 35, Lampang 33,
  Phetchabun 14, Nakhon Sawan 14, Nong Khai 12, Lopburi 11, others 53. The Loei and Sukhothai
  belts are arc and back-arc gold (epithermal and skarn). The repo report rates pooling them with
  the Central Belt as not safe.
- **The same-type candidates are few.** The Bentong–Raub suture is linked to Thai sutures, but
  which one is argued: Sa Kaeo–Chanthaburi, or Nan–Uttaradit and Inthanon. The Sa Kaeo–Chanthaburi
  zone holds about 20 gold points (Rayong 7, Prachinburi 5, Sa Kaeo 3, Chachoengsao 3,
  Chanthaburi 2). Narathiwat, next to Kelantan, holds none.

## The plan

Each step ends at a gate. If a gate fails, stop and record why on the E5 page.

### Step 0: count the usable Thai groups (desk only)

1. Download the 237 Thai gold points from `MIN_OCC` (one query, a few hundred kB). Ask first.
2. Confirm the layer's licence. Stop if it does not allow commercial use with credit.
3. Type each point by belt and style from published papers: orogenic or sediment-hosted
   (keep), epithermal, skarn or placer (drop). Name the source for each.
4. Merge points within 6 km and group them at 25 km, as E5 does.
5. **Gate:** at least 10 independent groups of the kept type on one belt. Suppose the model finds
   40% of Thai groups in its best 20%, as it does in Malaysia. Then a fair test passes about 1 time
   in 3 with 10 groups, 1 in 6 with 8, and 1 in 11 with 5 (binomial; the moved-site runs are wider, so
   the real odds are a little lower). Below 10 groups the test cannot tell, so stop there. About
   20 points in the Sa Kaeo zone may give fewer than 10 groups, so this stop is likely.

### Step 1: fix the test before any scoring (H16)

Write `fixtures/thai_transfer/preregistration.json` and commit it alone. It fixes:

- the Thai suture trace and its source, and the other trace as the reported alternative;
- the Thai ground scored (the belt windows, not all of Thailand);
- the measure: Thai groups in the best 20% of that ground, scored by the Malaysian model as it is
  now (no retraining);
- the chance: 200 runs of the same score with the sites moved to random ground, as in
  `fixtures/e5_moved_sites`;
- the pass mark: that chance at most 5%, and at least half the Thai cells inside the model's
  area of applicability.

### Step 2: build the Thai cells

1. Extend `tools/peninsula/build.py` to write a test-only `thailand.csv`, like Sabah and Sarawak:
   scored, never trained on.
2. Use the same sources: Copernicus DEM tiles, Macrostrat world geology, the DEM north–south grain.
3. Trace the Thai suture by hand from a cited figure, with its error, as for `suture.csv`.
4. Downloads: the DEM tiles for the belt windows (about 1 to 2 MB each). Ask first, with the list.

### Step 3: run H16 and show it

Score the Thai groups and the moved-site runs, and save the result. Show it on the E5 page as "tested
on Thai ground" next to the Sabah and Sarawak test. A pass raises the trust of E5's ranking. A
fail says the model learned Malaysia, not the gold type.

### Step 4: pool, only if H16 passes (H17)

Retrain on Malaysian and kept Thai sites together. Score the hidden Malaysian groups against the
Malaysia-only model, with a pass mark fixed first. Keep the pooled model only if it wins.

## What this does not fix

- Step 1 of the journey still names one 2.8 km cell.
- The layers stay public and coarse. JMG geochemistry and magnetics come later with private data.
- The Thai suture trace is argued, so a pass on one trace and a fail on the other is a weak result.

## Size and risk

Step 0 is about a day and decides everything else. Steps 1 to 3 are M. Step 4 is M. The main risk
is step 0: the typing may leave fewer than 10 groups, and the plan stops there. That stop is
still a result: it says public data cannot make E5's test stronger, and only the private
organisation data can.
