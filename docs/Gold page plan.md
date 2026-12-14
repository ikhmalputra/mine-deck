# The gold page agrees with step 5: plan

Status: built, 14 December 2026. The page reads step 5 itself (`journey::steps`), so the call is
step 5's word for word. The page takes about 0.2 s warm.

## The gap

Step 5 on the sample district says: "Drill before you commit. The middle case is worth US$16.1m
today, and 58% of 500 simulated futures make money." Its link "See the working" opens the
Processing gold page. That page says P50 US$69.3m and 93% of futures make money, under a "Go".

The two pages value different things:

| | Step 5 (and the decision pack) | Processing gold page |
| --- | --- | --- |
| Plant | Step 4's route: its recovery, cost and payability | Gravity + CIL, recovery from the plant sliders |
| Ore | Each future draws the untested ore (E43) | One assumed ore for every future |
| Sample result | P50 US$16.1m, 58%, "Drill before you commit" | P50 US$69.3m, 93%, "Go" |

A person who checks the working sees the opposite call. The earlier idea, "make step 5 draw the
ore unknowns", is already done (commit 1a273f9). This gap is what is left.

## The change

1. **Lead with step 5's call.** At the top of the gold page, show step 5's numbers: the route,
   P10, P50 and P90 NPV, the share of futures that make money, and the call. They come from the
   same code as step 5 (`journey::valued_route` and `journey::ore_npvs`), so they cannot differ.
2. **Name the sandbox for what it is.** The plant settings below keep their sliders, balance and
   histogram. Their summary is headed "This plant, with the ore as assumed". It loses its own
   "Go", "Test more" or "Walk away" word: the page has one call, step 5's.
3. **No route or too few holes.** Where step 5 has no value (fewer than the minimum holes, or no
   route passes), the page says so and the sandbox shows as now.

## Drill

- **Why not make the sliders move step 5?** Step 5 takes recovery from the route and the ore
  tests. A slider that overrides it would make the call follow a guess. The sliders stay a
  sandbox for the plant design.
- **Why keep the sandbox numbers?** They show what the plant settings do to the money, which is
  the page's job. Only the call word misleads.
- **Cost:** `ore_npvs` runs the planner, about as slow as step 5. The page already runs one
  `processing::run`; this adds one more and the planner. Measure the page time before and after.

## Tests

1. On the sample, the gold page shows step 5's P50 and share, word for word as step 5 does.
2. The sandbox summary has no call word.
3. A company with too few holes sees the "no value yet" line, and the sandbox.
4. Demo row J8: the gold page phrase changes; the demo test still finds it.

Cut each rule and see its test fail. Look at the page at 1440 by 900.

## Size

S. One page, no new engine.
