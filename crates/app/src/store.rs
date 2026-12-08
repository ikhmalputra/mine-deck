//! The project's data: named tables of text cells, a hash-chained change log,
//! and CSV in and out.
//!
//! Tables are kept as text so nothing is lost on import; the centres read the
//! columns they need as numbers and say which rows they could not read.

use mine_deck_engines::ledger::{Entry, Ledger};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// One table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Table {
    pub name: String,
    pub about: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    pub fn new(name: &str, about: &str, columns: &[&str]) -> Self {
        Table {
            name: name.into(),
            about: about.into(),
            columns: columns.iter().map(|c| c.to_string()).collect(),
            rows: Vec::new(),
        }
    }

    pub fn col(&self, name: &str) -> Option<usize> {
        self.columns
            .iter()
            .position(|c| c.eq_ignore_ascii_case(name))
    }

    pub fn push(&mut self, row: Vec<String>) {
        self.rows.push(row);
    }

    /// Numbers in a column, with the row index; unreadable cells are skipped.
    pub fn numbers(&self, col: usize) -> Vec<(usize, f64)> {
        self.rows
            .iter()
            .enumerate()
            .filter_map(|(i, r)| num(r.get(col)?).map(|v| (i, v)))
            .collect()
    }

    pub fn to_csv(&self) -> String {
        let mut s = String::new();
        write_csv_row(&mut s, &self.columns);
        for r in &self.rows {
            write_csv_row(&mut s, r);
        }
        s
    }

    /// SHA-256 of the table as exported CSV: what the change log records.
    pub fn sha256(&self) -> String {
        sha256_hex(self.to_csv().as_bytes())
    }
}

/// A cell as a number, if it reads as one.
pub fn num(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Format a number for a cell without trailing noise.
pub fn fmt_cell(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e12 {
        format!("{v:.0}")
    } else {
        let s = format!("{v:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn write_csv_row(out: &mut String, cells: &[String]) {
    for (i, c) in cells.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        if c.contains([',', '"', '\n', '\r']) {
            out.push('"');
            out.push_str(&c.replace('"', "\"\""));
            out.push('"');
        } else {
            out.push_str(c);
        }
    }
    out.push('\n');
}

/// Parse CSV text (RFC 4180 quoting). The first row is the header.
pub fn parse_csv(text: &str) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    cell.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                cell.push(c);
            }
            continue;
        }
        match c {
            '"' => quoted = true,
            ',' | ';' | '\t' => row.push(std::mem::take(&mut cell)),
            '\r' => {}
            '\n' => {
                row.push(std::mem::take(&mut cell));
                if row.iter().any(|c| !c.trim().is_empty()) {
                    rows.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
            }
            _ => cell.push(c),
        }
    }
    if quoted {
        return Err("a quoted cell is not closed".into());
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        if row.iter().any(|c| !c.trim().is_empty()) {
            rows.push(row);
        }
    }
    if rows.is_empty() {
        return Err("the file is empty".into());
    }
    let header: Vec<String> = rows
        .remove(0)
        .into_iter()
        .map(|h| h.trim().to_string())
        .collect();
    let width = header.len();
    for (i, r) in rows.iter_mut().enumerate() {
        if r.len() > width {
            return Err(format!(
                "row {} has {} cells but the header has {width}",
                i + 2,
                r.len()
            ));
        }
        r.resize(width, String::new());
    }
    Ok((header, rows))
}

/// SHA-256 of some bytes, as lowercase hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// One change to the data, as recorded in the log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub seq: u64,
    pub at: String,
    pub actor: String,
    pub table: String,
    pub action: String,
    pub detail: String,
    pub rows: usize,
    /// SHA-256 of the table as exported CSV after the change: none once it is
    /// dropped, and none in logs saved before the deck kept it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub table_sha256: Option<String>,
    /// SHA-256 of the file an import read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_sha256: Option<String>,
}

/// The change log: every change to the data, chained in the E1 ledger.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChangeLog(Ledger<Change>);

impl ChangeLog {
    pub fn record(
        &mut self,
        table: &str,
        action: &str,
        detail: String,
        rows: usize,
        table_sha256: Option<String>,
        file_sha256: Option<String>,
    ) {
        let seq = self.0.entries().len() as u64 + 1;
        self.0.append(Change {
            seq,
            at: now_utc(),
            actor: "deck user".into(),
            table: table.into(),
            action: action.into(),
            detail,
            rows,
            table_sha256,
            file_sha256,
        });
    }

    pub fn entries(&self) -> &[Entry<Change>] {
        self.0.entries()
    }

    /// `Err(i)` names the first entry that does not verify.
    pub fn verify(&self) -> Result<(), usize> {
        self.0.verify()
    }

    /// The last logged change to `table`, if any.
    pub fn last(&self, table: &str) -> Option<&Change> {
        self.entries()
            .iter()
            .rev()
            .map(|e| &e.event)
            .find(|c| c.table == table)
    }
}

/// The current time as an RFC 3339 UTC timestamp.
pub fn now_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil from days (H. Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_round_trip_with_quotes() {
        let mut t = Table::new("t", "", &["a", "b"]);
        t.push(vec!["1,5".into(), "say \"hi\"".into()]);
        t.push(vec!["2".into(), "".into()]);
        let (h, rows) = parse_csv(&t.to_csv()).unwrap();
        assert_eq!(h, t.columns);
        assert_eq!(rows, t.rows);
    }

    #[test]
    fn log_detects_tampering() {
        let mut l = ChangeLog::default();
        l.record("assays", "edit", "x".into(), 1, None, None);
        l.record("assays", "edit", "y".into(), 1, Some("ab".into()), None);
        assert_eq!(l.verify(), Ok(()));
        let seqs: Vec<u64> = l.entries().iter().map(|e| e.event.seq).collect();
        assert_eq!(seqs, [1, 2]);
        l.0.entries_mut()[1].event.table_sha256 = Some("cd".into());
        assert_eq!(l.verify(), Err(1));
        l.0.entries_mut()[1].event.table_sha256 = Some("ab".into());
        l.0.entries_mut()[0].event.detail = "z".into();
        assert_eq!(l.verify(), Err(0));
    }
}
