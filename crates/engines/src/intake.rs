//! E46 Intake check: is a table fit to import?
//!
//! Runs on a file before the import changes anything. A finding either
//! refuses the file (the deck cannot use the table) or warns about rows.
//!
//! - **Reference:** none is published; the tests plant each fault in a clean
//!   file and require it to be named, and the clean file to pass.
//! - **Limits:** one file at a time; lab certificates and the coordinate
//!   system are not checked; a value inside its range can still be wrong.

use std::collections::HashSet;

/// One thing the check found.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// The file is refused.
    pub refuse: bool,
    /// What was found, and where.
    pub text: String,
}

/// What the deck needs in one table: the columns it reads, the number
/// columns with their range, and the checks that apply.
struct Spec {
    need: &'static [&'static str],
    numbers: &'static [(&'static str, f64, f64)],
    unique: bool,
    intervals: bool,
    holes: bool,
    xy: bool,
}

const ANY: f64 = f64::INFINITY;
const MAX_HOLE_M: f64 = 3000.0;

fn spec(table: &str) -> Option<Spec> {
    let s = |need, numbers, unique, intervals, holes, xy| Spec {
        need,
        numbers,
        unique,
        intervals,
        holes,
        xy,
    };
    Some(match table {
        "collars" => s(
            &["hole_id", "x", "y", "z", "azimuth", "dip", "depth"],
            &[
                ("x", -ANY, ANY),
                ("y", -ANY, ANY),
                ("z", -ANY, ANY),
                ("azimuth", 0.0, 360.0),
                ("dip", -90.0, 90.0),
                ("depth", 0.0, MAX_HOLE_M),
            ],
            true,
            false,
            false,
            true,
        ),
        "surveys" => s(
            &["hole_id", "depth", "azimuth", "dip"],
            &[
                ("depth", 0.0, MAX_HOLE_M),
                ("azimuth", 0.0, 360.0),
                ("dip", -90.0, 90.0),
            ],
            false,
            false,
            true,
            false,
        ),
        "assays" => s(
            &["hole_id", "from", "to", "au_ppm"],
            &[
                ("from", 0.0, MAX_HOLE_M),
                ("to", 0.0, MAX_HOLE_M),
                ("au_ppm", 0.0, ANY),
            ],
            false,
            true,
            true,
            false,
        ),
        "density" => s(
            &["hole_id", "from", "to", "density"],
            &[
                ("from", 0.0, MAX_HOLE_M),
                ("to", 0.0, MAX_HOLE_M),
                ("density", 0.5, 6.0),
            ],
            false,
            false,
            true,
            false,
        ),
        "qaqc" => s(
            &[
                "control_id",
                "batch",
                "type",
                "standard",
                "value",
                "certified",
                "sd",
                "detection_limit",
                "original_id",
                "original_value",
            ],
            &[("value", 0.0, ANY)],
            false,
            false,
            false,
            false,
        ),
        "soil" => s(
            &["x", "y", "au_ppb"],
            &[
                ("x", -ANY, ANY),
                ("y", -ANY, ANY),
                ("au_ppb", 0.0, ANY),
                ("as_ppm", 0.0, ANY),
            ],
            false,
            false,
            false,
            true,
        ),
        "geophysics" => s(
            &["x", "y", "kind", "value"],
            &[("x", -ANY, ANY), ("y", -ANY, ANY), ("value", -ANY, ANY)],
            false,
            false,
            false,
            true,
        ),
        "hvsr" => s(
            &["x", "y", "f0_hz"],
            &[
                ("x", -ANY, ANY),
                ("y", -ANY, ANY),
                ("f0_hz", 0.0, ANY),
                ("depth_m", 0.0, ANY),
            ],
            false,
            false,
            false,
            true,
        ),
        "ore_tests" => s(
            &[
                "sample_id",
                "direct",
                "preg_robbed",
                "carbonate",
                "sulphide",
                "locked",
            ],
            &[
                ("direct", 0.0, 100.0),
                ("preg_robbed", 0.0, 100.0),
                ("carbonate", 0.0, 100.0),
                ("sulphide", 0.0, 100.0),
                ("locked", 0.0, 100.0),
                ("grg", 0.0, 100.0),
            ],
            false,
            false,
            false,
            false,
        ),
        "ree_auger" => s(
            &["hole_id", "x", "y", "from", "to"],
            &[
                ("x", -ANY, ANY),
                ("y", -ANY, ANY),
                ("from", 0.0, MAX_HOLE_M),
                ("to", 0.0, MAX_HOLE_M),
                ("leach_pct", 0.0, 100.0),
                ("th_ppm", 0.0, ANY),
            ],
            false,
            true,
            false,
            true,
        ),
        "sx_distribution" => s(
            &["element", "d"],
            &[("d", 0.0, ANY)],
            false,
            false,
            false,
            false,
        ),
        _ => return None,
    })
}

fn cell(r: &[String], k: usize) -> &str {
    r.get(k).map(String::as_str).unwrap_or("")
}

/// A number as the deck reads it; `<dl` is below detection and reads as dl.
fn num(s: &str) -> Option<f64> {
    let t = s.trim();
    t.strip_prefix('<')
        .unwrap_or(t)
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

/// "line 3, line 7 and 4 more": file lines (the header is line 1).
fn lines(rows: &[usize]) -> String {
    let shown: Vec<String> = rows
        .iter()
        .take(3)
        .map(|r| format!("line {}", r + 2))
        .collect();
    match rows.len() {
        n if n > 3 => format!("{} and {} more", shown.join(", "), n - 3),
        _ => shown.join(", "),
    }
}

/// Check a table before import. `collar_ids` are the hole IDs already in the
/// collars table, for tables that name holes.
pub fn check(
    table: &str,
    columns: &[String],
    rows: &[Vec<String>],
    collar_ids: Option<&HashSet<String>>,
) -> Vec<Finding> {
    let mut out = Vec::new();
    let refuse = |out: &mut Vec<Finding>, text: String| out.push(Finding { refuse: true, text });
    let warn = |out: &mut Vec<Finding>, text: String| {
        out.push(Finding {
            refuse: false,
            text,
        })
    };
    let parsed = match table {
        "operator_returns" => Some(crate::royalty_audit::parse(columns, rows).err()),
        "lots" => Some(crate::lots::parse(columns, rows).err()),
        "closure_domains" => Some(crate::closure::parse(columns, rows).err()),
        _ => None,
    };
    if let Some(err) = parsed {
        if let Some(e) = err {
            refuse(&mut out, format!("Table {table} cannot be read: {e}."));
        }
        return out;
    }
    let Some(sp) = spec(table) else { return out };
    let col = |n: &str| {
        columns
            .iter()
            .position(|c| c.trim().eq_ignore_ascii_case(n))
    };
    let missing: Vec<&str> = sp
        .need
        .iter()
        .copied()
        .filter(|n| col(n).is_none())
        .collect();
    if !missing.is_empty() {
        refuse(
            &mut out,
            format!("Table {table} needs the column {}.", missing.join(", ")),
        );
        return out;
    }
    let mut values: Vec<(&str, Vec<(usize, f64)>)> = Vec::new();
    for &(name, lo, hi) in sp.numbers {
        let Some(k) = col(name) else { continue };
        let (mut bad, mut out_of_range, mut read) = (Vec::new(), Vec::new(), Vec::new());
        for (i, r) in rows.iter().enumerate() {
            let c = cell(r, k);
            match num(c) {
                Some(v) if v < lo || v > hi => out_of_range.push(i),
                Some(v) => read.push((i, v)),
                None if !c.trim().is_empty() => bad.push(i),
                None => {}
            }
        }
        if read.is_empty() && out_of_range.is_empty() && !bad.is_empty() && sp.need.contains(&name)
        {
            refuse(&mut out, format!("Column {name} holds no number."));
            continue;
        }
        if !bad.is_empty() {
            warn(
                &mut out,
                format!(
                    "{name} cannot be read as a number on {}; those rows are left out.",
                    lines(&bad)
                ),
            );
        }
        if !out_of_range.is_empty() {
            let range = match (lo == -ANY, hi == ANY) {
                (_, true) => format!("below {lo}"),
                _ => format!("outside {lo} to {hi}"),
            };
            warn(
                &mut out,
                format!("{name} is {range} on {}.", lines(&out_of_range)),
            );
        }
        values.push((name, read));
    }
    let get = |name: &str, i: usize| {
        values
            .iter()
            .find(|(n, _)| *n == name)
            .and_then(|(_, v)| v.iter().find(|(j, _)| *j == i).map(|(_, v)| *v))
    };
    let id = col("hole_id");
    if sp.unique {
        let (mut seen, mut twice) = (HashSet::new(), Vec::new());
        for r in rows {
            let h = cell(r, id.unwrap_or(0)).trim();
            if !seen.insert(h) && !twice.contains(&h) {
                twice.push(h);
            }
        }
        if !twice.is_empty() {
            refuse(
                &mut out,
                format!("Two or more collars have the hole ID {}.", twice.join(", ")),
            );
        }
    }
    if sp.intervals {
        let (mut backwards, mut by_hole) = (
            Vec::new(),
            std::collections::BTreeMap::<&str, Vec<(f64, f64, usize)>>::new(),
        );
        for (i, r) in rows.iter().enumerate() {
            if let (Some(f), Some(t)) = (get("from", i), get("to", i)) {
                if t <= f {
                    backwards.push(i);
                } else {
                    by_hole
                        .entry(cell(r, id.unwrap_or(0)).trim())
                        .or_default()
                        .push((f, t, i));
                }
            }
        }
        if !backwards.is_empty() {
            warn(
                &mut out,
                format!("to is not past from on {}.", lines(&backwards)),
            );
        }
        let mut overlaps = Vec::new();
        for v in by_hole.values_mut() {
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            overlaps.extend(
                v.windows(2)
                    .filter(|w| w[1].0 < w[0].1 - 1e-9)
                    .map(|w| w[1].2),
            );
        }
        if !overlaps.is_empty() {
            overlaps.sort();
            warn(
                &mut out,
                format!(
                    "Intervals overlap in one hole on {}; those metres would count twice.",
                    lines(&overlaps)
                ),
            );
        }
    }
    if let (true, Some(ids), Some(k)) = (sp.holes, collar_ids, id) {
        let mut orphans: Vec<&str> = rows
            .iter()
            .map(|r| cell(r, k).trim())
            .filter(|h| !h.is_empty() && !ids.contains(*h))
            .collect();
        orphans.sort();
        orphans.dedup();
        if !orphans.is_empty() {
            let more = if orphans.len() > 3 {
                format!(" and {} more", orphans.len() - 3)
            } else {
                String::new()
            };
            warn(
                &mut out,
                format!(
                    "Holes not in the collars: {}{more}. Their rows do not reach the model.",
                    orphans[..orphans.len().min(3)].join(", ")
                ),
            );
        }
    }
    if let Some((_, gold)) = values.iter().find(|(n, _)| *n == "au_ppm") {
        let mut g: Vec<f64> = gold.iter().map(|(_, v)| *v).collect();
        g.sort_by(f64::total_cmp);
        if g.get(g.len() / 2).is_some_and(|m| *m > 20.0) {
            warn(&mut out, "The median au_ppm is above 20 g/t. The values may be in ppb; divide by 1000 if so.".into());
        }
    }
    if sp.xy {
        let (xs, ys) = (
            values.iter().find(|(n, _)| *n == "x"),
            values.iter().find(|(n, _)| *n == "y"),
        );
        if let (Some((_, xs)), Some((_, ys))) = (xs, ys) {
            if !xs.is_empty()
                && xs.iter().all(|(_, v)| v.abs() <= 180.0)
                && ys.iter().all(|(_, v)| v.abs() <= 90.0)
            {
                warn(
                    &mut out,
                    "x and y look like degrees. The deck works in metres on a projected grid."
                        .into(),
                );
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn csv(text: &str) -> (Vec<String>, Vec<Vec<String>>) {
        let mut l = text
            .lines()
            .map(|l| l.split(',').map(String::from).collect::<Vec<_>>());
        (l.next().unwrap(), l.collect())
    }

    fn run(table: &str, text: &str, ids: Option<&[&str]>) -> Vec<Finding> {
        let (h, r) = csv(text);
        let ids: Option<HashSet<String>> = ids.map(|i| i.iter().map(|s| s.to_string()).collect());
        check(table, &h, &r, ids.as_ref())
    }

    fn says(f: &[Finding], refuse: bool, words: &str) -> bool {
        f.iter()
            .any(|f| f.refuse == refuse && f.text.contains(words))
    }

    const COLLARS: &str =
        "hole_id,x,y,z,azimuth,dip,depth\nDH1,500,800,120,90,-60,80\nDH2,540,820,118,270,-55,95";
    const ASSAYS: &str =
        "hole_id,from,to,au_ppm\nDH1,0,1,0.4\nDH1,1,2,1.8\nDH2,0,1.5,0.2\nDH2,1.5,3,<0.01";

    #[test]
    fn clean_files_pass_with_no_finding() {
        assert_eq!(run("collars", COLLARS, None), vec![]);
        assert_eq!(run("assays", ASSAYS, Some(&["DH1", "DH2"])), vec![]);
        assert_eq!(
            run(
                "surveys",
                "hole_id,depth,azimuth,dip\nDH1,0,90,-60\nDH1,50,92,-58",
                Some(&["DH1"])
            ),
            vec![]
        );
        assert_eq!(
            run("soil", "x,y,au_ppb,as_ppm\n400,700,12,30", None),
            vec![]
        );
        assert_eq!(run("my_notes", "anything,at all\n1,2", None), vec![]);
    }

    #[test]
    fn a_missing_column_refuses_the_file() {
        let f = run(
            "collars",
            "hole_id,x,y,z,azimuth,depth\nDH1,500,800,120,90,80",
            None,
        );
        assert!(says(&f, true, "dip"), "{f:?}");
    }

    #[test]
    fn a_number_column_with_no_number_refuses_the_file() {
        let f = run(
            "assays",
            "hole_id,from,to,au_ppm\nDH1,0,1,n/a\nDH1,1,2,",
            Some(&["DH1"]),
        );
        assert!(says(&f, true, "au_ppm"), "{f:?}");
    }

    #[test]
    fn two_collars_with_one_hole_id_refuse_the_file() {
        let f = run(
            "collars",
            &format!("{COLLARS}\nDH1,600,900,110,0,-90,40"),
            None,
        );
        assert!(says(&f, true, "DH1"), "{f:?}");
    }

    #[test]
    fn an_unreadable_number_warns_with_its_line() {
        let f = run(
            "assays",
            "hole_id,from,to,au_ppm\nDH1,0,1,0.4\nDH1,1,2,1.8 g/t",
            Some(&["DH1"]),
        );
        assert!(says(&f, false, "line 3"), "{f:?}");
        assert!(!f.iter().any(|f| f.refuse));
    }

    #[test]
    fn values_out_of_range_warn() {
        let f = run("collars", "hole_id,x,y,z,azimuth,dip,depth\nDH1,500,800,120,400,-60,80\nDH2,540,820,118,270,-95,95\nDH3,1,2,3,0,-90,-5", None);
        assert!(says(&f, false, "azimuth"), "{f:?}");
        assert!(says(&f, false, "dip"), "{f:?}");
        assert!(says(&f, false, "depth"), "{f:?}");
        let f = run(
            "assays",
            "hole_id,from,to,au_ppm\nDH1,2,1,0.4\nDH1,3,4,-1",
            Some(&["DH1"]),
        );
        assert!(says(&f, false, "to"), "{f:?}");
        assert!(says(&f, false, "au_ppm"), "{f:?}");
    }

    #[test]
    fn overlapping_intervals_warn() {
        let f = run(
            "assays",
            "hole_id,from,to,au_ppm\nDH1,0,2,0.4\nDH1,1.5,3,1.8",
            Some(&["DH1"]),
        );
        assert!(says(&f, false, "overlap"), "{f:?}");
    }

    #[test]
    fn a_hole_not_in_the_collars_warns() {
        let f = run("assays", ASSAYS, Some(&["DH1"]));
        assert!(says(&f, false, "DH2"), "{f:?}");
        assert_eq!(
            run("assays", ASSAYS, None),
            vec![],
            "no collars table: nothing to compare"
        );
    }

    #[test]
    fn gold_in_ppb_under_a_ppm_header_warns() {
        let f = run(
            "assays",
            "hole_id,from,to,au_ppm\nDH1,0,1,400\nDH1,1,2,1800\nDH1,2,3,35",
            Some(&["DH1"]),
        );
        assert!(says(&f, false, "ppb"), "{f:?}");
    }

    #[test]
    fn coordinates_in_degrees_warn() {
        let f = run("soil", "x,y,au_ppb\n101.7,3.9,12\n101.8,3.95,8", None);
        assert!(says(&f, false, "degrees"), "{f:?}");
    }

    #[test]
    fn an_operations_table_its_parser_refuses_is_refused() {
        let f = run(
            "operator_returns",
            "operator,month\nOperator A,2026-08",
            None,
        );
        assert!(f.iter().any(|f| f.refuse), "{f:?}");
    }
}
