//! E29 lot genealogy and mass balance: where did this lot come from?
//!
//! - **Method:** each row records one element in one lot and the lots it was
//!   made from. Lots made from the same inputs are one step. The step balances
//!   when the metal in and the metal out agree within the assay tolerance,
//!   element by element. A certificate is the lot's ancestors, hash-chained
//!   through the E1 ledger, with every weak link named.
//! - **Reference:** a balanced synthetic chain closes; an injected 2% leak is
//!   flagged at that step only (`docs/PLAN.md`, E29).
//! - **Limits:** a certificate is only as good as the custody events behind it.
//!   A split stockpile must be recorded as separate lots. No stock carried
//!   between periods unless it is recorded as a lot.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::ledger::Ledger;

/// Engine ID stamped on every output.
pub const ENGINE: &str = "E29 lot genealogy";

/// Largest gap between metal in and out, % of metal in (Ecuador's assay rule).
pub const TOLERANCE_PCT: f64 = 1.0;

/// The columns of a `lots` table. `from` joins the input lots with `+`.
pub const COLUMNS: [&str; 8] = [
    "lot", "step", "element", "qty", "from", "at", "actor", "evidence",
];

const DEMO: &str = include_str!("../fixtures/ops/lots_demo.csv");

/// One element in one lot.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Lot {
    /// Lot ID.
    pub lot: String,
    /// What kind of lot: stockpile, doré pour…
    pub step: String,
    /// The element or product the quantity is of.
    pub element: String,
    /// Contained quantity, in one unit per element.
    pub qty: f64,
    /// The lots it was made from; empty for ore in the ground.
    pub from: Vec<String>,
    /// When.
    pub at: String,
    /// Who recorded it.
    pub actor: String,
    /// The document, photo or seal behind it.
    pub evidence: String,
}

/// One element's balance across one step.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// The lots that went in.
    pub inputs: Vec<String>,
    /// The lots that came out.
    pub outputs: Vec<String>,
    /// Element.
    pub element: String,
    /// Quantity in.
    pub qty_in: f64,
    /// Quantity out.
    pub qty_out: f64,
}

impl Node {
    /// Loss across the step, % of the input (negative is a gain).
    pub fn gap_pct(&self) -> f64 {
        if self.qty_in == self.qty_out {
            return 0.0;
        }
        100.0 * (self.qty_in - self.qty_out) / self.qty_in
    }

    /// Whether in and out agree.
    pub fn balanced(&self) -> bool {
        self.gap_pct().abs() <= TOLERANCE_PCT
    }
}

/// A lot's certificate.
#[derive(Debug, Clone)]
pub struct Certificate {
    /// The lot's rows and all its ancestors', oldest first, hash-chained.
    pub chain: Ledger<Lot>,
    /// What weakens the certificate; empty if nothing.
    pub weak: Vec<String>,
}

/// Read a table's rows. `Err` names the first row that cannot be read.
pub fn parse(columns: &[String], rows: &[Vec<String>]) -> Result<Vec<Lot>, String> {
    let at: Vec<usize> = crate::table::columns(columns, &COLUMNS)?;
    rows.iter()
        .enumerate()
        .map(|(n, r)| {
            let c = |i: usize| r.get(at[i]).map_or("", |s| s.trim()).to_string();
            let qty = c(3)
                .parse::<f64>()
                .ok()
                .filter(|q| q.is_finite() && *q >= 0.0)
                .ok_or_else(|| format!("row {}: qty is not a quantity", n + 1))?;
            if c(0).is_empty() || c(2).is_empty() {
                return Err(format!("row {}: lot and element are needed", n + 1));
            }
            Ok(Lot {
                lot: c(0),
                step: c(1),
                element: c(2),
                qty,
                from: c(4)
                    .split('+')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(String::from)
                    .collect(),
                at: c(5),
                actor: c(6),
                evidence: c(7),
            })
        })
        .collect()
}

/// The synthetic gold and rare earth chains.
pub fn demo() -> Vec<Lot> {
    let (columns, rows) = crate::table::split(DEMO);
    parse(&columns, &rows).expect("the demo lots parse")
}

/// Every step's balance, element by element, in the order the steps appear.
pub fn balance(lots: &[Lot]) -> Result<Vec<Node>, String> {
    // Each lot's inputs; each (lot, element) quantity; each step's outputs.
    let mut from: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut qty: BTreeMap<(&str, &str), f64> = BTreeMap::new();
    let mut steps: Vec<(BTreeSet<&str>, Vec<&str>)> = Vec::new();
    for l in lots {
        let inputs: BTreeSet<&str> = l.from.iter().map(String::as_str).collect();
        if let Some(f) = inputs.iter().find(|f| !from.contains_key(**f)) {
            return Err(format!(
                "lot {} is made from {f}, which no earlier row records",
                l.lot
            ));
        }
        if qty.insert((&l.lot, &l.element), l.qty).is_some() {
            return Err(format!("lot {} lists {} twice", l.lot, l.element));
        }
        match from.get(l.lot.as_str()) {
            Some(seen) if *seen != inputs => {
                return Err(format!("lot {} is given different inputs", l.lot))
            }
            Some(_) => continue,
            None => {}
        }
        from.insert(&l.lot, inputs.clone());
        if inputs.is_empty() {
            continue;
        }
        if let Some(step) = steps.iter_mut().find(|s| s.0 == inputs) {
            step.1.push(&l.lot);
        } else if let Some(f) = inputs
            .iter()
            .find(|f| steps.iter().any(|s| s.0.contains(**f)))
        {
            return Err(format!("lot {f} feeds two steps; record it as two lots"));
        } else {
            steps.push((inputs, vec![&l.lot]));
        }
    }
    let mut nodes = Vec::new();
    for (inputs, outputs) in &steps {
        let elements: BTreeSet<&str> = qty
            .keys()
            .filter(|(l, _)| inputs.contains(l) || outputs.contains(l))
            .map(|(_, e)| *e)
            .collect();
        for e in elements {
            let sum = |ids: &mut dyn Iterator<Item = &&str>| -> f64 {
                ids.filter_map(|l| qty.get(&(*l, e))).sum()
            };
            nodes.push(Node {
                inputs: inputs.iter().map(|s| s.to_string()).collect(),
                outputs: outputs.iter().map(|s| s.to_string()).collect(),
                element: e.to_string(),
                qty_in: sum(&mut inputs.iter()),
                qty_out: sum(&mut outputs.iter()),
            });
        }
    }
    Ok(nodes)
}

/// A lot's rows and all its ancestors', in table order.
pub fn trace<'a>(lots: &'a [Lot], id: &str) -> Vec<&'a Lot> {
    let mut want: BTreeSet<&str> = BTreeSet::from([id]);
    // Inputs come earlier in the table, so one pass backwards finds them all.
    for l in lots.iter().rev() {
        if want.contains(l.lot.as_str()) {
            want.extend(l.from.iter().map(String::as_str));
        }
    }
    lots.iter()
        .filter(|l| want.contains(l.lot.as_str()))
        .collect()
}

/// The certificate of a lot.
pub fn certificate(lots: &[Lot], id: &str) -> Result<Certificate, String> {
    let nodes = balance(lots)?;
    let rows = trace(lots, id);
    if rows.is_empty() {
        return Err(format!("no lot called {id}"));
    }
    let mut chain = Ledger::<Lot>::default();
    let mut weak = Vec::new();
    for l in &rows {
        chain.append((*l).clone());
        for (missing, what) in [
            (&l.evidence, "no document, photo or seal"),
            (&l.actor, "nobody named"),
        ] {
            let line = format!("{} ({}): {what}", l.lot, l.step);
            if missing.is_empty() && !weak.contains(&line) {
                weak.push(line);
            }
        }
    }
    for n in nodes
        .iter()
        .filter(|n| !n.balanced() && rows.iter().any(|l| n.outputs.contains(&l.lot)))
    {
        weak.push(format!(
            "{} from {}: {:.2} in, {:.2} out ({:+.1}% unaccounted, tolerance ±{TOLERANCE_PCT}%)",
            n.element,
            n.inputs.join(" + "),
            n.qty_in,
            n.qty_out,
            n.gap_pct()
        ));
    }
    Ok(Certificate { chain, weak })
}

/// Lose `pct` % across the step fed by `inputs`: everything made from them,
/// directly or later, carries less. For the reference check.
pub fn leak(lots: &[Lot], inputs: &[String], pct: f64) -> Vec<Lot> {
    let mut fed: BTreeSet<&str> = inputs.iter().map(String::as_str).collect();
    lots.iter()
        .map(|l| {
            let mut out = l.clone();
            if l.from.iter().any(|f| fed.contains(f.as_str())) {
                fed.insert(&l.lot);
                out.qty *= 1.0 - pct / 100.0;
            }
            out
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lots(csv: &str) -> Vec<Lot> {
        let text = format!("{}\n{csv}", COLUMNS.join(","));
        let (columns, rows) = crate::table::split(&text);
        parse(&columns, &rows).unwrap()
    }

    #[test]
    fn the_demo_chain_closes() {
        let nodes = balance(&demo()).unwrap();
        assert!(nodes.len() >= 10);
        assert!(nodes.iter().all(Node::balanced), "{nodes:#?}");
    }

    #[test]
    fn a_two_percent_leak_is_flagged_at_that_step_only() {
        let demo = demo();
        for n in balance(&demo).unwrap() {
            let flagged: Vec<Node> = balance(&leak(&demo, &n.inputs, 2.0))
                .unwrap()
                .into_iter()
                .filter(|x| !x.balanced())
                .collect();
            assert!(!flagged.is_empty(), "{n:?} not flagged");
            assert!(
                flagged.iter().all(|x| x.inputs == n.inputs),
                "{n:?} flagged {flagged:#?}"
            );
        }
    }

    #[test]
    fn the_tolerance_is_one_percent_both_ways() {
        let at = |out: &str| {
            let l = lots(&format!("A,s,Au,100,,,,\nB,s,Au,{out},A,,,"));
            balance(&l).unwrap()[0].balanced()
        };
        assert!(at("99") && at("101"));
        assert!(!at("98.9") && !at("101.1"));
    }

    #[test]
    fn an_element_that_vanishes_is_flagged() {
        let l = lots("A,s,Nd,100,,,,\nA,s,Th,4,,,,\nB,s,Nd,100,A,,,");
        let th = balance(&l).unwrap();
        let th = th.iter().find(|n| n.element == "Th").unwrap();
        assert_eq!((th.qty_out, th.balanced()), (0.0, false));
    }

    #[test]
    fn records_that_cannot_be_balanced_are_refused() {
        for (csv, why) in [
            ("B,s,Au,1,A,,,", "no earlier row"),
            ("A,s,Au,1,,,,\nA,s,Au,1,,,,", "twice"),
            (
                "A,s,Au,1,,,,\nB,s,Au,1,A,,,\nC,s,Au,1,,,,\nD,s,Au,1,A+C,,,",
                "two steps",
            ),
            (
                "A,s,Au,1,,,,\nB,s,Au,1,A,,,\nB,s,Ag,1,,,,",
                "different inputs",
            ),
        ] {
            let e = balance(&lots(csv)).unwrap_err();
            assert!(e.contains(why), "{csv}: {e}");
        }
    }

    #[test]
    fn a_certificate_goes_back_to_the_pit_and_names_weak_links() {
        let c = certificate(&demo(), "BAR-0917").unwrap();
        let ids: Vec<&str> = c
            .chain
            .entries()
            .iter()
            .map(|e| e.event.lot.as_str())
            .collect();
        assert_eq!(ids.first(), Some(&"BLK-14"));
        assert_eq!(ids.last(), Some(&"BAR-0917"));
        assert!(!ids.contains(&"TAIL-45") && !ids.contains(&"CLAY-3"));
        assert_eq!(c.chain.verify(), Ok(()));
        assert_eq!(c.weak, ["STK-A (Stockpile): no document, photo or seal"]);
        assert!(certificate(&demo(), "NOPE").is_err());
    }

    #[test]
    fn a_certificate_names_a_step_out_of_balance_on_its_path() {
        // The mill step's other output, the tailings, is part of its balance.
        let bad = leak(&demo(), &["MILL-45".to_string()], 2.0);
        let c = certificate(&bad, "BAR-0917").unwrap();
        assert!(
            c.weak.iter().any(|w| w.starts_with("Au from MILL-45")),
            "{:?}",
            c.weak
        );
    }

    #[test]
    fn an_edited_certificate_does_not_verify() {
        let mut c = certificate(&demo(), "BAR-0917").unwrap();
        c.chain.entries_mut()[1].event.qty += 1.0;
        assert_eq!(c.chain.verify(), Err(1));
    }
}
