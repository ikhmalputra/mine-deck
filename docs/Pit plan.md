# Pit in step 5 (J8, E14 and E15): plan

Status: built 13 December 2026, with Ikhmal's OK. The pit is designed three times: twice to
price the mining at the pit's own strip, and once to size the fleet so the schedule keeps the plant
fed. The cash flow spreads the waste evenly over the ore; it does not yet follow the schedule's
uneven years.

## The problem

Step 5 values every tonne above the cut-off, as if all of it could be mined, and moves no waste. A
real open pit leaves deep ore that does not pay for the waste above it, and it pays to move that
waste. Selinsing, the peninsula's working gold pit, moved 9 t of waste for each tonne of ore in
FY2026. The engine for this (`crates/engines/src/pit.rs`, floating cone and schedule) is built and
tested, but no page uses it.

## The change

1. When step 5 uses the Exploration estimate, `processing::run` designs a pit on the block model.
   The ground surface is the collar surface (`project::collar_surface`); blocks above it are air.
2. The pit inputs come from settings that exist now: the gold price, the route's recovery and the
   operating cost. Two new inputs, each a slider with its source:
   - Mining cost, US$ per tonne moved: from the Camm cost curve that the Selinsing
     pre-registration v3 already uses, at the pit's tonnes moved per day.
   - Overall pit slope: 45°, a screening default until a geotechnical study gives one.
3. The operating cost already pays to mine the ore, so the pit charges the mining cost on waste
   only. The total cost of a tonne of ore stays the same as now.
4. The feed becomes the pit's ore, not every tonne above the cut-off. The waste cost goes into each
   year's operating cost, in proportion to the ore.
5. The 500 outcomes keep their own tonnes and grade. Each is scaled by the pit's share of the
   resource, so the range keeps its spread. The pit is designed once, on the estimate; the
   outcomes do not each get a pit.

## On screen

- Step 5 and the Processing page add one line, for example: "A pit takes 1.2 Mt of the 1.6 Mt
  above the cut-off, at 1.9 g/t, with 8.4 Mt of waste (strip 7:1), to 140 m deep."
- The working shows the shells and the year-by-year schedule as a table.
- The label says "screening: floating cone, which can miss a pit that only pays with two cones
  together".
- The decision pack drops "A pit shell and a mining schedule" from its list of work not done.

## What changes for the user

The step 5 numbers change on the sample district: the NPV, the chance of making money and maybe the
call. Tests that hold today's figures get updated to the new ones, and each update is named in the
commit.

## Tests

1. On the sample, the pit takes less ore than the tonnes above the cut-off, and its strip is
   above zero.
2. More waste cost (a higher mining cost) gives a smaller pit and a lower NPV.
3. The total ore cost per tonne matches today's operating cost: no double count.
4. Hand-entered tonnes and grade skip the pit, as now.
5. The 500 outcomes scale by the pit's share.

Cut each rule and see its test fail.

## Not in this slice

- Lerchs–Grossmann or a max-flow pit: the floating cone is enough to screen.
- A pit for each of the 500 outcomes: about 500 times the work, for a small change in the range.
- Rare earths: clay is dug shallow with almost no waste, so a pit adds little there.
