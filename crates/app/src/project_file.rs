//! E11 Block store: the project as one file that opens exactly as it was saved.
//!
//! Line 1 is `mine-deck project 1 <SHA-256 of the rest>`; the rest is JSON:
//! the tables, the change log, the planned holes and the block models, one
//! column per quantity, with E9's realisations at the default settings.
//!
//! - **Reference:** none is published; the tests hold it to a lossless round
//!   trip and to refusing a changed file.
//! - **Limits:** the checksum catches damage and casual edits, not a forger,
//!   who can recompute it (signing lands with the server).

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::exploration::{realisations, Settings};
use crate::project::{Method, Planned, Project};
use crate::store::{ChangeLog, Table};

const MAGIC: &str = "mine-deck project 1 ";

#[derive(Serialize, Deserialize)]
struct Saved {
    name: String,
    demo: bool,
    tables: Vec<Table>,
    log: ChangeLog,
    planned: Vec<Planned>,
    block_models: Vec<BlockModel>,
}

#[derive(Serialize, Deserialize)]
struct BlockModel {
    method: String,
    /// x0, y0, z0, dx, dy, dz, nx, ny, nz.
    grid: [f64; 9],
    blocks: BTreeMap<String, Vec<Option<f64>>>,
    realisations: BTreeMap<String, Vec<f64>>,
}

fn block_models(p: &Project) -> Vec<BlockModel> {
    let s = Settings::from(&HashMap::new());
    [Method::Kriging, Method::Idw]
        .map(|method| {
            let m = p.model_with(method);
            let b = &m.blocks;
            let r = realisations(&m, s.cutoff, s.density, s.density_sd, s.volume_sd);
            let pass = m.pass.iter().map(|&v| Some(f64::from(v))).collect();
            BlockModel {
                method: method.label().into(),
                grid: [
                    b.x0,
                    b.y0,
                    b.z0,
                    b.dx,
                    b.dy,
                    b.dz,
                    b.nx as f64,
                    b.ny as f64,
                    b.nz as f64,
                ],
                blocks: [
                    ("grade".to_string(), m.grades.clone()),
                    ("variance".to_string(), m.variance.clone()),
                    ("pass".to_string(), pass),
                ]
                .into(),
                realisations: [
                    ("tonnes".to_string(), r.iter().map(|x| x.tonnes).collect()),
                    ("grade".to_string(), r.iter().map(|x| x.grade).collect()),
                    ("metal".to_string(), r.iter().map(|x| x.metal).collect()),
                ]
                .into(),
            }
        })
        .into()
}

/// Equal, allowing the last digits to differ between machines' maths libraries.
fn close(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap_or(0.0), y.as_f64().unwrap_or(0.0));
            (x - y).abs() <= 1e-9 * x.abs().max(1.0)
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(x, y)| close(x, y))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, x)| y.get(k).is_some_and(|y| close(x, y)))
        }
        _ => a == b,
    }
}

fn checksum(body: &str) -> String {
    Sha256::digest(body)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The project as file text.
pub fn save(p: &Project) -> String {
    let body = serde_json::to_string(&Saved {
        name: p.name.clone(),
        demo: p.demo,
        tables: p.tables.clone(),
        log: p.log.clone(),
        planned: p.planned.clone(),
        block_models: block_models(p),
    })
    .expect("a project always serialises");
    format!("{MAGIC}{}\n{body}", checksum(&body))
}

/// Read a project file. The flag is false when the block model rebuilt from
/// the tables no longer matches the saved one.
pub fn open(text: &str) -> Result<(Project, bool), String> {
    let (sum, body) = text
        .split_once('\n')
        .and_then(|(head, body)| Some((head.strip_prefix(MAGIC)?, body)))
        .ok_or("This is not a mine-deck project file this version can read.")?;
    if sum != checksum(body) {
        return Err("The file was changed or damaged after it was saved (its checksum does not match). Nothing was opened.".into());
    }
    let s: Saved = serde_json::from_str(body)
        .map_err(|e| format!("The project file cannot be read: {e}. Nothing was opened."))?;
    if let Err(i) = s.log.verify() {
        return Err(format!(
            "Change log entry {} does not verify. Nothing was opened.",
            i + 1
        ));
    }
    if let Some(t) = s
        .tables
        .iter()
        .find(|t| t.rows.iter().any(|r| r.len() != t.columns.len()))
    {
        return Err(format!(
            "Table {} has a row of the wrong width. Nothing was opened.",
            t.name
        ));
    }
    let p = Project::from_parts(s.name, s.demo, s.tables, s.log, s.planned);
    let json = |m: &[BlockModel]| serde_json::to_value(m).expect("block models serialise");
    let same = close(&json(&s.block_models), &json(&block_models(&p)));
    Ok((p, same))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mine_deck_platform::SplitMix64;

    /// The file with `from` changed to `to` and a fresh checksum: what a
    /// forger, or a program with a bug, could write.
    fn forged(text: &str, from: &str, to: &str) -> String {
        let (_, body) = text.split_once('\n').unwrap();
        assert!(body.contains(from), "{from}");
        let body = body.replacen(from, to, 1);
        let sum: String = Sha256::digest(&body)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        format!("mine-deck project 1 {sum}\n{body}")
    }

    fn worked_on() -> Project {
        let mut p = Project::demo();
        p.save_settings("gold", &[("price".to_string(), "2000".to_string())].into());
        // Long floats: a parser that rounds the last digit shows up here.
        let mut g = SplitMix64::new(11);
        for i in 0..200 {
            p.planned.push(Planned {
                id: format!("PLAN-{i}"),
                x: g.next_f64() * 4000.0,
                y: g.next_f64() * 3000.0,
                azimuth: g.next_f64() * 360.0,
                dip: -g.next_f64() * 90.0,
                length: g.next_f64() * 500.0,
            });
        }
        p
    }

    #[test]
    fn a_saved_project_opens_identical_and_the_chain_verifies() {
        let p = worked_on();
        let text = save(&p);
        let (q, same_model) = open(&text).expect("opens");
        assert!(same_model);
        assert_eq!((&q.name, q.demo), (&p.name, p.demo));
        assert_eq!(q.tables, p.tables);
        assert_eq!(q.planned, p.planned);
        assert_eq!(q.log.entries(), p.log.entries());
        assert_eq!(q.log.verify(), Ok(()));
        for method in [Method::Kriging, Method::Idw] {
            let (a, b) = (p.model_with(method), q.model_with(method));
            assert!(a.grades.iter().flatten().count() > 100);
            assert_eq!(a.blocks, b.blocks);
            assert_eq!(a.grades, b.grades);
            assert_eq!(a.variance, b.variance);
            assert_eq!(a.pass, b.pass);
        }
        assert!(
            text.contains(r#""realisations":{"grade":["#),
            "no realisations"
        );
        assert_eq!(save(&q), text);

        let mut empty = Project::demo();
        empty.tables.clear();
        let (q, same_model) = open(&save(&empty)).expect("an empty project opens");
        assert!(q.tables.is_empty() && same_model);
    }

    #[test]
    fn a_changed_or_broken_file_is_refused() {
        let text = save(&worked_on());
        let refused = |t: &str| open(t).err().expect("refused");

        let edited = text.replacen("PLAN-7", "PLAN-8", 1);
        assert!(refused(&edited).contains("checksum"));
        assert!(refused(&text[..text.len() - 1]).contains("checksum"));
        assert!(refused("hole_id,x,y\nA,1,2\n").contains("not a mine-deck project"));
        assert!(refused("").contains("not a mine-deck project"));

        // A right checksum is not enough: the change log has its own chain,
        let relogged = forged(&text, "demo tenement (invented data)", "assayed");
        assert!(refused(&relogged).contains("Change log entry 1"));
        // and a short row would crash the pages that index it.
        let short = forged(&text, r#""rows":[["#, r#""rows":[["x"],["#);
        assert!(refused(&short).contains("width"), "{}", refused(&short));
    }

    #[test]
    fn a_block_model_that_no_longer_rebuilds_is_reported() {
        let text = save(&Project::demo());
        // As if a later engine estimated one more block.
        let other = forged(&text, r#""pass":["#, r#""pass":[9.0,"#);
        let (p, same_model) = open(&other).expect("still opens");
        assert!(!same_model);
        assert_eq!(p.tables, Project::demo().tables);
    }
}
