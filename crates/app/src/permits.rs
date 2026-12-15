//! R1, the tenure and permit table: for a state and a commodity, the steps
//! to the right to explore and later to mine, each with who decides, the law
//! and its source. Compiled from research_notes (malaysia_regulation_permits.md
//! and the Pahang Mining Corporation notes). Not legal advice.

use maud::{html, Markup};

/// Where a row applies.
#[derive(Clone, Copy)]
enum At {
    /// Every state.
    All,
    /// The peninsula's states under a State Mineral Enactment, but not this one.
    PeninsulaBut(&'static str),
    /// The peninsula's states.
    Peninsula,
    /// Only these states.
    Only(&'static [&'static str]),
}

/// One step of the permit path.
pub struct Row {
    /// "Explore" now, or "Mine" later.
    pub stage: &'static str,
    pub step: &'static str,
    pub who: &'static str,
    pub law: &'static str,
    /// Only for this commodity ("gold" or "ree"); `None` for both.
    commodity: Option<&'static str>,
    at: At,
    /// Source name and link; `None` shows "unverified".
    pub source: Option<(&'static str, &'static str)>,
    /// The date of the source, or of the reading where the source has none.
    pub as_of: &'static str,
}

const EAST: [&str; 3] = ["Sabah", "Sarawak", "Labuan"];

const ROWS: &[Row] = &[
    Row {
        stage: "Explore",
        step: "Apply for a prospecting licence (up to 2 years) or an exploration licence (up to 10 years).",
        who: "State Director of Lands and Mines (PTG), after a JMG technical recommendation",
        law: "The state's Mineral Enactment",
        commodity: None,
        at: At::PeninsulaBut("Pahang"),
        source: Some(("Mondaq, The Legal Framework of Mining Industry in Malaysia", "https://www.mondaq.com/mining/1095416/the-legal-framework-of-mining-industry-in-malaysia")),
        as_of: "2026-12-06",
    },
    Row {
        stage: "Explore",
        step: "Make a deal with Pahang Mining Corporation (PMC). Since 1 January 2021 every new mineral application in Pahang goes through PMC, the sole mineral tenement holder.",
        who: "PMC, then PTG Pahang",
        law: "Pahang Mineral Enactment; State Executive Council decision MMK 23/2020",
        commodity: None,
        at: At::Only(&["Pahang"]),
        source: Some(("PTG Pahang, mineral unit FAQ", "https://ptg.pahang.gov.my/en/information/soalan-lazim/soalan-lazim-unit-mineral")),
        as_of: "2026-12-06",
    },
    Row {
        stage: "Explore",
        step: "Apply for a general prospecting licence (up to 200 km²) or an exclusive prospecting licence (up to 20 km²).",
        who: "Sarawak state government (the office is not confirmed)",
        law: "Minerals Ordinance 2004 (Cap. 56), in force 1 July 2010",
        commodity: None,
        at: At::Only(&["Sarawak"]),
        source: Some(("Sarawak LawNet, Cap. 56", "https://lawnet.sarawak.gov.my/lawnet_file/Ordinance/ORD_CAP.%2056%20Lawnet.pdf")),
        as_of: "2026-12-06",
    },
    Row {
        stage: "Explore",
        step: "Apply for a prospecting licence under s.6 of the Mining Ordinance 1960. Sabah Mineral Management advises the state, which has issued 26. The Ordinance is being amended.",
        who: "Sabah state government, advised by Sabah Mineral Management Sdn Bhd",
        law: "Sabah Mining Ordinance 1960 (the MDA 1994 does not apply)",
        commodity: None,
        at: At::Only(&["Sabah"]),
        source: Some(("The Star, 6 Nov 2025, SLRAC reviewing key state laws", "https://www.thestar.com.my/news/nation/2025/11/06/slrac-reviewing-key-state-laws-to-strengthen-governance-and-accountability")),
        as_of: "2025-11-06",
    },
    Row {
        stage: "Explore",
        step: "No source found for mineral licences in Labuan.",
        who: "Not known",
        law: "Not known",
        commodity: None,
        at: At::Only(&["Labuan"]),
        source: None,
        as_of: "2026-12-06",
    },
    Row {
        stage: "Explore",
        step: "Get an entry permit before entering a Permanent Reserved Forest. Entry without one is an offence: people were charged at Sik, Kedah, in 2023.",
        who: "State Forestry Department",
        law: "National Forestry Act 1984, s.47",
        commodity: None,
        at: At::Peninsula,
        source: Some(("Malay Mail, 24 September 2023", "https://www.malaymail.com/news/malaysia/2023/09/24/kedah-cops-nab-nine-men-attempting-to-illegally-explore-rare-earth-elements-in-sik/92675")),
        as_of: "2023-09-24",
    },
    Row {
        stage: "Explore",
        step: "Forest entry falls under the state's own forest law.",
        who: "State forest department",
        law: "Sarawak Forests Ordinance 2015; Sabah Forest Enactment 1968",
        commodity: None,
        at: At::Only(&EAST),
        source: None,
        as_of: "2026-12-06",
    },
    Row {
        stage: "Explore",
        step: "Get an Authorisation to Fly at least 14 working days before any drone survey.",
        who: "Civil Aviation Authority of Malaysia (CAAM)",
        law: "Civil Aviation Regulations 2016; Civil Aviation Directive 6011",
        commodity: None,
        at: At::All,
        source: Some(("CAAM standard ATF form", "https://www.caam.gov.my/wp-content/uploads/2026/05/STANDARD-ATF-FORM-03-01-New-Logo.pdf")),
        as_of: "2026-05",
    },
    Row {
        stage: "Explore",
        step: "Clear mineral samples for a lab abroad through JMG's eBMGPermit. JMG commits to comment within 5 days of a complete application. Whether small assay samples need it is not confirmed.",
        who: "JMG",
        law: "JMG mineral export permits",
        commodity: None,
        at: At::All,
        source: Some(("JMG client charter", "https://www.jmg.gov.my/en/client-charter.html")),
        as_of: "2026-12-06",
    },
    Row {
        stage: "Explore",
        step: "Get a licence if thorium or uranium is above the exemption level (commonly 1 Bq/g).",
        who: "Atom Malaysia",
        law: "Atomic Energy Licensing Act 1984 (Act 304)",
        commodity: Some("ree"),
        at: At::All,
        source: None,
        as_of: "2026-12-06",
    },
    Row {
        stage: "Explore",
        step: "Raw rare earths may not be exported (moratorium since 1 January 2024). Since 1 October 2026 NRES may allow an export for R&D or processing only.",
        who: "Ministry of Natural Resources and Environmental Sustainability (NRES)",
        law: "NRES guidelines of 1 October 2026",
        commodity: Some("ree"),
        at: At::All,
        source: Some(("The Star, 7 October 2026", "https://www.thestar.com.my/news/nation/2026/10/07/raw-rare-earths-may-be-exported-for-rd-processing-dewan-rakyat-told")),
        as_of: "2026-10-07",
    },
    Row {
        stage: "Mine",
        step: "Get a mining lease (up to 21 years) before any mining.",
        who: "PTG",
        law: "The state's Mineral Enactment",
        commodity: None,
        at: At::Peninsula,
        source: Some(("Mondaq, The Legal Framework of Mining Industry in Malaysia", "https://www.mondaq.com/mining/1095416/the-legal-framework-of-mining-industry-in-malaysia")),
        as_of: "2026-12-06",
    },
    Row {
        stage: "Mine",
        step: "Get the Operational Mining Scheme approved before mining starts.",
        who: "JMG",
        law: "Mineral Development Act 1994",
        commodity: None,
        at: At::Peninsula,
        source: Some(("Azmi & Associates, legal framework update", "https://www.azmilaw.com/insights/latest-update-on-legal-framework-and-regulations-for-the-mining-sector-and-mining-industry-in-malaysia/")),
        as_of: "2026-12-06",
    },
    Row {
        stage: "Mine",
        step: "Get the Environmental Impact Assessment approved: mining in new areas is a prescribed activity.",
        who: "Department of Environment (DOE)",
        law: "Environmental Quality Act 1974; EIA Order 2015",
        commodity: None,
        at: At::All,
        source: Some(("Mondaq, The Legal Framework of Mining Industry in Malaysia", "https://www.mondaq.com/mining/1095416/the-legal-framework-of-mining-industry-in-malaysia")),
        as_of: "2026-12-06",
    },
    Row {
        stage: "Mine",
        step: "Pay royalty on gold at 15%, raised from 10% by a state circular from 1 January 2026. A miner is appealing: it says the change needs gazettement.",
        who: "Kelantan Land and Mines Office",
        law: "State circular",
        commodity: Some("gold"),
        at: At::Only(&["Kelantan"]),
        source: Some(("The Edge, CNMC royalty circular", "https://theedgemalaysia.com/node/803632")),
        as_of: "2026",
    },
];

/// The rows for a state and a commodity ("gold" or "ree"), in order.
pub fn path(state: &str, commodity: &str) -> Vec<&'static Row> {
    let east = EAST.contains(&state);
    ROWS.iter()
        .filter(|r| r.commodity.is_none_or(|c| c == commodity))
        .filter(|r| match r.at {
            At::All => true,
            At::Peninsula => !east,
            At::PeninsulaBut(s) => !east && state != s,
            At::Only(states) => states.contains(&state),
        })
        .collect()
}

/// The permit path on step 1.
pub fn card(state: &str, commodity: &str) -> Markup {
    let rows = path(state, commodity);
    html! {
        div.card style="margin-top:18px" {
            h2 { "The permit path in " (state) }
            p.small { "Land and minerals are state matters. Not legal advice: confirm each step with the state's Lands and Mines Office (PTG) or a lawyer." }
            table.t {
                thead { tr { th { "When" } th { "Step" } th { "Who decides" } th { "Law" } th { "Source" } } }
                tbody { @for r in &rows {
                    tr {
                        td { (r.stage) }
                        td style="white-space:normal" { (r.step) }
                        td style="white-space:normal" { (r.who) }
                        td style="white-space:normal" { (r.law) }
                        td style="white-space:normal" {
                            @match r.source {
                                Some((name, url)) => { a href=(url) { (name) } }
                                None => { b { "unverified" } }
                            }
                            " (" (r.as_of) ")"
                        }
                    }
                } }
            }
            p.small.muted { "Not known: how long each office takes and what it charges. We found neither published for any state." }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(state: &str, c: &str) -> String {
        path(state, c)
            .iter()
            .map(|r| r.step)
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn pahang_goes_through_pmc_and_perak_through_ptg() {
        let pahang = steps("Pahang", "gold");
        assert!(pahang.contains("Pahang Mining Corporation"), "{pahang}");
        assert!(
            !pahang.contains("prospecting licence (up to 2 years)"),
            "{pahang}"
        );
        let perak = steps("Perak", "gold");
        assert!(
            perak.contains("prospecting licence (up to 2 years)"),
            "{perak}"
        );
        assert!(!perak.contains("PMC"), "{perak}");
        assert!(perak.contains("Permanent Reserved Forest"), "{perak}");
    }

    #[test]
    fn rare_earths_add_atom_malaysia_and_the_export_ban() {
        let ree = steps("Terengganu", "ree");
        let gold = steps("Terengganu", "gold");
        for s in ["thorium", "moratorium"] {
            assert!(ree.contains(s), "no {s}: {ree}");
            assert!(!gold.contains(s), "gold has {s}");
        }
    }

    #[test]
    fn east_malaysia_follows_its_own_laws() {
        let sarawak = steps("Sarawak", "gold");
        assert!(
            sarawak.contains("exclusive prospecting licence"),
            "{sarawak}"
        );
        assert!(!sarawak.contains("Permanent Reserved Forest"), "{sarawak}");
        assert!(!sarawak.contains("mining lease"), "{sarawak}");
        let sabah = steps("Sabah", "gold");
        assert!(sabah.contains("Mining Ordinance 1960"), "{sabah}");
        assert!(!sabah.contains("No licence route found"), "{sabah}");
        assert!(steps("Labuan", "ree").contains("No source found"));
    }

    #[test]
    fn kelantan_gold_carries_its_disputed_royalty() {
        assert!(steps("Kelantan", "gold").contains("15%"));
        assert!(!steps("Kelantan", "ree").contains("15%"));
        assert!(!steps("Perak", "gold").contains("15%"));
    }

    /// Every row is dated, and a row with no source says "unverified".
    #[test]
    fn every_row_has_a_date_and_a_source_or_says_unverified() {
        for r in ROWS {
            assert!(!r.as_of.is_empty(), "{}", r.step);
            if let Some((name, url)) = r.source {
                assert!(
                    !name.is_empty() && url.starts_with("https://"),
                    "{}",
                    r.step
                );
            }
        }
        let h = card("Labuan", "ree").into_string();
        assert!(h.contains("<b>unverified</b>"), "{h}");
        assert!(h.contains("Not legal advice"));
        let h = card("Perak", "gold").into_string();
        assert!(h.contains("The permit path in Perak"));
        assert!(h.contains("href=\"https://www.mondaq.com/"));
    }
}
