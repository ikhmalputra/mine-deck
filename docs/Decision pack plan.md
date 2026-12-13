# Decision pack (J9): plan

Status: built 13 December 2026 at `/pack`, with Ikhmal's OK.

## What it is

The decision pack is the end of the journey in [JOURNEY.md](JOURNEY.md). It is one printable page,
`/pack`, that collects what the deck already knows into one document for the board and for a
Competent Person. It adds no engine. Each section uses the code that already makes the answer.

The browser prints the page to PDF. The data room is the project file that already exists
(`/project/save`): every table, the change log and its hash chain.

## Sections

Each section gives the answer, the trust word, the evidence label and what is missing. A section with
no company data says "Not yet" and names the first action, as every step does.

| # | Section | Source in the code |
| --- | --- | --- |
| 1 | The call: Go, test more or walk away; NPV P90, P50, P10; P(NPV > 0) against the Go bar | `journey::steps` step 5, `processing::run` |
| 2 | What one more stage costs and what it tells | `journey::drilling` (EVSI against cost) |
| 3 | Where and why: the target and its trust | `journey::steps` step 1 |
| 4 | Data and QA/QC: tables, rows, batches passed, warned and failed | `data::run_qc`, `Project::tables` |
| 5 | Resource inputs for the Competent Person: holes, composites, estimator, cut-off, density, ounces range, proposed classes | `project::model_with`, `choose_page::tallies` |
| 6 | Route and value: the chosen route, its recovery and the Company rules used | `journey::valued_route`, `rules::Rules` |
| 7 | Permit path for the state and commodity | `permits::path` |
| 8 | Open risks: steps with low trust, rules not confirmed, tables changed outside the log, journey rows still missing | the above, and `Project::unlogged` |
| 9 | Data room: each table with its SHA-256, the log check, and the download link | `Table::sha256`, `ChangeLog::verify` |

## Rules

1. The pack decides nothing new. The call is step 5's call. Build, partner, sell or drop is the
   board's choice. The pack gives the facts and leaves a line for that choice.
2. The pack says "The deck proposes. A Competent Person signs." on the resource section.
3. On the sample district, the pack carries the sample banner. On a new company, most sections say
   "Not yet".
4. Desktop only. The page also prints on A4.

## Links

- Step 5 links to the pack.
- The Data centre's "Save and open the project" card links to the pack.
- The spatial deck session owns `deck.rs`. Send it the link, and do not edit its files.

## Tests

1. A new company's pack says "Not yet" in sections 1, 4 and 5, and shows no demo data.
2. The sample's pack shows the same call and the same NPV P50 as step 5.
3. A rule that is not confirmed appears in the open risks. Enter the rule, and it leaves the list.
4. Each table's SHA-256 in the data room matches `Table::sha256`.
5. DEMO.md row J9.1 changes from missing to synthetic, and the demo-script test opens `/pack`.

Cut each rule and see its test fail.

## Not in this slice

- A PDF made by the server. Printing from the browser is enough now.
- A zip file. It needs a new dependency.
- Sign-off by a named person. The app has no login.
- The pit shell, price decks and density by regolith. The pack lists them as missing.
