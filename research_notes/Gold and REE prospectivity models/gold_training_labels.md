# Gold training labels for Peninsular Malaysia: documented occurrences and an audit of the existing 32 USGS labels

**Method note.** Research done 7 Dec 2026. I downloaded and read these primary documents in full or in part: GSM Bulletin papers (2002, 2006, 1999, 1986, 2003, 2008), Monument's 2019 Selinsing NI 43-101 and 2010 Famehub NI 43-101, CNMC's 2019 IQPR (SGX), the JMG/Thai DMR border report (2016), an IJAG 2023 paper, the USGS metadata XML, and live USGS MRDS records and WFS. Where I did not read the source myself (WebSearch summaries only) I write "(search summary)". Mindat, MDPI, data.usgs.gov, ouci.dntb.gov.ua and datapages.com returned 403 or a Cloudflare challenge; I did not bypass them, so **no Mindat coordinates were read**. Coordinate tags: **[stated]** = a source prints it; **[converted]** = I converted a source's projected coordinates with pyproj (Kertau RSO, EPSG:3168); **[geocoded]** = OpenStreetMap Nominatim lookup of a named place (ODbL; settlement-level, not the mine); **USGS-A/E** = USGS record, Approximate or Exact location flag. Nothing is invented. Repo context: the 32 current labels are `crates/app/data/peninsula_sites.csv` (31 rows from the USGS Indo-Pacific 2024 geodatabase plus 1 MRDS row), built by `tools/peninsula/build.py`.

---

## 1. Which Peninsular Malaysia gold mines, deposits, prospects and occurrences are documented (with coordinates, style, status, source)?

### Takeaway
About 20 named primary-gold sites are documented to a usable standard, but only Selinsing, Tersang, Sg Luit and the 9 Monument Famehub prospects have source-stated or convertible coordinates (Sokor, Penjom and Raub rest on USGS points or place-name geocodes). Most documented names (Kelantan's "34 gold fields", Kechau Tui, Panggung Lalat, Katok Batu, Sg Sok) have **no published coordinate that I could reach**; they need digitising from the Teoh et al. (1987) JMG report or the figures in the GSM papers.

### Cited Findings

**Central Belt framework (Pahang, Kelantan to Johor)**
- The Central Belt is called the richest gold belt of the Peninsula, running from Batu Melintang near the Thai border through Sokor, Panggung Lalat and Gua Musang (Kelantan) and Selinsing, Kecau Tui, Penjom and Raub (Pahang) to Gunung Ledang in Johor — [Wan Fuad & Heru 2002, GSM](https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100735-PDF.pdf)
- Three primary types: quartz-vein gold (dominant, the only type actively mined), gold in massive sulphide (Manson's Lode at Sokor; Tasik Chini, Pahang, "probably similar"), and gold in skarn (Sg Sok, Kelantan; Mengapur, Pahang, in the Eastern Belt). The gold episode seems tied to intermediate intrusives rather than Triassic granite — same source.
- Type examples with host and fluid data (same source): Kecau Tui = sheared quartz in limestone, 150-300 C, 0.7-1.1 wt% NaCl; Tersang = sheeted veins/stockwork in volcaniclastic and sedimentary rocks, 200-285 C; Selinsing = right-lateral fault zone 10-20 m wide, 150-290 C; Penjom = quartz-sulphide plus carbonate-base-metal overprint, 190-270 C; Raub = quartz shear zone 20-200 cm, 180-330 C.
- Modern classification as orogenic gold in the Gua Musang and Semantan formations (Tersang, Penjom, Selinsing; homogenisation 194-348 C at Selinsing, 221-346 C at Penjom); Bukit Koman and Buffalo Reef did not give usable fluid-inclusion core — [Makoundi et al. 2020, Minerals](https://www.mdpi.com/2075-163X/10/2/111) (search summary; page returned 403)
- Lead-isotope/U-Pb work puts mineralisation at roughly 200 Ma along the Bentong-Raub Suture — [Springer 2022](https://link.springer.com/article/10.1007/s00024-022-03121-w) (search summary)

**Pahang**
- **Selinsing**: location stated as 4 deg 15'00"N, 101 deg 47'10"E, i.e. 421500 mE 470500 mN Kertau RSO; about 65 km north of Raub and 30 km west of Kuala Lipis on the Raub-Bentong Suture; mineralisation in a shear zone striking 350 deg, dipping 60-70 deg east. My pyproj conversion gives 4.2527 N, 101.7853 E, which matches the stated DMS — [Monument 2019 NI 43-101](https://monumentmining.com/site/assets/files/4116/2019-01-31-selinsing-ni43-101.pdf)
- Selinsing resource at March 2018 (inclusive of reserves): Indicated 5,171 kt at 1.49 g/t for 248 koz; Inferred 1,691 kt at 2.02 g/t for 110 koz. **Buffalo Reef**: Indicated 4,525 kt at 1.63 g/t for 238 koz; Inferred 4,706 kt at 1.59 g/t for 241 koz. Block 7 "Felda" tenements are a third Monument zone (same report). Buffalo Reef North is about 2 km north of Selinsing (Mindat, search summary; no coordinates read).
- **Famehub area (Monument, 2010)**: nine prospect polygons published with RSO vertices. Centroids I derived by eye from the vertex table, then converted [converted, accuracy about 1-2 km]: Temau Gajah 4.496 N 101.926 E; Harimau 4.439, 102.001; Leboh 4.401, 101.965; Meraga 4.375, 102.039; Tui Headwater 4.346, 101.990; Satak Serau 4.357, 101.803; Tekai 4.321, 101.889; Daling 4.301, 101.961; Rubber Hill 4.275, 101.819. Four (Harimau, Meraga, Tui Headwater, Leboh) target quartz-pyrite veins in the aureole of the Bukit Tujoh intrusive; Temau Gajah has a 2.26 g/t Au rock chip from an abandoned alluvial mine; Daling has quartz-chlorite shear zones in mudstone; **no resources** (early-stage tenements) — [Famehub NI 43-101, Aug 2010](https://monumentmining.com/site/assets/files/3789/famehubni43-101technicalreportaugt2010.pdf)
- **Penjom** (Ampang Jaleh, Kuala Lipis): J Resources holds licences of 1,221.83 ha; year-end 2023 reserves 414 koz and resources 1,420 koz (company page); Dec 2025 report gives in-pit reserves 171 koz and underground resource 9.7 Mt at 3.21 g/t for about 1.0 Moz — [J Resources](https://www.jresources.com/penjom-mine) (search summary; figures conflict by date). USGS-E point 4.1366 N, 101.9909 E.
- **Tersang**: point 3.98 N, 101.82 E [stated, PANGAEA event location], inferred resource 528,000 oz, CC BY 3.0 data — [Makoundi 2016, PANGAEA](https://doi.pangaea.de/10.1594/PANGAEA.858154). [geocoded] Kampung Tersang 3.996 N, 101.798 E.
- **Raub / Bukit Koman**: systematic mining from 1889 (Australian Syndicate; William Bibby shaft); mine active to 1961/62; more than 1 Moz produced since 1889; restarted around 2010-2011 by Peninsular Gold/RAGM; now closed/in liquidation per earlier repo notes — [MoneyWeek](https://moneyweek.com/9678/penny-shares-small-cap-gold-miner-04514), [Mindat](https://zh.mindat.org/loc-225855.html) (search summaries). [geocoded] Bukit Koman 3.8203 N, 101.8484 E; USGS-E 3.8243, 101.8556. Gold fineness 957 primary, 983 alluvial — [Teh et al. 1999](https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100811-PDF.pdf)
- **Kechau Tui / Ajmal Mine**: about 50 km north of Kuala Lipis on the road to Gua Musang; alluvial first (Sg Tui), primary ore late 1980s, converted to limestone quarry in 1998; sulphide-poor veins with tetrahedrite, fineness 951; Sg Tanum (Aur Gading) carries gold flakes — [Wan Fuad 2008, BGSM 54](https://gsm.org.my/wp-content/uploads/2022/08/bgsm2008010.pdf). Nominatim returned nothing; **no coordinate**.
- **Merapoh Mine** (Lipis): exists as a Mindat locality tagged native gold (search summary). [geocoded] Merapoh town 4.693 N, 102.003 E only.
- **Mengapur / Bukit Botak / Sg Luit (Eastern Belt skarn)**: Mengapur is about 20 km NE of Maran; Zone A is Cu-Au skarn and vein, gold typically below 0.5 ppm; MMC drilled it in 1983 — [Goh et al. 2003](https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100654-PDF.pdf). The Sg Luit gold anomaly (40 km2, centred 102 deg 48'E, 3 deg 41'N [stated], about 60 km from Kuantan) is a halo of the Mengapur Cu-Mo skarn, with alluvial workings from the 1820s and 269 pits in Sg Kertam; placer and primary potential unproven — [Wong & Lee 1986](https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-101406-PDF.pdf). Mengapur copper resource 39.5 Mt at 0.43% Cu and 0.18 g/t Au indicated (Monument 2018, search summary) — [Investing News](https://investingnews.com/daily/resource-investing/base-metals-investing/copper-investing/monument-announces-mineral-resource-update-at-mengapur). [geocoded] Bukit Mengapur 3.741 N, 102.835 E.
- **Bukit Ibam (Rompin)**: Borneo Oil approval Feb 2026 for a 187 ha lease inside a 1,200 ha tenement; estimated 1.89 t gold — [FMT](https://fmtv5.freemalaysiatoday.com/category/business/2026/02/10/borneo-oil-secures-approval-to-start-mining-gold-in-bukit-ibam-pahang) (search summary). [geocoded] Bukit Ibam 3.164 N, 102.974 E; USGS-A 3.24, 103.03.
- **Lake Tasik Chini**: massive-sulphide gold, said "probably similar" to Manson's Lode — GSM 2002 above. [geocoded] 3.428 N, 102.904 E (lake, not a gold site).
- Pahang had seven active gold producers in 2023 (720.8 kg, RM155.6 M); the gold belt is named as Lipis, Raub, Maran, Pekan, Rompin — [FMT 5 Dec 2024](https://www.freemalaysiatoday.com/category/business/2024/12/05/pahang-records-over-720kg-gold-production-worth-rm156mil-says-mb)

**Kelantan**
- **Sokor Project (Ulu Sokor)**: Mining Licence ML 10/2016, about 10 km2, upper Sg Sokor catchment, 80 km SW of Kota Bharu; deposits Rixen (acid volcanic and silicified tuff, strike 2,150 m, 264 holes), Manson's Lode (silicified limestone gossan 3.5 km south of Rixen, 750 m strike, 183 holes), New Discovery, New Found, Ketubong. Resource at 31 Dec 2019: 16,320 kt at 1.7 g/t for 900 koz; 2019 output 10,485 oz (Rixen) plus 1,889 oz (Manson's Lode) plus 15,763 oz CIL. Historic: Asia Mining heap leach 1995-96, about 3,200 oz — [CNMC IQPR 2019 (Optiro)](https://links.sgx.com/1.0.0/corporate-announcements/0CZ0361S55MVX8AS/604725_QPR2019.pdf). [geocoded] Sungai Sokor 5.588 N, 102.051 E. **Style conflict**: older papers call Manson's Lode a Kuroko-type volcanogenic massive sulphide with 165,770 t at 44.7 g/t Au and 296.7 g/t Ag (GSM 2002); CNMC's IQPR describes a breccia-associated carbonate-replacement gossan possibly linked to a quartz-porphyry dyke.
- **Kelgold Project (CNMC)**: 15.5 km2 explore-only concession, about 30 km NW of the Sokor mine, historic workings and soil anomalies, 29 trenches in 2019 — CNMC IQPR above. [geocoded] Kampung Kalai 5.752 N, 101.746 E is the same area per the JMG/DMR report (Kalai).
- **CNMC Pulai Project**: 38.41 km2, about 20 km SW of Gua Musang, alluvial gold about 260 kg historically on the Pulai/Galas rivers, plus feldspar mining — CNMC IQPR above. [geocoded] Pulai 4.790 N, 101.948 E. Chu & Singh 1986 call the Pulai district and Sokor basin the most promising alluvial areas — [GSM 1986](https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-101249-PDF.pdf) (only page 1 of 10 text-extractable).
- **Batu Melintang** (Jeli): [geocoded] 5.707 N, 101.733 E; low-sulphide quartz veins in sheared granite — [Goh et al. 2006, GSM Bull 52](https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100513-PDF.pdf). Same paper lists unlocated names: Katok Batu (mine), Panggong/Panggung Lalat and Panggong Besar (mines, Gua Musang area), Sg Bertam, Sg Teleming, Sg Ketil, Gua Setir, Sg Kenik, Sg Besir-Perias-Berok, Sg Relai, Sg Betis, Sg Mangkok, Sg Depak, Sg Sok (skarn), Sg Yai (W Kelantan). **No coordinates.**
- **Jeli / Kalai area**: Bukit Kuang (Permian volcano-sedimentary, stream sediment to 1.55 ppm Au, Bukit Kecil soil grid, Priority 1 zones) and Kalai (Rookewell 1923: 18 old tunnels, veins 8-38 cm striking N-S at Berching, Razorback, Tekok, Chupan, Chinong; panning continues at Kampung Lawar) — [JMG/DMR border report 2016](https://www.dmr.go.th/wp-content/uploads/2023/02/02-Draft-Report-MINERAL-RESOURCES-ALONG-THE-MALAYSIA-THAILAND.pdf). [geocoded] Kampung Lawar 5.675 N, 101.701 E. Note that Nominatim returned two different "Bukit Kuang" in Kelantan (5.927 N 101.952 E and 5.853 N 102.302 E), so the JMG one is **not resolved**.
- Kelantan history: about 40,000 oz produced 1906-1912, Duff Development Co dredges on Nenggiri and Galas — Chu & Singh 1986 above.
- Kelantan holds more than 50% of Malaysia's gold deposits (Khamar Shah 2012, cited in a paper that used 8 JMG-supplied gold prospects around Gua Musang for training) — [IJAG 2023](https://www.sciencepubco.com/index.php/IJAG/article/download/32095/17710/65831)

**Terengganu (Eastern Belt)**
- **Rusila / Lubuk Mandi** (Marang): 108,000 oz from two shallow pits in the mid-1990s, care and maintenance from 2000, relaunched by GBM Resources and the owner (AASB); exploration target 174-443 koz; "Permint Goldmine" main pit — [Engineering News 2015](https://www.engineeringnews.co.za/article/lubuk-mandi-pours-its-first-gold-2015-04-08), [Utusan 2022](https://www.utusan.com.my/nasional/2022/07/tidak-serik-dulang-emas-di-lubuk-mandi/) (search summaries). Alluvial grain size falls from 3.05 mm near veins to 0.81 mm far away; vein and alluvial fineness about 896, so alluvial gold comes from the local veins — [Teh et al. 1999](https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100811-PDF.pdf). [geocoded] Rusila 5.228 N, 103.192 E; Lubuk Mandi 5.230 N, 103.172 E. Open panning banned since 1990 after a landslide (Utusan); illegal panning continues (26 arrested Mar 2025).

**Johor and Negeri Sembilan**
- The GSM 2002 paper ends the quartz-vein trend at Gunung Ledang (Johor); a Malay version of the paper (search summary) has it passing Bahau and Kuala Pilah. [geocoded] Gunung Ledang 2.373 N, 102.608 E. **No documented mine or prospect with coordinates** found for Negeri Sembilan or western Johor; a 2013 BGSM paper says gold has been mined in Johor and Negeri Sembilan (search summary, not read).
- **Mersing, Johor (Southern Alliance Mining)**: joint venture (85:15) with the Johor ruler, 2021; five plots in Tenggaroh mukim and 7,045.18 ha in the Gunung Arong forest across Tenglu, Padang Endau and Penyabong mukim; Gunung Arong is a permanent forest reserve per the Mersing Draft Local Plan 2030; 21.04% of assays showed gold of 0.1 g/t (company figure); a 6-year MOU with JMG Johor was signed 2026 — [Yahoo/Edge](https://malaysia.news.yahoo.com/spore-firm-partners-johor-ruler-052400737.html), [Edge Singapore](https://alfi.dev.theedgesingapore.com/news/mining/southern-alliance-mining-taps-malaysian-national-agency-expertise-gold-mining) (search summaries). **This is a land-tenure and exploration-licence story, not a documented deposit.**

**Perak, Perlis and the Thai border**
- Berusong / Temengor valley: alluvial gold mined (Scrivenor 1915), possible link to granite-related tin-type mineralisation; Wang Kelian (Perlis): stream sediment 6-127 ppb, later soil work found "no economic significance" — JMG/DMR border report above. Perlis is therefore a **negative** example.
- Thai To Mo (Narathiwat) is across the border: 6,000 oz (1936-40) and 230 kg (1990-96); not Malaysian — same report. USGS MRDS "Toh Moh Deposit" at 6.40 N, 101.68 E is this site.

### Inferences
- A defensible high-confidence positive set is small (about 10 to 12 distinct primary-gold centres): Selinsing-Buffalo Reef, Penjom, Tersang, Raub-Bukit Koman, Kechau Tui, Sokor (Rixen, Manson's Lode), Kelgold area, Pulai, Rusila-Lubuk Mandi, Bukit Ibam, Batu Melintang, and the Famehub prospects as lower-confidence.
- The 9 Famehub polygons and the 34 Kelantan gold fields are the largest unrealised label source. Digitising the Kelantan figure (Goh et al. 2006 Fig 2, after Teoh et al. 1987) would give about 30 to 34 area labels.
- A single-point deposit label is the wrong unit for placer sites. Treat alluvial districts (Pulai, Sg Sokor, Pergau/Tadoh, Sg Terenggun, Sg Tui) as polygons or catchments.

### Gaps
- Coordinates for Kechau Tui/Ajmal, Panggung Lalat, Katok Batu, Panggong Besar, Sg Sok, Sg Depak, Sg Mangkok, Sg Bertam and others. They exist only as figures in the JMG/GSM papers.
- Penjom, Raub, Sokor and Bukit Ibam have no source-stated lat/long in what I could read. I did not open the Penjom or Raub NI 43-101-style reports, the Sokor IQPR map figure, or any Mindat page.
- Teoh, Lee & Foo (1987) *Gold Mineralization and Prospects in Kelantan* and Lee et al. (1986) are unpublished JMG reports, not online.
- UKM, UM, UTM, UMP, USM and UiTM theses were not mined. The UTAS thesis on sediment-hosted gold in the Central Belt is under permanent embargo — [UTAS](https://figshare.utas.edu.au/articles/thesis/Geology_geochemistry_and_metallogenesis_of_selected_sediment-hosted_gold_deposits_in_the_central_gold_belt_Peninsular_Malaysia/23221580).

---

## 2. Which belts carry them, and how many historical alluvial workings are mapped?

### Takeaway
Central Belt (Kelantan to Johor, east of the Bentong-Raub Suture) hosts nearly all producing gold; the Eastern Belt carries skarn and Cu-Au (Mengapur) plus Terengganu veins (Rusila); the Western Belt is a tin belt where gold is a by-product, with thin documentation. I found **no published count or map of historical alluvial workings**.

### Cited Findings
- Central Belt = quartz-vein, massive-sulphide and skarn gold; Eastern Belt includes Mengapur skarn, called "gold-bearing skarn in the eastern gold belt" — [Goh et al. 2003](https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100654-PDF.pdf); [GSM 2002](https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100735-PDF.pdf)
- Kelantan is zoned from west to east: hydrothermal veins (gold zone), gold-base metal (volcanic exhalative), gold-silver-mercury veins, base metal-gold massive sulphide (Ulu Sokor), and skarn Ag-Pb-Zn in the east around the Boundary Range Granite. Five zones, trend said to continue into Pahang and Johor — [Goh et al. 2006](https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100513-PDF.pdf)
- Most Kelantan mines work placers and give about 10% of national annual production; GSM delineated 30 prospective sectors of 1,161 km2 (1987, 1994, 1995 reviews); the caption of Figure 2 says "34 gold fields" — same paper. **The JMG/DMR report instead says at least 30 gold anomalies over about 2,161 km2** — [JMG/DMR 2016](https://www.dmr.go.th/wp-content/uploads/2023/02/02-Draft-Report-MINERAL-RESOURCES-ALONG-THE-MALAYSIA-THAILAND.pdf). The areas differ by 1,000 km2 (probably a typo in one source).
- Gold is hosted mostly in Triassic sediments, then Permian metasediments; Cretaceous-Jurassic Gagau rocks are barren — Goh et al. 2006.
- Western Belt: gold mined in Johor and Negeri Sembilan (2013 BGSM paper, search summary). USGS MRDS records for Perak, Selangor and Negeri Sembilan are all tin; only one has gold as a tertiary by-product (Jelebu, see Q5).
- Historic alluvial: Sg Luit "large Chinese mining town" from the 1820s and 269 pits in Sg Kertam, mostly fine gold (Wong & Lee 1986); Duff Development dredges on Nenggiri/Galas rivers (Chu & Singh 1986); Rookewell 1923 reports 18 old tunnels at Kalai.

### Inferences
- Alluvial workings are documented per area but not as an inventory. The Quaternary alluvium gold in Kelantan (Pulai, Galas, Nenggiri, Pergau, Lebir) is a candidate for a **drainage-based** label, not point labels.

### Gaps
- No JMG alluvial-working layer, no count. Old tin and gold workings may be derivable from Landsat/Sentinel-2 pit scars, but I found no published mapping to cite.
- Terengganu, Perak (Temengor) and Johor belts have no structured inventory.

---

## 3. Are there published compiled lists or databases that can be downloaded or digitised, and under what licence?

### Takeaway
No JMG gold-occurrence database is public. The practical sources are the USGS products (public domain), the PANGAEA Tersang data (CC BY 3.0), company NI 43-101 and IQPR reports (copyright; tenement and coordinate tables can be cited), and JMG figures in GSM papers (to digitise by hand).

### Cited Findings
- USGS Indo-Pacific geodatabase (doi:10.5066/P13YRCDU, 19 countries incl. Malaysia): feature classes for production/processing facilities, exploration sites, and developments; "no formal positional accuracy tests"; each feature class carries `LocConf` (A = approximate, E = exact) and coordinate decimals reflect accuracy; provided "as is" — [USGS metadata XML](https://data.usgs.gov/datacatalog/metadata/USGS.65caa1aed34ef4b119cb3427.xml), [catalog page](https://data.usgs.gov/datacatalog/data/USGS:65caa1aed34ef4b119cb3427). The repo's SOURCES.md records it as public domain; I did not confirm the exact licence text because data.usgs.gov returned 403 to WebFetch (the XML was reachable by curl).
- USGS OFR 2010-1254 "Mineral Facilities of Asia and the Pacific": shapefile ASIA_DATA of about 1,500 facilities, released "as is" — [USGS](https://pubs.usgs.gov/of/2010/1254), [README](https://pubs.usgs.gov/of/2010/1254/ASIA_DD/README.txt). It lists processing and production facilities, not gold occurrences. I did not download the shapefile.
- USGS MRDS is queryable without login. WFS layers `mrds-high` and `mrds-low` take a lat,lon-ordered bbox (`bbox=1.2,99.5,6.8,104.7,urn:ogc:def:crs:EPSG::4326`) and return GML; the Peninsular bbox returned 106 features (see Q5) — [MRDS WFS](https://mrdata.usgs.gov/services/mrds), e.g. [record 10206991](https://mrdata.usgs.gov/mrds/show-mrds.php?dep_id=10206991).
- PANGAEA 858154, Tersang (U-Pb zircon, pyrite chemistry, fluid inclusions, S isotopes; 6 datasets), CC BY 3.0 — [PANGAEA](https://doi.pangaea.de/10.1594/PANGAEA.858154)
- Monument reports on its site list tenement coordinates (Selinsing 2019; Famehub 2010 Table 4.1, RSO vertices); CNMC IQPRs are on SGX — URLs in Q1. Licence: company copyright, no open licence stated.
- Mindat has Penjom, Raub/Bukit Koman, Selinsing, Buffalo Reef North, Pulai fluviatile placer and Merapoh entries (search summaries: [Penjom](https://zh.mindat.org/loc-41281.html), [Pulai placer](https://zh.mindat.org/loc-435592.html)). Mindat is user-contributed, "not complete", and the site is behind a Cloudflare challenge; its licence/API terms were **not checked**.
- JMG itself: JMG supplied 8 prospect points to the IJAG 2023 authors, so a JMG mineral-occurrence dataset exists but is not openly downloadable (inference from that paper).

### Inferences
- OZMIN/GEOROC/CCOP/ASEAN lists could not be confirmed to hold Peninsular Malaysia gold points; I did not find any.
- Fastest label expansion route: (1) digitise Goh et al. 2006 Fig 2 (34 Kelantan gold fields), (2) take Famehub polygons, (3) take CNMC licence areas (Sokor 10 km2, Kelgold 15.5 km2, Pulai 38.41 km2), (4) request the JMG occurrence layer.

### Gaps
- Licence of Mindat data, JMG data-sharing terms, the Malaysian Minerals Yearbook, and the CCOP/ASEAN databases were not reached.

---

## 4. What do the Johor "Mersing cluster" and similar labels represent?

### Takeaway
The five Mersing-area USGS labels (Padang Endau, Penyabong, Tenglu, Mersing, Tenggaroh) are **exploration land parcels from one Singapore-listed company's licence deal**, not gold occurrences. Training on them teaches the model that Southern Alliance Mining's tenure area is gold.

### Cited Findings
- The labels are named "Land in Padang Endau/Penyabong/Tenglu", which matches the wording of the SAM joint-venture land (five Tenggaroh plots; 7,045.18 ha of Gunung Arong forest in Tenglu, Padang Endau, Penyabong mukim) — [Yahoo/Edge](https://malaysia.news.yahoo.com/spore-firm-partners-johor-ruler-052400737.html) (search summary).
- Coordinates are USGS flag A (approximate). Offsets from the mukim place names I geocoded: Padang Endau 12.6 km, Penyabong 9.3 km, Tenglu 7.6 km, Tenggaroh 18.9 km (FELDA Tenggaroh 2.07 N, 103.99 E). Computation is mine, from the CSV values and Nominatim.
- Only company-reported evidence: 21.04% of samples at 0.1 g/t Au — same source.
- The Mersing district is described as a "potential gold belt" in press only (search summary).

### Inferences
- Down-weight or drop these 5 points. At best keep as "weak, tenure-based positive" with 10 to 20 km uncertainty.

### Gaps
- No JMG or peer-reviewed geology for Mersing gold. I did not check Johor's own mining records.

---

## 5. Which USGS MRDS / Indo-Pacific / OFR 2010-1254 gold points are mislocated, duplicated or not gold sites?

### Takeaway
The MRDS Peninsular gold set is tiny and nearly all bad: of 5 AU-coded records in the Peninsular bbox, 2 are outside Malaysia, 2 are tin-dominated and 1 (Penjom) is about 151 km from the mine. In the 32-row training file I find **one clearly misplaced record (Lubuk Mandi), one non-gold record (Jelebu), five land-tenure labels, about six near-duplicates, and about eight unverified**.

### Cited Findings

**MRDS (WFS, 106 Peninsular-bbox features, 5 with AU in the commodity list)**
- Jelebu Tin Field (dep_id 10206991, 102.11977, 2.9513): ore body type **PLACER**, gold is "Tertiary", tin is the other commodity, mining district "Titi", last modified 1978 — [MRDS](https://mrdata.usgs.gov/mrds/show-mrds.php?dep_id=10206991). This is a tin field with gold by-product. [geocoded] Pekan Titi 2.997 N, 102.077 E, 7 km away.
- Penjom (10207066): 3.83451 N, 103.31644 E, "Prospect", AU; **about 151 km** from the 2024 Penjom point. The repo build already swaps it for the USGS 2024 record.
- Bidor Malaya Mine (10021538): codes SN TI_M ZR AU REE, at 4.77 N, 101.109 E, which is the same rounded grid point shared by about 20 Perak tin mines. It is a tin/ilmenite dredging record with by-product gold (inference), not a gold site.
- Toh Moh Deposit (10280815, 101.68308, 6.40095): Thailand (To Mo, Narathiwat), "Past Producer" gold; Bengkalis (10109513, 1.468 N, 102.133 E): Sumatra, Indonesia. Both fall inside a Peninsular bbox but are not Malaysian.
- Many MRDS Malaysian coordinates sit on a coarse repeated grid (e.g. 4.77001/101.10923, 3.27167/101.50484 shared by many mines), so MRDS positions are not site-level.

**Indo-Pacific 2024 rows in `peninsula_sites.csv` (offsets from geocodes; USGS flag in brackets)**
- **Mine in Lubuk Mandi (103.34, 4.41)**: the real Lubuk Mandi is at 5.230 N, 103.172 E [geocoded], **about 93 km north-north-west**. The Marang row (103.17, 5.19) is 4.8 km from Rusila, so it already represents the same mine. Drop the Lubuk Mandi row, or relocate and merge.
- **Mine in Kuala Lipis (101.82, 4.28)** [A]: 4.9 km from Selinsing, but it sits on the Rubber Hill prospect (centroid 4.275 N, 101.819 E, within about 1 km), a Monument exploration tenement, not a mine. Duplicate of the Selinsing cluster.
- **Selinsing STEP / Buffalo Reef South (101.77, 4.27)** [A]: 2.6 km from Selinsing; fine as the same cluster as Selinsing; the CSV has no row for Selinsing itself.
- **Mentique (101.78, 4.34)**, **Fahad Holding (101.84, 4.35)**: both fall inside or at the edge of the Satak Serau / Tekai Famehub tenements; identity unresolved.
- **Northern License Areas (101.8142, 3.9854)** [E]: 0.9 km from the Tersang deposit point, so actually Tersang; the name says nothing about gold.
- **Raub (101.8556, 3.8243)** [E]: 0.9 km from Bukit Koman geocode. Good.
- **Mine in Sokor (102.1, 5.72)** [A]: 20 km from the Sokor Project point; the CNMC licence is one 10 km2 block, so this row is probably a misplaced or duplicate Sokor record. **Sokor Project (102.01, 5.56)** is 5.5 km from Sg Sokor and is plausible.
- **Kelgold (101.72, 5.75)** [A] sits 2.9 km from Kampung Kalai; CNMC says Kelgold is about 30 km NW of Sokor. Consistent. **Mine in Belimbing (101.72, 5.70)** is 1.6 km from Batu Melintang and 5 km from Kelgold: same cluster. (Note: a first search summary said Kelgold is 100 km south, 20 km SW of Gua Musang; the IQPR text shows that refers to CNMC Pulai, not Kelgold.) **Mine in Jeli (101.81, 5.66)** unverified.
- **Pulai (101.9049, 4.7004)** [E]: 11 km from Pulai village geocode, but CNMC places the project 20 km SW of Gua Musang. Plausible, an alluvial-plus-feldspar area rather than a primary deposit.
- **Mine in Rompin (103.07, 3.21)** is 5.5 km from **Bukit Ibam (103.03, 3.24)**; the build's 3 km dedupe lets both through. Treat as one. **Mine in Rompin (103.09, 2.78)** and **Sungai Jabau Gold Mine (103.42, 2.80)**: no source found (a Sungai Jabau search returned nothing).
- **Fortress Mengapur (102.8292, 3.7699)** [E]: 3.3 km from Bukit Mengapur; correct place but a Cu-Au skarn (0.18 g/t Au in indicated resource), so it is a copper-led label, not an orogenic-gold label.
- **Sungai Terengun (102.02, 4.15)**: a river sampled for alluvial gold NW of Penjom (Teh et al. 1999), not a deposit; duplicate of the Penjom catchment.
- **Mine in Marang (103.17, 5.19)**: Rusila-Lubuk Mandi, valid. **Mine in Sungai Tarom (102.76, 5.52)**, **Mine in Kuala Lipis (102.12, 4.20)**: not found in any source I read, unverified.
- **Dabong (102.06, 5.41)** 6.7 km, **Lubuk Bongor (101.8955, 5.5676)** 1.5 km, **Gua Musang (101.91, 4.88)** 6.1 km from their town geocodes; these are placer or small workings with status "assumed active" (a status class from USGS, not an audit).
- **Land in Padang Endau, Penyabong, Tenglu, Mersing, Tenggaroh Prospect**: tenure parcels, see Q4.
- **Bukit Ibam row (103.03, 3.24)** is 10.5 km from the Bukit Ibam place geocode; flag A.
- Missing from the CSV: Selinsing mine itself (4.2527, 101.7853), Tersang as a named deposit, Kechau Tui, Rusila by name, Sg Luit, all Famehub prospects, Batu Melintang, Katok Batu.

**OFR 2010-1254**: facilities (processing and production), not occurrences. I did not download the shapefile or count Malaysian gold rows; the first thing to check is whether it overlaps the 2024 geodatabase.

### Inferences
- Of the 32 current labels, a conservative clean set is about 14 to 16 distinct locations after removing: Jelebu (not gold), Lubuk Mandi (misplaced), 5 Mersing land parcels, duplicates (Rompin 103.07, Belimbing/Kelgold, Mine in Kuala Lipis, Sungai Terengun, Mine in Sokor) and unverifiable rows.
- "A" accuracy points should carry 5 to 15 km position buffers in training (observed offsets above are 1 to 19 km).

### Gaps
- I did not diff the full USGS geodatabase for rows missing from the CSV. The CSV build mask (hand-drawn) may have dropped valid rows.
- Coordinates for Sg Tarom, Jabau, Rompin (103.09, 2.78), Kuala Lipis (102.12, 4.20) and Jeli are untestable without the geodatabase `DsgAttr`/source fields.

### Master site table

Basis key: stated = printed in source; conv = converted from source RSO; geo = Nominatim geocode [geocoded] of a settlement, not the mine; USGS-A/E = USGS location flag; "n/a" = not available. Style key: OG = orogenic quartz-vein; MS = massive sulphide/carbonate replacement; SK = skarn; PL = placer; Vol = volcanic-hosted.

| Name | Lat | Lon | Coordinate basis | Style | Status | Source URL |
|---|---|---|---|---|---|---|
| Selinsing | 4.2527 | 101.7853 | conv from stated 421500E 470500N (also 4°15'N 101°47'10"E) | OG shear zone | Producing/drilling (Monument) | https://monumentmining.com/site/assets/files/4116/2019-01-31-selinsing-ni43-101.pdf |
| Buffalo Reef (south, USGS) | 4.27 | 101.77 | USGS-A | OG | Resource 238 koz Ind + 241 koz Inf | same as above |
| Felda Block 7 | n/a | n/a | no coordinate | OG | Resource lens inside Monument | same as above |
| Penjom | 4.1366 | 101.9909 | USGS-E | OG | Producing (J Resources) | https://www.jresources.com/penjom-mine |
| Tersang | 3.98 | 101.82 | stated (PANGAEA) | OG stockwork | 528 koz inferred; explore | https://doi.pangaea.de/10.1594/PANGAEA.858154 |
| Raub / Bukit Koman | 3.8203 | 101.8484 | geo (Bukit Koman); USGS-E 3.8243, 101.8556 | OG | Closed/care; >1 Moz historic | https://moneyweek.com/9678/penny-shares-small-cap-gold-miner-04514 |
| Kechau Tui (Ajmal Mine) | n/a | n/a | no coordinate, ~50 km N of Kuala Lipis | OG in limestone | Quarry since 1998; artisanal | https://gsm.org.my/wp-content/uploads/2022/08/bgsm2008010.pdf |
| Merapoh Mine | 4.693 | 102.003 | geo (Merapoh town only) | OG? | Mindat locality; status unknown | https://zh.mindat.org/ (search summary) |
| Temau Gajah (Famehub) | 4.496 | 101.926 | conv, centroid ±1-2 km | OG, vein | Prospect | https://monumentmining.com/site/assets/files/3789/famehubni43-101technicalreportaugt2010.pdf |
| Harimau (Famehub) | 4.439 | 102.001 | conv | OG, intrusion contact | Prospect | same |
| Leboh (Famehub) | 4.401 | 101.965 | conv | OG | Prospect | same |
| Meraga (Famehub) | 4.375 | 102.039 | conv | OG | Prospect | same |
| Tui Headwater (Famehub) | 4.346 | 101.990 | conv | OG | Prospect | same |
| Satak Serau (Famehub) | 4.357 | 101.803 | conv | OG | Prospect | same |
| Tekai (Famehub) | 4.321 | 101.889 | conv | OG contact | Prospect | same |
| Daling (Famehub) | 4.301 | 101.961 | conv | OG shear in mudstone | Prospect | same |
| Rubber Hill (Famehub) | 4.275 | 101.819 | conv | OG | Prospect | same |
| Mengapur / Bukit Botak | 3.741 | 102.835 | geo (Bukit Mengapur); USGS-E 3.7699, 102.8292 | SK Cu-Au (Eastern Belt) | Explore (Fortress) | https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100654-PDF.pdf |
| Sg Luit gold anomaly | 3.683 | 102.800 | stated (102°48'E, 3°41'N) | PL + halo of SK | Prospect, unproven | https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-101406-PDF.pdf |
| Bukit Ibam | 3.164 | 102.974 | geo; USGS-A 3.24, 103.03 | OG? | Approved Feb 2026 (Borneo Oil) | https://fmtv5.freemalaysiatoday.com/category/business/2026/02/10/borneo-oil-secures-approval-to-start-mining-gold-in-bukit-ibam-pahang |
| Tasik Chini massive sulphide | 3.428 | 102.904 | geo (lake only) | MS | Historic, "probably similar" | https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100735-PDF.pdf |
| Sokor / Rixen | 5.588 | 102.051 | geo (Sg Sokor); USGS-A 5.56, 102.01 | Vol-hosted silicified tuff | Producing (CNMC) | https://links.sgx.com/1.0.0/corporate-announcements/0CZ0361S55MVX8AS/604725_QPR2019.pdf |
| Manson's Lode | 3.5 km S of Rixen | n/a | no coordinate | MS / carbonate replacement | Producing | same |
| Kelgold area | 5.752 | 101.746 | geo (Kalai); USGS-A 5.75, 101.72 | OG? | Explore (CNMC) | same |
| Batu Melintang | 5.707 | 101.733 | geo | OG, sheared granite | Historic/explore | https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100513-PDF.pdf |
| Pulai (CNMC Pulai) | 4.790 | 101.948 | geo; USGS-E 4.7004, 101.9049 | PL + feldspar | Alluvial historic ~260 kg | https://links.sgx.com/1.0.0/corporate-announcements/0CZ0361S55MVX8AS/604725_QPR2019.pdf |
| Bukit Kuang | n/a | n/a | ambiguous geocode | Vol-sed, PL flakes | Prospect, Priority 1 zones | https://www.dmr.go.th/wp-content/uploads/2023/02/02-Draft-Report-MINERAL-RESOURCES-ALONG-THE-MALAYSIA-THAILAND.pdf |
| Kalai / Ulu Pergau | 5.752 | 101.746 | geo | OG, N-S veins | Historic; panning | same |
| Katok Batu, Panggung Lalat, Panggong Besar | n/a | n/a | no coordinate | OG in sheared granite | Defunct mines | https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-101249-PDF.pdf |
| Sg Sok / Sg Depak / Sg Mangkok | n/a | n/a | no coordinate | SK | Occurrence | https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100513-PDF.pdf |
| Rusila-Lubuk Mandi (Marang) | 5.230 | 103.172 | geo; USGS-A 5.19, 103.17 | OG + PL | Past 108 koz; recommissioning | https://www.engineeringnews.co.za/article/lubuk-mandi-pours-its-first-gold-2015-04-08 |
| Gunung Ledang | 2.373 | 102.608 | geo (mountain only) | OG (southern end of belt) | Occurrence only | https://gsm.org.my/wp-content/uploads/gsm_file_2/702001-100735-PDF.pdf |
| Berusong / Temengor | n/a | n/a | no coordinate | PL | Historic alluvial | https://www.dmr.go.th/wp-content/uploads/2023/02/02-Draft-Report-MINERAL-RESOURCES-ALONG-THE-MALAYSIA-THAILAND.pdf |
| Wang Kelian, Perlis | 6.679 | 100.187 | geo (town) | stream-sediment anomaly | Negative, uneconomic | same |
| Mersing land (5 parcels) | see CSV | see CSV | USGS-A | tenure only | Exploration licence | https://malaysia.news.yahoo.com/spore-firm-partners-johor-ruler-052400737.html |
| USGS: Mine in Lubuk Mandi | 4.41 | 103.34 | USGS-A | none | **Misplaced**, ~93 km off | https://data.usgs.gov/datacatalog/data/USGS:65caa1aed34ef4b119cb3427 |
| USGS/MRDS: Jelebu Tin Field | 2.9513 | 102.11977 | MRDS | PL tin | **Not a gold site** | https://mrdata.usgs.gov/mrds/show-mrds.php?dep_id=10206991 |
| MRDS: Penjom | 3.83451 | 103.31644 | MRDS | n/a | **~151 km off** | https://mrdata.usgs.gov/services/mrds |
| USGS: Mine in Kuala Lipis | 4.28 | 101.82 | USGS-A | prospect (Rubber Hill) | Duplicate of Selinsing cluster | https://data.usgs.gov/datacatalog/data/USGS:65caa1aed34ef4b119cb3427 |
| USGS: Mentique, Fahad Holding | 4.34 / 4.35 | 101.78 / 101.84 | USGS-A | unresolved | Unverified | same |
| USGS: Northern License Areas | 3.9854 | 101.8142 | USGS-E | = Tersang | Rename | same |
| USGS: Mine in Sokor | 5.72 | 102.1 | USGS-A | unresolved | Probable duplicate | same |
| USGS: Mine in Belimbing, Jeli | 5.70 / 5.66 | 101.72 / 101.81 | USGS-A | unresolved | Cluster of Batu Melintang/Kalai | same |
| USGS: Mine in Rompin x2, Sg Jabau | 3.21, 2.78, 2.80 | 103.07, 103.09, 103.42 | USGS-A | unresolved | 103.07 duplicates Bukit Ibam | same |
| USGS: Sg Tarom, Mine in Kuala Lipis (102.12) | 5.52, 4.20 | 102.76, 102.12 | USGS-A | unresolved | Unverified | same |
| USGS: Dabong, Lubok Bongor, Gua Musang | 5.41, 5.5676, 4.88 | 102.06, 101.8955, 101.91 | USGS-A/E | placer/small workings | Assumed active/suspended | same |
