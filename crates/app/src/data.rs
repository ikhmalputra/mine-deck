//! The Data centre: every table in the project, to view, filter, fix, derive,
//! join, check, import and export, with every change in a hash-chained log.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

use maud::{html, Markup, PreEscaped};
use mine_deck_engines::qaqc::{self, Limits, Verdict};

use crate::layout::{badge, number, stat};
use crate::project::Project;
use crate::store::{fmt_cell, num, parse_csv, Table};
use crate::svg::{self, Frame};

const PAGE: usize = 100;

/// The filter operators the Data centre offers.
const FILTER_OPS: [&str; 9] = [
    "=",
    "!=",
    ">",
    ">=",
    "<",
    "<=",
    "contains",
    "empty",
    "not a number",
];

pub struct Filter {
    pub col: String,
    pub op: String,
    pub val: String,
}

impl Filter {
    pub fn from(q: &HashMap<String, String>) -> Option<Filter> {
        let col = q.get("fcol").filter(|c| !c.is_empty())?.clone();
        Some(Filter {
            col,
            op: q.get("fop").cloned().unwrap_or_else(|| "=".into()),
            val: q.get("fval").cloned().unwrap_or_default(),
        })
    }

    pub fn keeps(&self, t: &Table, row: &[String]) -> bool {
        let Some(c) = t.col(&self.col) else {
            return true;
        };
        let cell = row[c].trim();
        let (a, b) = (num(cell), num(&self.val));
        match self.op.as_str() {
            "=" => match (a, b) {
                (Some(a), Some(b)) => a == b,
                _ => cell.eq_ignore_ascii_case(self.val.trim()),
            },
            "!=" => match (a, b) {
                (Some(a), Some(b)) => a != b,
                _ => !cell.eq_ignore_ascii_case(self.val.trim()),
            },
            ">" => matches!((a, b), (Some(a), Some(b)) if a > b),
            ">=" => matches!((a, b), (Some(a), Some(b)) if a >= b),
            "<" => matches!((a, b), (Some(a), Some(b)) if a < b),
            "<=" => matches!((a, b), (Some(a), Some(b)) if a <= b),
            "contains" => cell.to_lowercase().contains(&self.val.to_lowercase()),
            "empty" => cell.is_empty(),
            "not a number" => a.is_none(),
            _ => true,
        }
    }

    pub fn describe(&self) -> String {
        format!("{} {} {}", self.col, self.op, self.val)
    }
}

fn q<'a>(q: &'a HashMap<String, String>, k: &str) -> &'a str {
    q.get(k).map(String::as_str).unwrap_or("")
}

/// Apply one change to the project. Returns a message for the user.
pub fn apply(p: &mut Project, f: &HashMap<String, String>) -> Result<String, String> {
    let table = q(f, "table").to_string();
    let op = q(f, "op").to_string();
    if op == "join" {
        return join(p, f);
    }
    if op == "drop_table" {
        let before = p.tables.len();
        p.tables.retain(|t| t.name != table);
        if p.tables.len() == before {
            return Err(format!("There is no table called {table}."));
        }
        p.record(&table, "drop table", String::new(), 0);
        p.touch();
        return Ok(format!("Table {table} removed."));
    }
    let filter = Filter::from(f);
    let t = p
        .table_mut(&table)
        .ok_or_else(|| format!("There is no table called {table}."))?;
    let col_of = |t: &Table, k: &str| -> Result<usize, String> {
        let name = q(f, k);
        t.col(name)
            .ok_or_else(|| format!("Table {} has no column \"{name}\".", t.name))
    };
    let (action, detail, n) = match op.as_str() {
        "edit" => {
            let row: usize = q(f, "row")
                .parse()
                .map_err(|_| "Say which row to edit.".to_string())?;
            let c = col_of(t, "col")?;
            let r = t
                .rows
                .get_mut(row)
                .ok_or_else(|| format!("There is no row {}.", row + 1))?;
            let old = std::mem::replace(&mut r[c], q(f, "value").trim().to_string());
            (
                "edit cell",
                format!(
                    "row {} {}: \"{old}\" → \"{}\"",
                    row + 1,
                    t.columns[c],
                    q(f, "value").trim()
                ),
                1,
            )
        }
        "delete_rows" => {
            let fl = filter.ok_or("Set a filter first: only the rows it shows are deleted.")?;
            // An unknown column or operator keeps every row, so it would delete them all.
            if t.col(&fl.col).is_none() || !FILTER_OPS.contains(&fl.op.as_str()) {
                return Err(format!(
                    "Nothing deleted: the filter {} does not apply to {}.",
                    fl.describe(),
                    t.name
                ));
            }
            let before = t.rows.len();
            let snapshot = t.clone();
            t.rows.retain(|r| !fl.keeps(&snapshot, r));
            let n = before - t.rows.len();
            ("delete rows", format!("where {}", fl.describe()), n)
        }
        "below_dl" => {
            let c = col_of(t, "col")?;
            let mut n = 0;
            for r in t.rows.iter_mut() {
                if let Some(dl) = r[c].trim().strip_prefix('<').and_then(num) {
                    r[c] = fmt_cell(dl / 2.0);
                    n += 1;
                }
            }
            (
                "below detection",
                format!("{}: \"<DL\" → DL ÷ 2", t.columns[c]),
                n,
            )
        }
        "topcut" => {
            let c = col_of(t, "col")?;
            let cap = num(q(f, "value")).ok_or("Give the top cut as a number.")?;
            let mut n = 0;
            for r in t.rows.iter_mut() {
                if num(&r[c]).is_some_and(|v| v > cap) {
                    r[c] = fmt_cell(cap);
                    n += 1;
                }
            }
            ("top cut", format!("{} capped at {cap}", t.columns[c]), n)
        }
        "derive" => {
            let a = col_of(t, "col")?;
            let name = q(f, "new").trim().to_string();
            if name.is_empty() {
                return Err("Name the new column.".into());
            }
            if t.col(&name).is_some() {
                return Err(format!("Column {name} already exists."));
            }
            let operand = q(f, "operand").trim().to_string();
            let b_col = t.col(&operand);
            let b_num = num(&operand);
            if b_col.is_none() && b_num.is_none() {
                return Err(format!("\"{operand}\" is neither a column nor a number."));
            }
            let o = q(f, "arith").to_string();
            let mut n = 0;
            for r in t.rows.iter_mut() {
                let x = num(&r[a]);
                let y = b_col.map_or(b_num, |k| num(&r[k]));
                let v = match (x, y) {
                    (Some(x), Some(y)) => match o.as_str() {
                        "+" => Some(x + y),
                        "-" => Some(x - y),
                        "*" => Some(x * y),
                        "/" if y != 0.0 => Some(x / y),
                        "log10" if x > 0.0 => Some(x.log10()),
                        _ => None,
                    },
                    _ => None,
                };
                r.push(v.map(fmt_cell).unwrap_or_default());
                n += usize::from(v.is_some());
            }
            t.columns.push(name.clone());
            (
                "derive column",
                format!("{name} = {} {o} {operand}", t.columns[a]),
                n,
            )
        }
        "pahang_grid" => {
            let lat = col_of(t, "lat")?;
            let lon = col_of(t, "lon")?;
            for name in ["pg_east", "pg_north"] {
                if t.col(name).is_some() {
                    return Err(format!("Column {name} already exists. Remove it first."));
                }
            }
            let grid = mine_deck_engines::datums::pahang_grid();
            let decode = q(f, "packed") == "1";
            let mut n = 0;
            for r in t.rows.iter_mut() {
                let ll = num(&r[lat]).zip(num(&r[lon])).map(|(a, b)| {
                    if decode {
                        (
                            mine_deck_engines::datums::packed_dms(a),
                            mine_deck_engines::datums::packed_dms(b),
                        )
                    } else {
                        (a, b)
                    }
                });
                match ll.filter(|(a, b)| a.abs() <= 90.0 && b.abs() <= 180.0) {
                    Some((a, b)) => {
                        let (e, nn) = mine_deck_engines::datums::cassini_forward(&grid, a, b);
                        r.push(format!("{e:.3}"));
                        r.push(format!("{nn:.3}"));
                        n += 1;
                    }
                    None => {
                        r.push(String::new());
                        r.push(String::new());
                    }
                }
            }
            t.columns.push("pg_east".into());
            t.columns.push("pg_north".into());
            (
                "project to Pahang Grid",
                format!(
                    "{}, {} (GDM2000{}) → pg_east, pg_north (EPSG:3379, m)",
                    t.columns[lat],
                    t.columns[lon],
                    if decode { ", packed DMS" } else { "" }
                ),
                n,
            )
        }
        "rename_col" => {
            let c = col_of(t, "col")?;
            let new = q(f, "new").trim().to_string();
            if new.is_empty() {
                return Err("Give the new name.".into());
            }
            let old = std::mem::replace(&mut t.columns[c], new.clone());
            ("rename column", format!("{old} → {new}"), 0)
        }
        "drop_col" => {
            let c = col_of(t, "col")?;
            let name = t.columns.remove(c);
            for r in t.rows.iter_mut() {
                r.remove(c);
            }
            ("drop column", name, t.rows.len())
        }
        "sort" => {
            let c = col_of(t, "col")?;
            let desc = q(f, "desc") == "1";
            t.rows.sort_by(|x, y| {
                // Numbers first, then text: one total order, or sort_by may panic.
                let o = match (num(&x[c]), num(&y[c])) {
                    (Some(a), Some(b)) => a.total_cmp(&b),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => x[c].cmp(&y[c]),
                };
                if desc {
                    o.reverse()
                } else {
                    o
                }
            });
            (
                "sort",
                format!(
                    "by {}{}",
                    t.columns[c],
                    if desc { " descending" } else { "" }
                ),
                t.rows.len(),
            )
        }
        _ => return Err(format!("Unknown change \"{op}\".")),
    };
    p.record(&table, action, detail.clone(), n);
    p.touch();
    Ok(format!("{action}: {detail} ({n} rows)"))
}

fn join(p: &mut Project, f: &HashMap<String, String>) -> Result<String, String> {
    let (lt, rt) = (q(f, "table"), q(f, "right"));
    let l = p
        .table(lt)
        .ok_or_else(|| format!("There is no table called {lt}."))?;
    let r = p
        .table(rt)
        .ok_or_else(|| format!("There is no table called {rt}."))?;
    let lk = l
        .col(q(f, "key"))
        .ok_or_else(|| format!("{lt} has no column \"{}\".", q(f, "key")))?;
    let rk = r
        .col(q(f, "rkey"))
        .ok_or_else(|| format!("{rt} has no column \"{}\".", q(f, "rkey")))?;
    let name = q(f, "new").trim();
    let name = if name.is_empty() {
        format!("{lt}_{rt}")
    } else {
        name.to_string()
    };
    if p.table(&name).is_some() {
        return Err(format!("A table called {name} already exists."));
    }
    let mut index: HashMap<&str, &Vec<String>> = HashMap::new();
    for row in &r.rows {
        index.entry(row[rk].as_str()).or_insert(row);
    }
    let extra: Vec<usize> = (0..r.columns.len()).filter(|&k| k != rk).collect();
    let mut t = Table::new(
        &name,
        &format!(
            "{lt} joined to {rt} on {} = {}",
            l.columns[lk], r.columns[rk]
        ),
        &[],
    );
    t.columns = l.columns.clone();
    for &k in &extra {
        let c = &r.columns[k];
        t.columns.push(if l.col(c).is_some() {
            format!("{rt}.{c}")
        } else {
            c.clone()
        });
    }
    let mut matched = 0;
    for row in &l.rows {
        let mut out = row.clone();
        match index.get(row[lk].as_str()) {
            Some(m) => {
                matched += 1;
                out.extend(extra.iter().map(|&k| m[k].clone()));
            }
            None => out.extend(extra.iter().map(|_| String::new())),
        }
        t.rows.push(out);
    }
    let n = t.rows.len();
    p.tables.push(t);
    p.record(
        &name,
        "join",
        format!("{lt} ⟕ {rt}: {matched} of {n} rows matched"),
        n,
    );
    p.touch();
    Ok(format!("New table {name}: {matched} of {n} rows matched."))
}

/// Lab results onto rows already in `name` (the field plan's stations),
/// matched on the file's first column. Blank lab cells keep the old value;
/// columns the table lacks are added.
fn fill(
    p: &mut Project,
    name: &str,
    header: &[String],
    rows: &[Vec<String>],
    file: String,
) -> Result<String, String> {
    let t = p.table_mut(name).ok_or_else(|| {
        format!("There is no table called {name} to fill. Import the field plan first.")
    })?;
    let key = t.col(&header[0]).ok_or_else(|| {
        format!(
            "{name} has no column \"{}\" to match the file's first column on.",
            header[0]
        )
    })?;
    let index: HashMap<String, usize> = t
        .rows
        .iter()
        .enumerate()
        .map(|(i, r)| (r[key].trim().to_string(), i))
        .collect();
    let (hits, unknown): (Vec<&Vec<String>>, Vec<&Vec<String>>) =
        rows.iter().partition(|r| index.contains_key(r[0].trim()));
    if hits.is_empty() {
        return Err(format!(
            "None of the file's {} IDs match a row of {name}.",
            rows.len()
        ));
    }
    let cols: Vec<usize> = header[1..]
        .iter()
        .map(|h| {
            t.col(h).unwrap_or_else(|| {
                t.columns.push(h.clone());
                t.rows.iter_mut().for_each(|r| r.push(String::new()));
                t.columns.len() - 1
            })
        })
        .collect();
    let mut filled = std::collections::HashSet::new();
    let mut replaced = 0;
    for r in &hits {
        let i = index[r[0].trim()];
        filled.insert(i);
        for (v, &k) in r[1..].iter().map(|v| v.trim()).zip(&cols) {
            let old = &mut t.rows[i][k];
            if v.is_empty() {
                continue;
            }
            if !old.trim().is_empty() && old.trim() != v {
                replaced += 1;
            }
            *old = v.to_string();
        }
    }
    let mut msg = format!(
        "Filled {} of {} stations in {name} from {} lab rows",
        filled.len(),
        t.rows.len(),
        rows.len()
    );
    if replaced > 0 {
        let s = if replaced == 1 { "" } else { "s" };
        let _ = write!(msg, "; {replaced} earlier value{s} replaced");
    }
    if !unknown.is_empty() {
        let ids: Vec<&str> = unknown.iter().take(5).map(|r| r[0].trim()).collect();
        let more = if unknown.len() > 5 { ", …" } else { "" };
        let _ = write!(
            msg,
            "; {} no station: {}{more}",
            if unknown.len() == 1 {
                "1 lab ID matches".to_string()
            } else {
                format!("{} lab IDs match", unknown.len())
            },
            ids.join(", ")
        );
    }
    msg.push('.');
    let sha = p.table(name).map(Table::sha256);
    p.log.record(
        name,
        "import (fill)",
        msg.clone(),
        hits.len(),
        sha,
        Some(file),
    );
    p.touch();
    Ok(msg)
}

/// Import CSV text as a new table, a replacement, or extra rows.
#[cfg(test)]
pub fn import(p: &mut Project, name: &str, mode: &str, text: &str) -> Result<String, String> {
    import_file(
        p,
        name,
        mode,
        text,
        crate::store::sha256_hex(text.as_bytes()),
    )
}

/// `import`, logging `file` as the hash of the bytes as sent: a file that is
/// not UTF-8 changes when it is read as text.
pub fn import_file(
    p: &mut Project,
    name: &str,
    mode: &str,
    text: &str,
    file: String,
) -> Result<String, String> {
    let name: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    if name.is_empty() {
        return Err("Name the table.".into());
    }
    let (header, rows) = parse_csv(text)?;
    if mode == "fill" {
        return fill(p, &name, &header, &rows, file);
    }
    let ids: Option<std::collections::HashSet<String>> = p
        .table("collars")
        .filter(|_| name != "collars")
        .and_then(|t| Some((t, t.col("hole_id")?)))
        .map(|(t, k)| t.rows.iter().map(|r| r[k].trim().to_string()).collect());
    let found = mine_deck_engines::intake::check(&name, &header, &rows, ids.as_ref());
    let say = |refuse: bool| {
        found
            .iter()
            .filter(|f| f.refuse == refuse)
            .map(|f| f.text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    if found.iter().any(|f| f.refuse) {
        return Err(format!("Not imported; nothing changed. {}", say(true)));
    }
    let warned = found.len();
    let n = rows.len();
    match (p.table_mut(&name), mode) {
        (Some(t), "append") => {
            let map: Vec<Option<usize>> = t
                .columns
                .iter()
                .map(|c| header.iter().position(|h| h.eq_ignore_ascii_case(c)))
                .collect();
            if map.iter().all(Option::is_none) {
                return Err(format!("None of the file's columns match table {name}."));
            }
            for r in rows {
                t.rows.push(
                    map.iter()
                        .map(|k| k.map(|k| r[k].clone()).unwrap_or_default())
                        .collect(),
                );
            }
        }
        (Some(t), _) => {
            t.columns = header;
            t.rows = rows;
        }
        (None, _) => {
            let mut t = Table::new(&name, "Imported", &[]);
            t.columns = header;
            t.rows = rows;
            p.tables.push(t);
        }
    }
    let action = if mode == "append" {
        "import (append)"
    } else {
        "import"
    };
    let sha = p.table(&name).map(Table::sha256);
    let checked = match warned {
        0 => "intake check: no finding".to_string(),
        w => format!("intake check: {w} warning{}", if w == 1 { "" } else { "s" }),
    };
    p.log.record(&name, action, checked, n, sha, Some(file));
    p.touch();
    match warned {
        0 => Ok(format!("Imported {n} rows into {name}.")),
        _ => Ok(format!(
            "Imported {n} rows into {name}. Check: {}",
            say(false)
        )),
    }
}

pub fn page(p: &Project, qs: &HashMap<String, String>) -> Markup {
    let tab = qs.get("tab").map(String::as_str).unwrap_or("scene");
    let msg = qs.get("msg");
    let err = qs.get("err");
    let tabs = [
        ("scene", "In 3-D: the lab stream"),
        ("tables", "Tables"),
        ("quality", "Quality (QA/QC)"),
        ("log", "Change log"),
        ("rules", "Company rules"),
        ("import", "Import and export"),
    ];
    html! {
        div.crumb { "Data centre · every table in the project; every change is written to a tamper-evident log" }
        @if let Some(m) = msg { div.flash { (m) } }
        @if let Some(e) = err { div.flash.err { (e) } }
        div.tabs {
            @for (k, label) in tabs { a href={"/data?tab=" (k)} class=@if k == tab { "on" } { (label) } }
        }
        @match tab {
            "scene" => (crate::live::data_hero(scene_side(p, qs))),
            "quality" => (quality(p, qs)),
            "log" => (log(p)),
            "rules" => (crate::rules::page(p)),
            "import" => (import_page(p, qs)),
            _ => (tables(p, qs)),
        }
    }
}

fn tables(p: &Project, qs: &HashMap<String, String>) -> Markup {
    let name = qs.get("table").map(String::as_str).unwrap_or("assays");
    let Some(t) = p.table(name).or(p.tables.first()) else {
        return html! { p { "There are no tables yet. Import one." } };
    };
    let filter = Filter::from(qs);
    let rows: Vec<usize> = (0..t.rows.len())
        .filter(|&i| filter.as_ref().is_none_or(|f| f.keeps(t, &t.rows[i])))
        .collect();
    let page: usize = qs
        .get("page")
        .and_then(|v| v.parse().ok())
        .unwrap_or(1)
        .max(1);
    let pages = rows.len().div_ceil(PAGE).max(1);
    let page = page.min(pages);
    let shown = &rows[(page - 1) * PAGE..(page * PAGE).min(rows.len())];
    let numeric: Vec<&String> = t
        .columns
        .iter()
        .enumerate()
        .filter(|(k, _)| t.numbers(*k).len() * 2 > t.rows.len())
        .map(|(_, c)| c)
        .collect();
    let stat_col = qs
        .get("scol")
        .cloned()
        .filter(|c| t.col(c).is_some())
        .or_else(|| {
            numeric
                .iter()
                .find(|c| c.contains("au"))
                .or(numeric.last())
                .map(|c| c.to_string())
        });
    let ycol = qs.get("ycol").cloned().filter(|c| t.col(c).is_some());
    let fq = filter
        .as_ref()
        .map(|f| {
            format!(
                "&fcol={}&fop={}&fval={}",
                enc(&f.col),
                enc(&f.op),
                enc(&f.val)
            )
        })
        .unwrap_or_default();
    let base = format!("/data?table={}{}", enc(&t.name), fq);
    html! {
        div.tri {
            div.pn.tlist {
                div.ph { span.eb { (p.tables.len()) " tables" } }
                @let most = p.tables.iter().map(|x| x.rows.len()).max().unwrap_or(1).max(2) as f64;
                @for x in &p.tables {
                    a href={"/data?table=" (enc(&x.name))} title=(x.about) class=@if x.name == t.name { "trow on" } @else { "trow" } {
                        span.mono { (x.name) }
                        span.cnt { (x.rows.len()) i style={"width:" (format!("{:.0}", ((x.rows.len() as f64 + 1.0).ln() / most.ln() * 100.0).min(100.0))) "%"} {} }
                    }
                }
                div.ft { "rows, log scale" }
            }
            div {
                div.card {
                    form.row method="get" action="/data" {
                        input type="hidden" name="table" value=(t.name);
                        b.tname { (t.name) }
                        span.muted.small { (rows.len()) " of " (t.rows.len()) " rows · " (t.about) }
                        span.brk {}
                        select name="fcol" { option value="" { "filter column…" } @for c in &t.columns { option value=(c) selected[filter.as_ref().is_some_and(|f| &f.col == c)] { (c) } } }
                        select name="fop" { @for o in FILTER_OPS { option selected[filter.as_ref().is_some_and(|f| f.op == o)] { (o) } } }
                        input name="fval" placeholder="value" size="10" value=(filter.as_ref().map(|f| f.val.clone()).unwrap_or_default());
                        button { "Filter" }
                        @if filter.is_some() { a.btn.sec href={"/data?table=" (enc(&t.name))} { "Clear" } }
                        a.btn.sec href={"/data/export/" (enc(&t.name)) ".csv"} { "Export CSV" }
                    }
                    p.small.muted style="margin:6px 0" { "Double-click a cell to edit it. Click a column name to sort." }
                    div.scroll {
                        table.t #grid data-table=(t.name) {
                            thead { tr {
                                th.n { "row" }
                                @for c in &t.columns {
                                    th { form method="post" action="/data/op" style="display:inline" {
                                        input type="hidden" name="table" value=(t.name); input type="hidden" name="op" value="sort"; input type="hidden" name="col" value=(c);
                                        input type="hidden" name="desc" value=(if qs.get("sorted").is_some_and(|s| s == c) { "1" } else { "0" });
                                        input type="hidden" name="back" value=(format!("{base}&sorted={}", enc(c)));
                                        button.sortb title="Sort by this column" { (c) }
                                    } }
                                }
                            } }
                            tbody {
                                @for &i in shown {
                                    tr data-row=(i) {
                                        td.n.muted { (i + 1) }
                                        @for (k, cell) in t.rows[i].iter().enumerate() {
                                            td class=@if cell.starts_with('<') { "n bad" } @else if num(cell).is_some() { "n" } data-col=(t.columns[k]) { (cell) }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    div.row style="margin-top:8px" {
                        span.muted.small { "Page " (page) " of " (pages) }
                        @if page > 1 { a.btn.sec href={(base) "&page=" (page - 1)} { "← Previous" } }
                        @if page < pages { a.btn.sec href={(base) "&page=" (page + 1)} { "Next →" } }
                    }
                }
                @if let Some(sc) = &stat_col {
                    (stats_panel(t, &rows, sc, ycol.as_deref(), &base, &numeric))
                }
            }
            div.pn.chg {
                div.ph { span.eb { "Change this table" } @if p.log.verify().is_ok() { span.vd.ok { "log verified" } } }
                (ops_forms(p, t, filter.as_ref()))
                p.small.muted { "Discovery, Exploration and the pack use the new values as soon as they change." }
                div.ft { "E1 custody ledger · E4 datums" }
            }
        }
        (PreEscaped(EDIT_JS))
    }
}

fn stats_panel(
    t: &Table,
    rows: &[usize],
    sc: &str,
    ycol: Option<&str>,
    base: &str,
    numeric: &[&String],
) -> Markup {
    let k = t.col(sc).expect("checked");
    let mut v: Vec<f64> = rows.iter().filter_map(|&i| num(&t.rows[i][k])).collect();
    let missing = rows.len() - v.len();
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let mean = v.iter().sum::<f64>() / n.max(1) as f64;
    let sd = (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>()
        / n.max(2).saturating_sub(1) as f64)
        .sqrt();
    let pct = |q: f64| {
        if n == 0 {
            f64::NAN
        } else {
            mine_deck_engines::economics::percentile(&v, q)
        }
    };
    let skewed = n > 10 && mean > 2.0 * pct(0.5) && v[0] > 0.0;
    let hist_vals: Vec<f64> = if skewed {
        v.iter().map(|x| x.max(1e-6).log10()).collect()
    } else {
        v.clone()
    };
    let scatter = ycol.and_then(|y| t.col(y)).map(|yk| {
        let pts: Vec<(f64, f64)> = rows
            .iter()
            .filter_map(|&i| Some((num(&t.rows[i][k])?, num(&t.rows[i][yk])?)))
            .collect();
        let positive = pts.iter().all(|(a, b)| *a > 0.0 && *b > 0.0);
        let r = pearson(&pts);
        (
            svg::scatter(&pts, sc, ycol.unwrap_or(""), positive),
            r,
            pts.len(),
        )
    });
    html! {
        div.grid.g2e style="margin-top:14px" {
            div.card {
                form.row method="get" action="/data" style="margin-bottom:8px" {
                    input type="hidden" name="table" value=(t.name);
                    h2 style="margin:0" { "Statistics of" }
                    select name="scol" onchange="this.form.submit()" { @for c in numeric { option selected[*c == sc] { (c) } } }
                    span.small.muted { "for the rows shown" }
                }
                div.stats style="grid-template-columns:repeat(4,1fr)" {
                    (stat("count", &n.to_string(), &if missing > 0 { format!("{missing} blank or text") } else { String::new() }))
                    (stat("mean", &fmt4(mean), &format!("sd {}", fmt4(sd))))
                    (stat("median", &fmt4(pct(0.5)), &format!("P25 {} · P75 {}", fmt4(pct(0.25)), fmt4(pct(0.75)))))
                    (stat("range", &format!("{}–{}", fmt4(*v.first().unwrap_or(&f64::NAN)), fmt4(*v.last().unwrap_or(&f64::NAN))), &format!("P97.5 {}", fmt4(pct(0.975)))))
                }
                (PreEscaped(svg::histogram(&hist_vals, 30, &if skewed { format!("log₁₀ {sc}") } else { sc.to_string() }, &[])))
                @if skewed { p.small.muted { "The values are strongly skewed, so the histogram is drawn on a log scale. A top cut near P97.5 is a common first look at outliers." } }
            }
            div.card {
                form.row method="get" action="/data" style="margin-bottom:8px" {
                    input type="hidden" name="table" value=(t.name);
                    input type="hidden" name="scol" value=(sc);
                    h2 style="margin:0" { "Plot " (sc) " against" }
                    select name="ycol" onchange="this.form.submit()" { option value="" { "choose…" } @for c in numeric { option selected[ycol == Some(c.as_str())] { (c) } } }
                }
                @match scatter {
                    Some((svg, r, n)) => {
                        (PreEscaped(svg))
                        p.small.muted { (n) " pairs · Pearson r = " (format!("{r:.3}")) }
                    }
                    None => p.muted { "Choose a second column to see how the two relate." }
                }
                p.small.muted { a href=(base) { "Back to all rows" } }
            }
        }
    }
}

fn pearson(p: &[(f64, f64)]) -> f64 {
    let n = p.len() as f64;
    if n < 2.0 {
        return f64::NAN;
    }
    let (mx, my) = (
        p.iter().map(|a| a.0).sum::<f64>() / n,
        p.iter().map(|a| a.1).sum::<f64>() / n,
    );
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (x, y) in p {
        sxy += (x - mx) * (y - my);
        sxx += (x - mx).powi(2);
        syy += (y - my).powi(2);
    }
    sxy / (sxx * syy).sqrt()
}

fn fmt4(v: f64) -> String {
    if !v.is_finite() {
        "–".into()
    } else if v.abs() >= 1000.0 {
        format!("{v:.0}")
    } else if v.abs() >= 10.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.3}")
    }
}

pub fn enc(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            o.push(b as char);
        } else {
            let _ = write!(o, "%{b:02X}");
        }
    }
    o
}

fn col_select(t: &Table, name: &str) -> Markup {
    // Preselect the gold column where there is one.
    let pick = t
        .columns
        .iter()
        .position(|c| c.to_lowercase().starts_with("au"))
        .unwrap_or(0);
    html! { select name=(name) { @for (k, c) in t.columns.iter().enumerate() { option selected[k == pick && name == "col"] { (c) } } } }
}

fn named_select(t: &Table, name: &str, hint: &str) -> Markup {
    let pick = t
        .columns
        .iter()
        .position(|c| c.to_lowercase().starts_with(hint))
        .unwrap_or(0);
    html! { select name=(name) { @for (k, c) in t.columns.iter().enumerate() { option selected[k == pick] { (c) } } } }
}

fn ops_forms(p: &Project, t: &Table, filter: Option<&Filter>) -> Markup {
    let hidden = |op: &str| html! { input type="hidden" name="table" value=(t.name); input type="hidden" name="op" value=(op); };
    html! {
        details open {
            summary { "Below-detection values" }
            form.row method="post" action="/data/op" { (hidden("below_dl")) (col_select(t, "col")) button { "Set “<DL” to DL ÷ 2" } }
        }
        details {
            summary { "Top-cut outliers" }
            form.row method="post" action="/data/op" { (hidden("topcut")) (col_select(t, "col")) input name="value" placeholder="cap" size="6"; button { "Cap" } }
        }
        details {
            summary { "New column from a calculation" }
            form method="post" action="/data/op" {
                (hidden("derive"))
                div.row { input name="new" placeholder="new column" size="12"; "=" (col_select(t, "col"))
                select name="arith" { option value="*" { "×" } option value="/" { "÷" } option value="+" { "+" } option value="-" { "−" } option value="log10" { "log₁₀ (ignore right side)" } }
                input name="operand" placeholder="column or number" size="12" value="1";
                button { "Add" } }
                p.small.muted { "For example, au_ppb = au_ppm × 1000, or grade_x_length = au_ppm × length." }
            }
        }
        details {
            summary { "Latitude/longitude to Pahang Grid" }
            form method="post" action="/data/op" {
                (hidden("pahang_grid"))
                div.row { label { "latitude" (named_select(t, "lat", "lat")) } label { "longitude" (named_select(t, "lon", "lon")) }
                label.small { input type="checkbox" name="packed" value="1"; " packed DMS (DDD.MMSS)" }
                button { "Add pg_east, pg_north" } }
                p.small.muted { "GDM2000 / Pahang Grid (EPSG:3379), Cassini–Soldner. E4" (badge("ref")) " reproduces the IOGP GN7-2 worked example to 0.01 link and PROJ's Pahang value to 1 mm. No datum shift: give GDM2000 coordinates." }
            }
        }
        details {
            summary { "Join another table" }
            form method="post" action="/data/op" {
                (hidden("join"))
                div.row { label { "key here" (col_select(t, "key")) }
                label { "table" select name="right" { @for x in &p.tables { @if x.name != t.name { option { (x.name) } } } } }
                label { "its key" input name="rkey" value="hole_id" size="10"; } }
                div.row style="margin-top:6px" { input name="new" placeholder="new table name" size="16"; button { "Join" } }
                p.small.muted { "A left join: every row here, with the first matching row from the other table." }
            }
        }
        details {
            summary { "Rename or remove a column" }
            form.row method="post" action="/data/op" { (hidden("rename_col")) (col_select(t, "col")) input name="new" placeholder="new name" size="10"; button.sec { "Rename" } }
            form.row method="post" action="/data/op" style="margin-top:6px" { (hidden("drop_col")) (col_select(t, "col")) button.sec { "Remove column" } }
        }
        details {
            summary { "Delete the filtered rows" }
            @match filter {
                Some(f) => form method="post" action="/data/op" {
                    (hidden("delete_rows"))
                    input type="hidden" name="fcol" value=(f.col); input type="hidden" name="fop" value=(f.op); input type="hidden" name="fval" value=(f.val);
                    p.small { "Deletes every row where " b { (f.describe()) } "." }
                    button { "Delete these rows" }
                },
                None => p.small.muted { "Filter the table first; only the rows the filter shows are deleted." },
            }
        }
        details {
            summary { "Remove this table" }
            form method="post" action="/data/op" { (hidden("drop_table")) button.sec { "Remove table " (t.name) } }
        }
    }
}

const EDIT_JS: &str = r#"<script>
(function(){
  var g=document.getElementById('grid');if(!g)return;
  g.addEventListener('dblclick',function(e){
    var td=e.target.closest('td[data-col]');if(!td||td.querySelector('input'))return;
    var old=td.textContent;var i=document.createElement('input');i.value=old;i.style.width=Math.max(60,td.offsetWidth-10)+'px';
    td.textContent='';td.appendChild(i);i.focus();i.select();
    var finished=false;
    function done(save){
      if(finished)return;finished=true;
      if(!save||i.value===old){td.textContent=old;return;}
      var b=new URLSearchParams({table:g.dataset.table,op:'edit',row:td.parentElement.dataset.row,col:td.dataset.col,value:i.value,back:location.pathname+location.search});
      fetch('/data/op',{method:'POST',body:b,headers:{'Content-Type':'application/x-www-form-urlencoded'}}).then(function(){td.textContent=i.value;td.classList.add('edited');});
    }
    i.addEventListener('keydown',function(k){if(k.key==='Enter')done(true);if(k.key==='Escape')done(false);});
    i.addEventListener('blur',function(){done(true)});
  });
})();
</script>
<style>.tri{display:grid;grid-template-columns:220px minmax(0,1fr) 330px;gap:16px;align-items:start}.tri>div>.card:first-child,.tri .pn{margin-top:0}
.trow{display:flex;justify-content:space-between;align-items:center;gap:10px;padding:6px 8px;border-radius:4px;color:var(--ink);text-decoration:none;font-size:12.5px}.trow:hover,.trow.on{background:var(--panel2)}.trow.on{box-shadow:inset 3px 0 0 var(--acc)}
.trow .cnt{display:flex;flex-direction:column;align-items:flex-end;gap:3px;font:11px var(--mono);color:var(--muted);width:64px}.trow .cnt i{display:block;height:3px;background:var(--acc2);border-radius:1px}
b.tname{font:600 18px var(--mono)}.tri form.row{flex-wrap:wrap}.tri .brk{flex-basis:100%;height:0}.tri form.row select,.tri form.row input{width:auto;flex:none}.chg details{border-bottom:1px solid var(--line);padding:8px 0}.chg summary{font-weight:600;cursor:pointer}.chg form{margin-top:6px}.chg .row{flex-wrap:wrap}
button.sortb{background:none;border:0;color:var(--muted);padding:0;font-weight:600}button.sortb:hover{color:var(--acc)}
td.edited{background:#2a3a22!important}</style>"#;

// ---------------------------------------------------------------- QA/QC

pub struct Qc {
    pub crm: BTreeMap<String, Vec<(String, String, f64, f64, f64, f64, Verdict)>>, // id, batch, value, cert, sd, z, verdict
    pub blanks: Vec<(String, String, f64, f64, Verdict)>,
    pub dups: Vec<(String, f64, f64, f64, Verdict)>,
    pub skipped: usize,
}

pub fn limits(qs: &HashMap<String, String>) -> Limits {
    let d = Limits::default();
    let g = |k: &str, v: f64| qs.get(k).and_then(|x| num(x)).unwrap_or(v);
    Limits {
        crm_warn_sd: g("warn", d.crm_warn_sd),
        crm_fail_sd: g("fail", d.crm_fail_sd),
        blank_multiple: g("blankx", d.blank_multiple),
        dup_hard_pct: g("hard", d.dup_hard_pct),
        dup_pass_share: g("dupshare", d.dup_pass_share * 100.0) / 100.0,
    }
}

pub fn run_qc(p: &Project, lim: &Limits) -> Option<Qc> {
    let t = p.table("qaqc")?;
    let c = |n: &str| t.col(n);
    let (id, batch, ty, std, val) = (
        c("control_id")?,
        c("batch")?,
        c("type")?,
        c("standard")?,
        c("value")?,
    );
    let (cert, sd, dl, orig, ov) = (
        c("certified"),
        c("sd"),
        c("detection_limit"),
        c("original_id"),
        c("original_value"),
    );
    let mut qc = Qc {
        crm: BTreeMap::new(),
        blanks: Vec::new(),
        dups: Vec::new(),
        skipped: 0,
    };
    let get = |r: &Vec<String>, k: Option<usize>| k.and_then(|k| num(&r[k]));
    for r in &t.rows {
        let Some(v) = num(&r[val]) else {
            qc.skipped += 1;
            continue;
        };
        match r[ty].to_uppercase().as_str() {
            "CRM" | "STD" | "STANDARD" => match (get(r, cert), get(r, sd)) {
                (Some(ce), Some(s)) if s > 0.0 => {
                    let (z, verdict) = qaqc::crm(v, ce, s, lim);
                    qc.crm.entry(r[std].clone()).or_default().push((
                        r[id].clone(),
                        r[batch].clone(),
                        v,
                        ce,
                        s,
                        z,
                        verdict,
                    ));
                }
                _ => qc.skipped += 1,
            },
            "BLANK" => match get(r, dl) {
                Some(d) => qc.blanks.push((
                    r[id].clone(),
                    r[batch].clone(),
                    v,
                    d,
                    qaqc::blank(v, d, lim),
                )),
                None => qc.skipped += 1,
            },
            "DUP" | "DUPLICATE" => match get(r, ov) {
                Some(o) => {
                    let (h, verdict) = qaqc::duplicate(o, v, lim);
                    let oid = orig.map(|k| r[k].clone()).unwrap_or_default();
                    qc.dups.push((oid, o, v, h, verdict));
                }
                None => qc.skipped += 1,
            },
            _ => qc.skipped += 1,
        }
    }
    Some(qc)
}

fn control_chart(
    name: &str,
    rows: &[(String, String, f64, f64, f64, f64, Verdict)],
    lim: &Limits,
) -> String {
    let n = rows.len();
    let (cert, sd) = (rows[0].3, rows[0].4);
    let lo = rows
        .iter()
        .map(|r| r.2)
        .fold(cert - (lim.crm_fail_sd + 0.8) * sd, f64::min);
    let hi = rows
        .iter()
        .map(|r| r.2)
        .fold(cert + (lim.crm_fail_sd + 0.8) * sd, f64::max);
    let f = Frame {
        x0: 0.0,
        x1: (n.max(2) - 1) as f64,
        y0: lo,
        y1: hi,
        w: 520.0,
        h: 200.0,
        pad: 42.0,
    };
    let mut s = f.open("chart");
    s.push_str(&f.axes("order of analysis", "g/t"));
    for (k, cls, col) in [
        (0.0, "c", "#8fa3bf"),
        (lim.crm_warn_sd, "w", "#e2a03f"),
        (-lim.crm_warn_sd, "w", "#e2a03f"),
        (lim.crm_fail_sd, "f", "#e0604f"),
        (-lim.crm_fail_sd, "f", "#e0604f"),
    ] {
        let y = f.py(cert + k * sd);
        let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"{col}\" stroke-dasharray=\"{}\" />", f.pad, f.w - f.pad, if cls == "c" { "0" } else { "5 4" });
    }
    let pts: Vec<String> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| format!("{:.1},{:.1}", f.px(i as f64), f.py(r.2)))
        .collect();
    let _ = write!(
        s,
        "<polyline points=\"{}\" fill=none stroke=\"#4fb3a9\" stroke-opacity=.5 />",
        pts.join(" ")
    );
    for (i, r) in rows.iter().enumerate() {
        let col = match r.6 {
            Verdict::Pass => "#58b87a",
            Verdict::Warn => "#e2a03f",
            Verdict::Fail => "#e0604f",
        };
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=3.4 fill=\"{col}\"><title>{} batch {}: {} (z = {:.1})</title></circle>", f.px(i as f64), f.py(r.2), svg::esc(&r.0), svg::esc(&r.1), r.2, r.5);
    }
    let _ = write!(s, "<text x=\"{:.1}\" y=\"14\" style=\"fill:#e6ebf3;font-weight:600\">{} · certified {cert} ± {sd}</text></svg>", f.pad, svg::esc(name));
    s
}

fn quality(p: &Project, qs: &HashMap<String, String>) -> Markup {
    let lim = limits(qs);
    let Some(qc) = run_qc(p, &lim) else {
        return html! { p.card { "Quality checks need a table called qaqc with columns control_id, batch, type, standard, value, certified, sd, detection_limit, original_id and original_value." } };
    };
    let count = |v: Verdict| qc.crm.values().flatten().filter(|r| r.6 == v).count();
    let n_crm: usize = qc.crm.values().map(Vec::len).sum();
    let blank_fail = qc.blanks.iter().filter(|b| b.4 == Verdict::Fail).count();
    let dup_pass = qc.dups.iter().filter(|d| d.4 == Verdict::Pass).count();
    let dup_share = dup_pass as f64 / qc.dups.len().max(1) as f64;
    let mut actions: Vec<(String, String)> = Vec::new();
    for (std, rows) in &qc.crm {
        for r in rows.iter().filter(|r| r.6 == Verdict::Fail) {
            actions.push((
                r.1.clone(),
                format!(
                    "Standard {std} failed (z = {:.1}). Re-assay the batch.",
                    r.5
                ),
            ));
        }
        let z: Vec<f64> = rows.iter().map(|r| r.5).collect();
        for w in z.windows(4).enumerate() {
            if w.1.iter().all(|z| *z > 1.0) || w.1.iter().all(|z| *z < -1.0) {
                actions.push((
                    rows[w.0].1.clone(),
                    format!(
                        "Standard {std} reads {} for four in a row from here: possible lab drift.",
                        if w.1[0] > 0.0 { "high" } else { "low" }
                    ),
                ));
                break;
            }
        }
    }
    for b in qc.blanks.iter().filter(|b| b.4 == Verdict::Fail) {
        actions.push((b.1.clone(), format!("Blank {} read {:.3} g/t, above {}× the detection limit: contamination. Check the samples before it.", b.0, b.2, lim.blank_multiple)));
    }
    actions.sort();
    let pts: Vec<(f64, f64)> = qc.dups.iter().map(|d| (d.1, d.2)).collect();
    html! {
        form.live action="/data" {
            input type="hidden" name="tab" value="quality";
            div.card.tight style="margin-bottom:14px" {
                div.row {
                    b { "Limits" } (badge("assume")) span.small.muted { "set these to your lab protocol" }
                    span style="flex:1" {}
                    div style="width:150px" { (number("warn", "Warn beyond (SD)", lim.crm_warn_sd, 0.1, "")) }
                    div style="width:150px" { (number("fail", "Fail beyond (SD)", lim.crm_fail_sd, 0.1, "")) }
                    div style="width:150px" { (number("blankx", "Blank limit (× DL)", lim.blank_multiple, 1.0, "")) }
                    div style="width:150px" { (number("hard", "Duplicate HARD limit", lim.dup_hard_pct, 1.0, "%")) }
                    div style="width:150px" { (number("dupshare", "Pairs that must pass", lim.dup_pass_share * 100.0, 1.0, "%")) }
                }
            }
        }
        div.out #qc {
            div.stats {
                (stat("Standards", &n_crm.to_string(), &format!("{} pass · {} warn · {} fail", count(Verdict::Pass), count(Verdict::Warn), count(Verdict::Fail))))
                (stat("Blanks", &qc.blanks.len().to_string(), &format!("{blank_fail} contaminated")))
                (stat("Duplicate pairs", &qc.dups.len().to_string(), &format!("{:.0}% within {:.0}% HARD", dup_share * 100.0, lim.dup_hard_pct)))
                (stat("Verdict", if actions.is_empty() && dup_share >= lim.dup_pass_share { "Data fit for use" } else { "Needs action" }, &format!("{} batches to act on", actions.iter().map(|a| &a.0).collect::<std::collections::BTreeSet<_>>().len())))
            }
            div.grid.g2e {
                div.card {
                    h2 { "Actions by batch" span.small.muted { " E3 QA/QC" } (badge("rule")) }
                    @if actions.is_empty() { p.muted { "No batch needs action." } }
                    table.t { tbody { @for (b, a) in &actions { tr { td { b { (b) } } td style="white-space:normal" { (a) } } } } }
                    p.small.muted { "Click a batch in the assays table filter (batch = …) to see the samples it holds." }
                }
                div.card {
                    h2 { "Field duplicates" }
                    (PreEscaped(svg::scatter(&pts, "original g/t", "duplicate g/t", true)))
                    p.small.muted { "HARD = |a − b| ÷ (a + b). The set passes when at least " (format!("{:.0}%", lim.dup_pass_share * 100.0)) " of pairs are within the limit: " @if dup_share >= lim.dup_pass_share { span.pill.pass { "pass" } } @else { span.pill.fail { "fail" } } }
                }
            }
            h3 { "Standards (certified reference materials)" }
            div.grid.g3 {
                @for (name, rows) in &qc.crm {
                    div.card.tight { (PreEscaped(control_chart(name, rows, &lim))) }
                }
            }
            h3 { "Blanks" }
            div.card {
                (PreEscaped(blank_chart(&qc.blanks, &lim)))
            }
        }
    }
}

/// Every standard, in batch order, as standard deviations from its
/// certified grade, against the warning and failure lines.
pub fn z_chart(qc: &Qc, lim: &Limits) -> Markup {
    let dot = |v: Verdict| match v {
        Verdict::Fail => "var(--bad)",
        Verdict::Warn => "var(--warn)",
        _ => "var(--ok)",
    };
    let z = {
        let mut z: Vec<&(String, String, f64, f64, f64, f64, Verdict)> =
            qc.crm.values().flatten().collect();
        z.sort_by(|a, b| a.1.cmp(&b.1));
        z
    };
    let top = lim.crm_fail_sd + 1.0;
    let zy = |v: f64| 50.0 - v.clamp(-top, top) / top * 44.0;
    let zx = |i: usize| 22.0 + 334.0 * i as f64 / z.len().max(2).saturating_sub(1) as f64;
    html! {
        svg viewBox="0 0 360 100" style="width:100%;display:block" role="img" aria-label="Standards against their certified grade" {
            @for (s, col, dash) in [(lim.crm_fail_sd, "var(--bad)", ""), (lim.crm_warn_sd, "var(--muted)", "3 3")] {
                @for y in [zy(s), zy(-s)] {
                    line x1="22" x2="356" y1=(format!("{y:.1}")) y2=(format!("{y:.1}")) style={"stroke:" (col) ";stroke-dasharray:" (dash)} {}
                }
                text x="0" y=(format!("{:.1}", zy(s) + 3.0)) style="fill:var(--faint);font:9px var(--mono)" { "+" (s) }
                text x="0" y=(format!("{:.1}", zy(-s) + 3.0)) style="fill:var(--faint);font:9px var(--mono)" { "−" (s) }
            }
            @for (i, r) in z.iter().enumerate() {
                circle cx=(format!("{:.1}", zx(i))) cy=(format!("{:.1}", zy(r.5))) r="1.8" style={"fill:" (dot(r.6))} { title { (r.0) ", batch " (r.1) ": z = " (format!("{:.1}", r.5)) } }
            }
        }
    }
}

/// The 3-D view's right panel: the standards and blanks behind each batch's
/// verdict, and whether the change log still verifies.
fn scene_side(p: &Project, qs: &HashMap<String, String>) -> Markup {
    let lim = limits(qs);
    let ok = p.log.verify().is_ok();
    let entries = p.log.entries().len();
    let off = p.unlogged();
    let dot = |v: Verdict| match v {
        Verdict::Fail => "var(--bad)",
        Verdict::Warn => "var(--warn)",
        _ => "var(--ok)",
    };
    html! {
        @match run_qc(p, &lim) {
            None => p.small.muted { "No qaqc table yet: load one to see the standards and blanks behind each batch." },
            Some(qc) => {
                span.eb { "Standards · SD from the certified grade" }
                (z_chart(&qc, &lim))
                @let z: Vec<_> = qc.crm.values().flatten().collect();
                @let warn = z.iter().filter(|r| r.6 == Verdict::Warn).count();
                @let fail = z.iter().filter(|r| r.6 == Verdict::Fail).count();
                p.small style="margin:0" { (z.len()) " standards. " (warn) " beyond the warning line; " (fail) " beyond the failure line." }
                @let b = &qc.blanks;
                @let ratio = |x: &(String, String, f64, f64, Verdict)| x.2 / x.3.max(1e-9);
                @let cap = b.iter().map(ratio).fold(lim.blank_multiple * 2.0, f64::max);
                @let by = |v: f64| 70.0 - v.min(cap) / cap * 62.0;
                @let over = b.iter().filter(|x| x.4 == Verdict::Fail).count();
                span.eb style="margin-top:6px" { "Blanks · × the detection limit" }
                svg viewBox="0 0 360 76" style="width:100%;display:block" role="img" aria-label="Blanks against the detection limit" {
                    line x1="22" x2="356" y1=(format!("{:.1}", by(lim.blank_multiple))) y2=(format!("{:.1}", by(lim.blank_multiple))) style="stroke:var(--bad)" {}
                    text x="0" y=(format!("{:.1}", by(lim.blank_multiple) + 3.0)) style="fill:var(--faint);font:9px var(--mono)" { (lim.blank_multiple) "×" }
                    @for (i, x) in b.iter().enumerate() {
                        circle cx=(format!("{:.1}", 22.0 + 334.0 * i as f64 / b.len().max(2).saturating_sub(1) as f64)) cy=(format!("{:.1}", by(ratio(x)))) r="1.8" style={"fill:" (dot(x.4))} { title { (x.0) ", batch " (x.1) ": " (format!("{:.3}", x.2)) " g/t" } }
                    }
                }
                p.small style="margin:0" { (b.len()) " blanks. " (over) " above the " (lim.blank_multiple) "× line" @if over > 0 { ": contamination" } "." }
            }
        }
        div.ph style="margin-top:6px" {
            span.eb { "Change log · tamper-evident" }
            span class={"vd " (if ok { "ok" } else { "bad" })} { (if ok { "verified" } else { "broken" }) }
        }
        @let n = entries.min(16);
        svg viewBox="0 0 360 22" style="width:100%;display:block" role="img" aria-label="The change log as a chain" {
            @for i in 0..n {
                @let x = 2.0 + i as f64 * 344.0 / n.max(2).saturating_sub(1) as f64;
                @if i > 0 { line x1=(format!("{:.1}", x - 344.0 / n.max(2).saturating_sub(1) as f64 + 12.0)) x2=(format!("{x:.1}")) y1="11" y2="11" style="stroke:var(--ok)" {} }
                rect x=(format!("{x:.1}")) y="5" width="12" height="12" rx="2" style={"fill:none;stroke:" (if ok { "var(--ok)" } else { "var(--bad)" }) ";stroke-width:1.5"} {}
            }
        }
        p.small style="margin:0" {
            (entries) " entries" @if ok { ", none altered" } ". Each holds the SHA-256 of the one before. "
            @if off.is_empty() { "All " (p.tables.len()) " tables match the log." } @else { "Changed outside the log: " (off.join(", ")) "." }
        }
        div.ft { "E3 QA/QC " (badge("rule")) " · E1 custody ledger · " a href="/data?tab=quality" { "Quality" } " · " a href="/data?tab=log" { "Change log" } }
    }
}

fn blank_chart(b: &[(String, String, f64, f64, Verdict)], lim: &Limits) -> String {
    if b.is_empty() {
        return "<p class=muted>No blanks.</p>".into();
    }
    let limit = b[0].3 * lim.blank_multiple;
    let hi = b.iter().map(|x| x.2).fold(limit * 1.3, f64::max);
    let f = Frame {
        x0: 0.0,
        x1: (b.len().max(2) - 1) as f64,
        y0: 0.0,
        y1: hi,
        w: 1100.0,
        h: 170.0,
        pad: 42.0,
    };
    let mut s = f.open("chart");
    s.push_str(&f.axes("order of analysis", "g/t"));
    let y = f.py(limit);
    let _ = write!(s, "<line x1=\"{:.1}\" x2=\"{:.1}\" y1=\"{y:.1}\" y2=\"{y:.1}\" stroke=\"#e0604f\" stroke-dasharray=\"5 4\" /><text x=\"{:.1}\" y=\"{:.1}\" text-anchor=end style=\"fill:#e0604f\">limit {limit:.3}</text>", f.pad, f.w - f.pad, f.w - f.pad - 4.0, y - 4.0);
    for (i, x) in b.iter().enumerate() {
        let col = if x.4 == Verdict::Fail {
            "#e0604f"
        } else {
            "#58b87a"
        };
        let _ = write!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=3 fill=\"{col}\"><title>{} batch {}: {}</title></circle>", f.px(i as f64), f.py(x.2), svg::esc(&x.0), svg::esc(&x.1), x.2);
    }
    s.push_str("</svg>");
    s
}

// ---------------------------------------------------------------- log, import

fn log(p: &Project) -> Markup {
    let ok = p.log.verify();
    let off = p.unlogged();
    html! {
        div.card {
            div.row {
                h2 style="margin:0" { "Change log" }
                @match ok {
                    Ok(()) => span.pill.pass { "chain verified: " (p.log.entries().len()) " entries, none altered" },
                    Err(i) => span.pill.fail { "entry " (i + 1) " does not verify" },
                }
            }
            @if off.is_empty() {
                p { span.pill.pass { "tables match the log: all " (p.tables.len()) } }
            } @else {
                p { span.pill.fail { "changed outside the log: " (off.join(", ")) } }
            }
            p.small.muted { "The log is the E1 custody ledger: each entry holds the SHA-256 hash of the one before it, so changing any past entry breaks every hash after it. Each change also records the SHA-256 of its table as exported CSV, and each import the SHA-256 of the file it read, so a lab's file can be matched to the import that loaded it." }
            div.scroll {
                table.t {
                    thead { tr { th.n { "#" } th { "When (UTC)" } th { "Table" } th { "Change" } th { "Detail" } th.n { "Rows" } th { "Table SHA-256" } th { "File SHA-256" } th { "Entry hash" } } }
                    tbody {
                        @for e in p.log.entries().iter().rev() {
                            tr { td.n { (e.event.seq) } td { (e.event.at) } td { (e.event.table) } td { (e.event.action) } td style="white-space:normal" { (e.event.detail) } td.n { (e.event.rows) } td.hash { (short(&e.event.table_sha256)) } td.hash { (short(&e.event.file_sha256)) } td.hash { (&e.hash[..16]) "…" } }
                        }
                    }
                }
            }
        }
    }
}

/// The first 16 hex digits of a hash, or a dash.
fn short(h: &Option<String>) -> String {
    h.as_ref()
        .map_or("—".into(), |h| format!("{}…", &h[..16.min(h.len())]))
}

/// The tables the deck reads: name, the columns it needs, and who uses it.
pub const INPUTS: [(&str, &str, &str); 11] = [
    ("collars", "hole_id, x, y, z, azimuth, dip, depth (status = planned is skipped)", "Exploration"),
    ("surveys", "hole_id, depth, azimuth, dip", "Exploration"),
    ("assays", "hole_id, from, to, au_ppm, and optionally domain, batch", "Exploration, Processing"),
    ("qaqc", "control_id, batch, type (CRM, BLANK, DUP), standard, value, certified, sd, detection_limit, original_id, original_value", "Data (quality)"),
    ("soil", "x, y, au_ppb, as_ppm", "Discovery"),
    ("geophysics", "x, y, kind, value: kind mag is total magnetic intensity (nT), kind ip is chargeability (mV/V). Export the XYZ grid from your survey software.", "Discovery"),
    ("hvsr", "x, y, f0_hz (the station's resonance peak), and depth_m where a hole proved the depth to fresh rock", "Discovery (depth to fresh rock)"),
    ("settings", "page, key, value: saved with Save as my settings on a Processing tab (price, costs, plant) or an Exploration page (class rules, method weights)", "Processing, journey steps 3, 4 and 5"),
    ("ore_tests", "sample_id, direct, preg_robbed, carbonate, sulphide, locked (diagnostic leach, % of the gold), and optionally grg (gravity-recoverable gold, %) and pri (preg-robbing index)", "Journey step 4"),
    ("ree_auger", "hole_id, x, y, from, to, La_ppm … Y_ppm (each rare earth as oxide), leach_pct (ammonium-sulfate leachable share), th_ppm", "Processing (rare earths), rare-earths journey"),
    ("sx_distribution", "element, d (measured distribution ratio for the SX design)", "Processing (rare earths), rare-earths journey step 4"),
];

fn import_page(p: &Project, qs: &HashMap<String, String>) -> Markup {
    html! {
        div.grid.g2e {
            div.card {
                h2 { "Import a CSV file" }
                form method="post" action="/data/import" enctype="multipart/form-data" {
                    div.row {
                        label { "Table name" input name="name" list="tnames" placeholder="e.g. assays" value=[qs.get("name")] required; }
                        datalist #tnames { @for t in &p.tables { option value=(t.name) {} } }
                        label { "If it exists" select name="mode" { option value="replace" { "replace it" } option value="append" { "add the rows" } option value="fill" { "fill in lab results by sample ID" } } }
                    }
                    p { input type="file" name="file" accept=".csv,.txt,.tsv"; }
                    p.small.muted { "or paste the CSV here:" }
                    textarea name="text" rows="8" placeholder="hole_id,x,y,z,azimuth,dip,depth\nMDD100,2100,1500,160,319,-55,180" {}
                    p { button { "Import" } }
                }
                p.small.muted { "Before any table changes, the intake check (E46) reads the file. It refuses a file the deck cannot use, such as one without a column the table needs, and changes nothing. It imports the rest, and lists each row fault it found: unreadable numbers, values out of range, overlapping intervals, holes not in the collars, gold in ppb under a ppm header, or coordinates in degrees." }
                p.small.muted { "Commas, semicolons or tabs. The first row names the columns. Values like “<0.005” are kept as text; the Data centre can turn them into numbers." }
                p.small.muted { "Lab results: import the field plan as the table first, then load each lab batch with “fill in lab results by sample ID”. The file's first column must be the sample ID; its other columns fill the matching stations." }
            }
            div.card {
                h2 { "What each centre reads" }
                table.t {
                    thead { tr { th { "Table" } th { "Columns it needs" } th { "Used by" } } }
                    tbody {
                        @for (t, cols, used) in INPUTS { tr { td { (t) } td style="white-space:normal" { (cols) } td { (used) } } }
                    }
                }
                h3 { "Export" }
                div.row { @for t in &p.tables { a.btn.sec href={"/data/export/" (enc(&t.name)) ".csv"} { (t.name) ".csv" } } }
                h3 { "Save and open the project" }
                p.small.muted { "Data stays in memory: save before you close the app. The file holds every table, the change log, planned holes and the block model. Opening one replaces what is loaded now." }
                p { a.btn href="/project/save" { "Save your company's project" } " " a href="/pack" { "The decision pack →" } }
                form method="post" action="/project/open" enctype="multipart/form-data" {
                    div.row {
                        input type="file" name="file" accept=".minedeck" aria-label="Project file" required;
                        button.sec { "Open project" }
                    }
                }
                h3 { "Start again" }
                form method="post" action="/data/reset" onsubmit="return confirm('Clear every table of this company? Save the project first to keep it.')" { button.sec { "Start a new company" } }
                p.small.muted { "Coordinates are local metres. The Malaysian datums engine (E4) that converts RSO and Cassini grids is next on the list." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_intake_check_refuses_an_unusable_file_and_names_row_faults() {
        let mut p = Project::from_parts("t".into(), false, Vec::new(), Default::default());
        import(
            &mut p,
            "collars",
            "replace",
            "hole_id,x,y,z,azimuth,dip,depth\nDH1,500,800,120,90,-60,80",
        )
        .unwrap();
        let before = p.log.entries().len();
        let e = import(
            &mut p,
            "assays",
            "replace",
            "hole_id,from,au_ppm\nDH1,0,0.4",
        )
        .unwrap_err();
        assert!(e.contains("Not imported") && e.contains("to"), "{e}");
        assert!(p.table("assays").is_none() && p.log.entries().len() == before);
        let m = import(
            &mut p,
            "assays",
            "replace",
            "hole_id,from,to,au_ppm\nDH1,0,2,0.4\nDH9,1,3,1.2",
        )
        .unwrap();
        assert!(m.contains("Imported 2 rows") && m.contains("DH9"), "{m}");
        assert!(p
            .log
            .entries()
            .last()
            .unwrap()
            .event
            .detail
            .contains("1 warning"));
    }
    use crate::store::sha256_hex;

    fn stations() -> Project {
        let mut p = Project::demo();
        let csv = "x,sample_id,y,au_ppb,as_ppm\n0,SS1,0,,\n50,SS2,0,,\n100,SS3,0,7,2";
        import(&mut p, "soil", "replace", csv).unwrap();
        p
    }

    fn cell(p: &Project, id: &str, col: &str) -> String {
        let t = p.table("soil").unwrap();
        let k = t.col("sample_id").unwrap();
        let r = t.rows.iter().find(|r| r[k] == id).unwrap();
        t.col(col).map_or("(no column)".into(), |k| r[k].clone())
    }

    #[test]
    fn the_log_tab_names_a_table_changed_outside_the_log() {
        let q: HashMap<String, String> = [("tab".to_string(), "log".to_string())].into();
        let mut p = stations();
        assert!(page(&p, &q).into_string().contains("tables match the log"));
        p.table_mut("soil").unwrap().rows[0][1] = "9".into();
        assert!(page(&p, &q)
            .into_string()
            .contains("changed outside the log: soil"));
    }

    #[test]
    fn lab_results_fill_the_stations_by_sample_id() {
        let mut p = stations();
        let lab = "Sample_ID,Au_ppb,Cu_ppm\nSS2,40,12\nSS9,5,1\nSS1,3,";
        let msg = import(&mut p, "soil", "fill", lab).unwrap();
        assert_eq!(cell(&p, "SS2", "au_ppb"), "40");
        assert_eq!(cell(&p, "SS1", "au_ppb"), "3");
        assert_eq!(cell(&p, "SS2", "x"), "50", "coordinates stay");
        assert_eq!(cell(&p, "SS2", "cu_ppm"), "12", "a new element is kept");
        assert_eq!(cell(&p, "SS3", "cu_ppm"), "");
        assert_eq!(p.table("soil").unwrap().rows.len(), 3, "no rows added");
        assert!(msg.contains("2 of 3 stations"), "{msg}");
        assert!(
            msg.contains("1 lab ID matches no station: SS9"),
            "an unknown ID is named: {msg}"
        );
        assert!(p.is_yours("soil"));
        // The log holds the lab's file and the table it made.
        let c = p.log.last("soil").unwrap();
        assert_eq!(c.file_sha256, Some(sha256_hex(lab.as_bytes())));
        assert_eq!(c.table_sha256, Some(p.table("soil").unwrap().sha256()));
    }

    #[test]
    fn a_reassay_replaces_the_value_and_a_blank_keeps_it() {
        let mut p = stations();
        let msg = import(&mut p, "soil", "fill", "sample_id,au_ppb,as_ppm\nSS3,9,").unwrap();
        assert_eq!(cell(&p, "SS3", "au_ppb"), "9");
        assert_eq!(cell(&p, "SS3", "as_ppm"), "2");
        assert!(msg.contains("1 earlier value replaced"), "{msg}");
    }

    fn op(p: &mut Project, kv: &[(&str, &str)]) -> Result<String, String> {
        let f: HashMap<String, String> = kv
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        apply(p, &f)
    }

    #[test]
    fn delete_rows_with_an_unknown_column_or_operator_deletes_nothing() {
        let mut p = stations();
        for (col, fop) in [("Au_ppm", "="), ("au_ppb", "~")] {
            let r = op(
                &mut p,
                &[
                    ("table", "soil"),
                    ("op", "delete_rows"),
                    ("fcol", col),
                    ("fop", fop),
                    ("fval", "7"),
                ],
            );
            assert!(r.is_err(), "{col} {fop}: {r:?}");
            assert_eq!(p.table("soil").unwrap().rows.len(), 3);
        }
        op(
            &mut p,
            &[
                ("table", "soil"),
                ("op", "delete_rows"),
                ("fcol", "au_ppb"),
                ("fop", "="),
                ("fval", "7"),
            ],
        )
        .unwrap();
        assert_eq!(
            p.table("soil").unwrap().rows.len(),
            2,
            "a good filter still deletes"
        );
    }

    #[test]
    fn sort_puts_numbers_before_text_and_never_panics() {
        let mut p = stations();
        let vals = ["9", "10", "5x", "<0.005", "", "2"];
        let csv: String = std::iter::once("sample_id,x,y,au_ppb".to_string())
            .chain((0..60).map(|i| format!("S{i},{i},{i},{}", vals[i % vals.len()])))
            .collect::<Vec<_>>()
            .join("\n");
        import(&mut p, "soil", "replace", &csv).unwrap();
        op(
            &mut p,
            &[("table", "soil"), ("op", "sort"), ("col", "au_ppb")],
        )
        .unwrap();
        let t = p.table("soil").unwrap();
        let k = t.col("au_ppb").unwrap();
        let got: Vec<&str> = t.rows.iter().map(|r| r[k].as_str()).collect();
        let firsts: Vec<&str> = got.iter().copied().step_by(10).collect();
        assert_eq!(firsts, ["2", "9", "10", "", "5x", "<0.005"], "{got:?}");
    }

    #[test]
    fn imported_names_are_escaped_in_the_charts() {
        let bad = "<img src=x onerror=alert(1)>";
        let crm = [(
            bad.to_string(),
            bad.to_string(),
            1.0,
            1.0,
            0.1,
            0.0,
            Verdict::Pass,
        )];
        let blank = [(bad.to_string(), bad.to_string(), 0.1, 0.0, Verdict::Pass)];
        let svgs = [
            control_chart(bad, &crm, &Limits::default()),
            blank_chart(&blank, &Limits::default()),
            svg::histogram(&[1.0, 2.0], 30, bad, &[(bad, 1.5)]),
            svg::scatter(&[(1.0, 2.0)], bad, bad, false),
            svg::lines_w(
                &[
                    (bad, "#fff", vec![(0.0, 1.0)]),
                    (bad, "#000", vec![(1.0, 2.0)]),
                ],
                bad,
                bad,
                false,
                400.0,
                200.0,
            ),
        ];
        for s in svgs {
            assert!(!s.contains("<img"), "{s}");
            assert!(s.contains("&lt;img"), "the name still shows: {s}");
        }
    }

    #[test]
    fn a_file_that_matches_nothing_changes_nothing() {
        let mut p = stations();
        let before = p.table("soil").unwrap().rows.clone();
        assert!(import(&mut p, "soil", "fill", "sample_id,au_ppb\nXX1,4").is_err());
        assert!(import(&mut p, "soil", "fill", "lab_no,au_ppb\nSS1,4").is_err());
        assert!(import(&mut p, "nothing", "fill", "sample_id,au_ppb\nSS1,4").is_err());
        assert_eq!(p.table("soil").unwrap().rows, before);
    }
}
