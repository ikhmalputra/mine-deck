# Gold price deck (J8.3, E23): plan

Status: built 14 December 2026, with Ikhmal's OK. The H12 scout test keeps the US$2,500/oz it was
frozen at (cut-off 0.460 g/t); its saved result still replays exactly. Live pages use the deck.

## The problem

- The gold price is one number with a spread, and its default is out of date. Processing and
  step 5 start at US$2,500/oz. The route page starts at US$3,600/oz. So one company values its
  deposit at one price and picks its plant at another.
- Since the pit went in, that default decides the call on the sample: "Walk away" at US$2,500,
  "Drill before you commit" at US$3,300 to 3,800.
- A board sets a price deck: a low, a base and a high price. The deck has no place for one.

## The change

1. Three new Company rules, in US$/oz, each "default, not confirmed" until the client enters
   it. Each default is the deck of a 2026 gold study (research note
   `economics_costs_profit.md`):
   - low 3,100: the Fenn-Gib PFS (2026);
   - base 3,650: the Lemhi FS base (2026), and close to spot (about 3,667 on 2 December 2026);
   - high 4,350: the Lemhi FS upside, and close to the Q3 2026 average (4,262).
2. The gold price on Processing, step 5 and the route page starts at the deck's base. The
   slider still overrides it for a what-if, as royalty does now.
3. The price spread for the 500 futures comes from the deck: low and high are the 10th and
   90th percentiles. That gives 13%, against the 15% typed in now. The slider still overrides
   it.
4. The Processing page and step 5 show the base-case NPV at the low, base and high deck, on
   the same pit. The wording, with made-up figures: "At the company's price deck: US$3,100 gives −US$40m, US$3,650
   gives US$8m, US$4,350 gives US$70m."
5. The decision pack drops "price decks" from its list of work not done. The three rules join
   its open risks until the client enters them, as the other rules do.

## What changes for the user

On the sample, the default price moves from US$2,500 to US$3,650. So step 5 moves from "Walk
away" to about "Drill before you commit" (55% of futures make money). Tests that hold today's
figures get updated, and each update is named in the commit.

## Tests

1. With no rules entered, Processing, step 5 and the route page all start at 3,650.
2. An entered deck moves the price and the spread. A slider value still wins.
3. The spread is ln(high / low) / 2.563, and is the same if low and high are swapped.
4. The three deck NPVs rise with the price, and the base one equals the base case.
5. Demo row J8.3 shows "price deck" on `/processing`.

Cut each rule and see its test fail.

## Not in this slice

- Rare-earth basket decks. Most oxide prices are behind paywalls, and prices differ by region.
  The basket slider stays.
- A price path by year (contango, long-term reversion): one flat price per case, as studies
  use.
- A new pit at the low and high price: the deck NPVs use the base pit, as a sensitivity does.
