# Gold test-work planner (J7, E43): plan

Status: built 14 December 2026, with Ikhmal's OK. `ore_tests` also takes an optional `pri` column,
so a measured PRI counts as tested. On the sample, step 4 names 10 diagnostic leaches; step 5
keeps drilling first, because the holes net a little more.

## The problem

- Step 4 picks a route from an ore profile. Until lab tests are loaded, three numbers in that
  profile are assumed: the gold in sulphides, the gravity-recoverable gold (GRG) and the
  preg-robbing index (PRI). Step 4 then says "Send drill core for a diagnostic leach and a
  gravity test". It does not say how many samples, or if the tests are worth their cost.
- Step 5 says "Do the testwork in step 4 first; drilling would not pay for itself here". No
  number supports that claim.
- The decision pack lists "A test-work plan for each domain (J7)" as work not done.

## The change

1. **What the planner values.** It values three scoping tests, each on n drill-core
   composites, with n = 2, 5, 10 or 20:
   - the diagnostic leach, which measures the gold in sulphides and carbonates;
   - the GRG test, which measures the gravity-recoverable gold;
   - the PRI test (spiked gold), which measures preg-robbing.
2. **What is unknown.** The planner uses the same 500 futures as step 5: each future has its
   own tonnes, grade and price. The planner also draws each future's true sulphide share, GRG
   and PRI:
   - Untested: the spread is the one the route back-test uses already (`PROFILE_SPREAD`:
     ±15 points on the shares, ±30% on PRI). This is a normal spread with the same
     standard deviation.
   - Tested: the mean of the `ore_tests` rows, with a standard error of their spread ÷ √rows.
3. **What each test is worth.** In each future, the planner ranks the six routes on that
   future's ore (E17). It values each route that is not screened out, and walking away
   (zero). Each value is one cash-flow sum on the base pit, as the price deck does. A test
   with n samples shows the true value, plus noise of the spread ÷ √n. Its value is the
   expected value of sample information (E7, the regression already in use for drilling).
   Its net value is that value less n × the test's cost.
4. **The plan.** The planner shows the test and sample count with the highest net value. It
   also shows every other test, with its value and cost. The samples split across oxide,
   transition and fresh ore by each one's share of the assay metres above the cut-off, with
   at least 2 in each. The split comes from the `domain` column in `assays`, when there is
   one. It is the representative-sampling rule in *Minerals* 8(5):193.
5. **Where the plan shows:**
   - **The route tab:** a new card, "Test work plan". It has one row for each test, with the
     samples, cost, value and net value. Three cost sliders sit under it.
   - **Step 4:** the "next" line names the best test, for example: "Run 10 diagnostic
     leaches first, 4 oxide and 6 fresh. They could add about US$3.1m to the decision,
     against their cost of US$15,000." If no test pays for itself, it says so, and it still
     lists the scoping set from the research notes as the minimum a study needs.
   - **Step 5:** "Do the testwork in step 4 first" shows only when a test pays for itself.
     When a test and drilling both pay, the step names the one with the higher net value.
   - **The decision pack:** it prints the plan, and it drops "A test-work plan" from work not
     done.
6. **Test costs.** No public price list gives a cost for each test. The search on 14 December
   2026 found only equipment prices and one study budget for its whole test programme. So
   each cost is a slider with an assumed default: diagnostic leach US$1,500, GRG US$6,000
   (a 50 kg, three-stage test), PRI US$500. Each one is labelled "assumed: enter your lab's
   quote".

## What changes for the user

- The sample has no `ore_tests`. So step 4's next line changes from a general request to a
  test, a count and a value.
- The step 5 call, its range and its P(NPV > 0) do not change, because the 500 futures that
  step 5 shows stay the same.
- Only the claim "do the testwork first" now needs a number to support it.

## Tests

1. Reference: one unknown, a value that is linear in it, and two actions. The planner's value
   matches the closed form (Raiffa and Schlaifer 1961, `voi::normal_two_action`) to within
   5%.
2. More samples are never worth less, and no test is worth more than perfect information.
3. A test on an unknown that changes no route and no value is worth about zero.
4. Loaded `ore_tests` with many rows make that test worth less than with no rows.
5. Step 4 names the best test on the sample, and step 5 says "testwork first" only when a test
   pays for itself.
6. The pack prints the plan, and it no longer lists "A test-work plan" as missing.
7. Demo row J7.1 shows "Test work plan" on `/processing?tab=route`.

Cut each rule and see its test fail.

## Not in this slice

- **Proof on the sample district (H16).** The district holds no true metallurgy for each
  domain. Adding it, and scoring the planner against it, is its own slice, like H12 to H15.
  Until then the planner is a screening tool, and the card says so.
- **A plant for each domain.** One plant treats the blend, as now.
- **The Bond work index test.** E16 already feeds the plant's grinding power. But operating
  cost is one figure a tonne, so the work index does not move the value. The card lists the
  test as needed for plant design, with no value.
- **The ore unknowns in step 5's range.** Step 5's P(NPV > 0) still treats recovery as
  known. To widen it changes the call, so that needs its own choice.
- **The REE tests and E44 (the leach method).** These are first on the cut line in
  JOURNEY.md.
