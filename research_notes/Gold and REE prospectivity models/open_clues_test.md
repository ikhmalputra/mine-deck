# Two open clues for E5: the rule, written before the run

Written and committed on 7 December 2026, before either clue was computed or tested.

## The clues

1. **Distance to the Bentong–Raub suture**: ln(1 + km) from the cell centre to the line in
   `crates/app/data/suture.csv`. Expected: nearer is better.
2. **North–south grain**: (Jxx − Jyy) / (Jxx + Jyy), where Jxx and Jyy are the summed squares of
   the east–west and north–south ground slopes (Copernicus GLO-90) over the 3 × 3 cells around a
   cell. +1 means every slope faces east or west, so ridges and valleys run north–south.
   Expected: higher is better.

In Sabah and Sarawak the suture clue is set to the peninsula's mean, so it changes nothing there.

## The pass mark

Same 20 peninsula sites, cells, penalty (10), grouping (25 km) and buffer (25 km) as before. Both
clues go in together, one run. **Pass: at least 8 of the 20 hidden sites fall in the best 20% of
ground.** Today it is 5. By luck, 8 or more happens about 3 times in 100 (binomial, and clustered
sites make luck easier than that).

If it fails, the map stays as it is. No other form of these clues is tried on these sites.

## How the line was traced

From Figure 1 of Makoundi et al. (2023), *Minerals* 13(2):221 (open access, CC BY 4.0): the middle
of the suture zone between its two bounding lines. The figure's degree marks do not agree with its
own scale, so it was placed by its coastline instead:
longitude = 100.12 + (x − 590) / 412, latitude = 6.72 − (y − 247) / 436, with x and y in pixels of
the 3382 × 2849 image. No gold site was used to place it. The line passes about 5 km from Bentong,
11 km from Raub and 13 km from Melaka, the towns the zone is described as passing through, so
expect an error of about 10 to 15 km.

## The result (one run, 7 December 2026)

**Pass, exactly on the mark: 8 of 20** hidden sites in the best 20% (was 5). Best 10%: 4 (was 1).
Median rank: top 29% (was 37%). Both weights have the expected sign.

Checks made afterwards, which could not change what was built:

- With the line moved 10 km west the count is 6; moved 10 km east it is 10. The result rests on
  where the line is drawn, so the app judges trust at the weakest placing: low.
- The 8 hits lie in 5 of the 10 site groups; 3 are around Selinsing and 2 around Penjom.
- This is at least the third change tried on these 20 sites (magnetics and pooling Borneo came
  before and showed no gain that holds), so a lucky pass is more likely than 3 in 100.
- Geologists drew the Central Belt partly from where gold was already found, so hiding sites does
  not fully hide them from a clue like this.
