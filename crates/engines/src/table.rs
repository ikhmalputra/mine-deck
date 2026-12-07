//! Reading a user's table or a plain fixture CSV (E28–E31).

/// Where each wanted column sits. `Err` names a missing one.
pub fn columns(have: &[String], want: &[&str]) -> Result<Vec<usize>, String> {
    want.iter()
        .map(|w| {
            have.iter()
                .position(|c| c.trim().eq_ignore_ascii_case(w))
                .ok_or_else(|| format!("no column named {w}"))
        })
        .collect()
}

/// Header and rows of a fixture. No quoting: a fixture holds no commas in cells.
pub fn split(csv: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let mut lines = csv
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split(',').map(String::from).collect::<Vec<_>>());
    let head = lines.next().unwrap_or_default();
    (head, lines.collect())
}
