# E46 · Intake check: plan

Status: built, 15 December 2026. Cutting any one of the 12 rules fails a test.

## The gap

A regulator or an operator plugs data in through Data → Import. Today the import takes any CSV
file. A fault shows only later, on the page that reads the table:

- a missing column makes a page say "Table collars needs columns …";
- an unreadable number drops the row without a word on the Import tab;
- gold in ppb under an `au_ppm` header gives grades 1,000 times too high;
- overlapping assay intervals count the same metres twice;
- assays for a hole that is not in the collars never reach the model.

## What exists

- `store::parse_csv` refuses a broken CSV file (an open quote, a long row).
- `Project::drilling` lists drilling issues after the import (`project.rs`).
- `royalty_audit::parse`, `lots::parse` and `closure::parse` refuse an operations table they
  cannot read.
- The change log records the file hash and the table hash of every import.

## The change

1. **A new engine, `intake::check`.** It takes the table name, the header, the rows and the hole
   IDs in the collars. It returns a list of findings. Each finding refuses the file or warns.
2. **Refuse** only when the deck cannot use the table:
   - a column that the table needs is missing;
   - a column that must hold numbers holds no number;
   - two collars have the same hole ID;
   - an operations table fails its own parser.
3. **Warn** about each other fault, with the file line:
   - a number that cannot be read;
   - a value out of range (dip, azimuth, depth, from and to, grades, percentages);
   - overlapping intervals in one hole;
   - a hole that is not in the collars;
   - gold in ppb under a ppm header (median above 20 ppm);
   - coordinates in degrees (the deck works in metres).
4. **Import** runs the check before it changes a table. A refused file changes nothing, and the
   message gives the reasons. An accepted file keeps its warnings in the message and in the
   change-log entry.
5. Tables the deck does not read get no check, so any other table still imports.
6. "Fill in lab results by sample ID" gets no check. It fills cells, and the target table was
   checked when it was imported.

## The standard

- **Reference:** none is published. The tests plant each fault in a clean file. Each fault must
  be named, and the clean file must pass with no finding.
- **Tolerance:** exact. A finding is there or it is not.
- **Limits:**
  - The check reads one file at a time. Rows added with "add the rows" are not compared with
    the rows already in the table, so a repeated collar ID there is not found.
  - It does not check the lab certificates or the coordinate system.
  - A value inside its range can still be wrong.
