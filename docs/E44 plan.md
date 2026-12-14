# E44 · How to get the rare earths out of the clay: plan, revised

Status: revised plan, 14 December 2026. Waiting for Ikhmal's OK. No code is changed.

## Why the first plan was wrong

The first plan said that REE step 4 does not choose a leach method. It does. E13
(`crates/engines/src/method.rs`, the page `/exploration/method`) does these things:

- It screens in-situ, heap and tank leaching.
- It ranks the methods that pass, with AHP and TOPSIS.
- Step 4 then says, for example: "Use heap leaching… In-situ leaching is ruled out because no
  confining floor is proven".

A new E44 module would make a second choice, and that choice could disagree with E13. So E44
becomes three changes to E13, and one demo row.

## What is still missing

1. **Malaysia's own rule.** JMG allows in-situ leaching only on clay above the groundwater
   level, with monitoring wells (the Hulu Perak pilot,
   [FMT, Oct 2023](https://www.freemalaysiatoday.com/category/nation/2023/10/14/in-situ-leaching-to-extract-rare-earths-in-hulu-perak-complies-with-sops)).
   E13 screens on a proven confining floor and on slope stability, but not on this rule.
2. **Cited costs.** E13's method figures are all assumptions. Two public studies now give an
   all-in cost a tonne of clay:
   - heap desorption, US$12.40 (Makuutu Stage 1 DFS, 2023);
   - tank leaching, US$28.9 (Aclara Penco updated PEA, 2026).

   No public study gives a cost for in-situ leaching, so its figure stays assumed, and the page
   says so.
3. **Step 5 ignores the method.** It costs every clay at a fixed US$11.5 a tonne, whatever step 4
   picks.
4. **Demo row J7.5** is marked missing, with no page.

## The change

1. Add a fourth REE screen to E13 for in-situ leaching: "the clay is not shown to be above the
   groundwater level". Its source is JMG, as in point 1. The method page asks it, as it asks
   about the floor: yes, no or not known.
2. Set the heap and tank operating costs in `ree_methods` from the cited figures. Each range
   keeps the old relative spread, centred on the cited figure. The doc comment names each
   source. In-situ leaching keeps its assumed range, and its comment says so.
3. Make step 5's default clay cost the middle of the operating-cost range of the method that
   step 4 ranks first. A saved or set `ropex` still wins.
4. Point J7.5 at `/exploration/method`, with the text `In-situ leaching`, marked synthetic.

## Tests

1. The groundwater screen rules out in-situ leaching unless the clay is shown to be above the
   groundwater. It leaves heap and tank leaching in.
2. Heap's and tank's cost ranges hold their cited figures.
3. Step 5's REE value uses the cost of the method that step 4 ranks first. A saved `ropex`
   overrides it.
4. Demo row J7.5 passes.

Cut each rule and see its test fail.

## Not in this slice

- **A cited cost for in-situ leaching.** None is public.
- **Recovery by method in step 5.** Recovery stays E18's leach efficiency, because no study gives
  a recovery for each method on the same ore.
- **A proof on the sample district.** The district holds no groundwater.

## Size

S. The changes are one engine screen, two figures, one default and one demo row.
