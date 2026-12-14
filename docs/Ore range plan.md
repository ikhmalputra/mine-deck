# The ore unknowns in step 5's range: plan

Status: built 14 December 2026, with Ikhmal's OK. After the step 4 grade fix, the sample reads
59% and a middle case of US$12.2m. The pack's and the infill card's drilling values use the same
futures as step 5.

## The problem

- Step 5's 500 futures each draw their own tonnes, grade and gold price. They do not draw the
  ore's sulphide share, gravity gold (GRG) or preg-robbing index (PRI). So the recovery is the
  same in every future.
- The test-work planner (E43) draws those three for each future, on the same 500 futures. It
  says that knowing the ore exactly would be worth US$14m on the sample.
- So the deck says the ore is uncertain on step 4, and calls step 5 as if it were known. Step 5's
  range is too narrow until the ore is tested.

## The change

1. The planner keeps, for each future, the NPV of step 4's route on that future's own ore. It
   already computes this number.
2. Step 5 takes its middle case, its share of futures that make money and its worst tenth from
   those NPVs. The drilling value (E7) uses them too, so drilling and lab tests are valued on
   one set of futures.
3. The deck line (low, base and high price) stays the base case, as now.
4. With enough tight `ore_tests` loaded, the ore spread is small, and the range is close to
   today's.
5. The gold tab on Processing does not change. It models one plant with recoveries the user
   types in.

## What changes for the user

On the sample:
- futures that make money: 61% → 59%;
- middle case: US$13.2m → US$12.4m;
- the call stays "Drill before you commit".

Tests that pin step 5's figures get the new numbers, and the commit names each one.

## Tests

1. Without ore tests, step 5's range is wider than with the ore fixed (P10 lower, P90 higher).
2. With 30 tight ore tests loaded, step 5's share of futures that make money is within 2 points
   of the fixed-ore share.
3. Step 5's middle case equals the planner's middle NPV for step 4's route.

Cut each rule and see its test fail.

## Not in this slice

- **The proof of E43 on the sample district (H16):** that needs true metallurgy in the
  district. It is the next slice after this one.
- **A route that changes from future to future:** step 5 values one plant, the one step 4
  picks.
