# REE occurrences in Peninsular Malaysia as training labels for a prospectivity model

Scope: Peninsular Malaysia, Pahang first. Research date 2026-12-07. No source found states lat/lon for any REE site. All coordinates below are [geocoded] town-level centroids (from my own knowledge of well-known towns, not from the sources), good to roughly 5-15 km at best. They are NOT deposit positions. Do not train on them at pixel scale. A coordinate marked "none" means no unambiguous place name exists.

Source caveats: several search-tool summaries disagreed with each other or with the primary PDFs. Where I read the primary PDF (JMG/GSM papers, NRES business model) I say so. Items from news snippets only are marked (news).

## 1. Which IAC REE sites are documented, with grade and depth?

### Takeaway
Only a handful of named, in-place IAC sites have published numbers, and none of them are in Pahang with grades. Best grade data: Bukit Enggang (Sik, Kedah), and five JMG follow-up areas in the Western Belt (Baling, Slim River, Kerling, Kuala Pilah, Muar). Pahang has named sites (Sungai Wang/Hulu Jelai in Lipis; Raub; Kuantan profiles) but I found no published grade for Sungai Wang. No source gave coordinates. The state-level JMG "potential area" polygons are the only systematic spatial data, and they exist only as maps in the NRES document.

### Cited Findings

**Kedah**
- Bukit Enggang Granite, Bukit Enggang Forest Reserve, NE of Sik. Study area 1 km2, ridge 140-220 m. Weathered profile 3-7 m thick (B horizon 2-5 m; C thicker than B). Soil TREE 432-1,455 ppm, average 944 ppm (TLREE 408.75-1,357.39 ppm; THREE 12.64-108.31 ppm). Fresh rock average 340.9 ppm (206.7-475.1). Classified ion-adsorption type; REE from easily weathered minerals, not monazite/xenotime/zircon. Soil Th 109-324 ppm, U 5.9-33.4 ppm (Th above the 246.5 ppm exemption threshold in some samples, so radioactivity is a flag). Read from the primary PDF. — [Fauzi et al. 2023, Bull. Geol. Soc. Malaysia 76](https://gsm.org.my/wp-content/uploads/2023/11/Final-3-Fauzi.pdf)
- Same paper: stream concentrates from the Bukit Enggang area contained up to 24% monazite (Teoh 1992, Sungai Tiang area); JMG 2018-2020 state reconnaissance (300 ppm cut-off) found several high-potential locations; Fauzi (2018) found weathered granite profiles up to 706 ppm in Kedah. — [same](https://gsm.org.my/wp-content/uploads/2023/11/Final-3-Fauzi.pdf)
- Kampung Bandar, Baling district, hill Bukit Setang (120-320 m), Kupang Granite; old 1920s alluvial tin mine to the south with monazite. Soil TREE 185-996 ppm, average 435 ppm (n not stated here). — [Fauzi et al. 2026, Bull. GSM 81](https://gsm.org.my/wp-content/uploads/2026/05/02-Fauzi-et-al-30.6.2026.pdf)
- Kedah state claims (news): RM62 billion REE in Sik, Ulu Muda and Baling (2020); MBI Kedah MoU with Jangka Bakat Minerals and Xiamen Tungsten (Jan 2023); state aimed for extraction from 2025. Ulu Muda is forest/water catchment, so the federal government said no mining in forest reserves. No coordinates or grades given. — [FMT 2020](https://www.freemalaysiatoday.com/category/nation/2020/12/03/kedah-to-tap-into-rm62-billion-worth-of-rare-earth-element); [Malay Mail 2023](https://www.malaymail.com/amp/news/money/2023/01/10/mbi-kedah-inks-mou-on-rare-earth-mining-with-chinas-xiamen-tungste/49464); [NST 2024](https://www.nst.com.my/amp/news/nation/2024/11/1139836/kedah-begin-ree-mineral-extraction-next-year)
- A USM report characterises two Kedah clay samples (overburden and tailing) as halloysite/kaolinite/quartz; no locality given. — [USM eRepo](https://erepo.usm.my/entities/publication/f77a220b-dfdb-4dcd-9770-1be2666824d7)
- JMG potential-area ranges for Kedah in the NRES document: 1,005 km2, 1,256,250 t TREE inferred. — [NRES Business Model](https://www.nres.gov.my/ms-my/pustakamedia/Penerbitan/Business%20Model%20for%20the%20Development%20of%20Ion-Adsorption%20Clay%20Rare%20Earths%20Industry%20in%20Malaysia.pdf)

**Perak**
- Kenering (Mukim Kenering, Hulu Perak / Gerik): the only approved IAC pilot, in-situ leaching, started 2022 (news said first production planned Nov 2022). Operator MCRE Resources Sdn Bhd (news, with MB Inc Perak per NRES table). Reported 2,161 ha (5,339 acres, 11 land parcels), next to Belum-Temenggor; EIA says "within" Kenering Forest Reserve (news, unconfirmed boundary). Listed JMG potential area Grik 450 km2, 562,500 t TREE. Pilot done end-2022 with no adverse impact per NRES. Earlier NST 2025 snippet: pilot "on a rubber plantation". Sources conflict on forest reserve vs plantation. — [Eco-Business](https://eco-business.com/news/rare-earth-mining-in-malaysias-perak-forest-raises-environmental-and-health-concerns); [NST 2025](https://www.nst.com.my/amp/news/nation/2025/07/1251786/govt-identifies-sites-rare-earth-mining-potential); [NRES Business Model](https://www.nres.gov.my/ms-my/pustakamedia/Penerbitan/Business%20Model%20for%20the%20Development%20of%20Ion-Adsorption%20Clay%20Rare%20Earths%20Industry%20in%20Malaysia.pdf)
- JMG Perak potential areas (NRES Fig 4.5, read from PDF): Grik 450 km2 / 562,500 t; Selama-Trong (Kerian) 300 km2 / 375,500 t; Kati (Kuala Kangsar) 350 km2 / 437,500 t; Batu Gajah (Kinta) 250 km2 / 312,500 t; total 1,350 km2 / 1,687,500 t TREE. The map also lists anomaly locations: Grik-Kupang, Kamunting/Taiping, Beruas, Keledang/Menglembu, Cangkat Rembian/Tapah, Kati, Chemor, Dinding, Gopeng, Sungkai, Tanjung Malim, Pantai Remis, Manjung. — [NRES Business Model](https://www.nres.gov.my/ms-my/pustakamedia/Penerbitan/Business%20Model%20for%20the%20Development%20of%20Ion-Adsorption%20Clay%20Rare%20Earths%20Industry%20in%20Malaysia.pdf)
- Tibang, near Slim River (Muallim district), Main Range Granite (monazite, xenotime, zircon in streams), hills 147-366 m. Soil TREE 79-1,056 ppm, average 403 ppm. — [Fauzi et al. 2026](https://gsm.org.my/wp-content/uploads/2026/05/02-Fauzi-et-al-30.6.2026.pdf)
- Temoh, Perak: USM report on IAC in weathered granite (XRD kaolinite; no ppm in abstract). — [USM eRepo](https://erepo.usm.my/entities/publication/24a96822-74fe-4ec9-abbe-87b1c866286f/full)
- Bukit Merah (Perak): this is the 1980s Asian Rare Earth monazite plant, not a deposit. See section 2.

**Selangor, Negeri Sembilan, Johor (JMG follow-up areas, same 2026 paper)**
- Kerling, Hulu Selangor, Kalumpang Granite (Gap/Bukit Tinggi Pluton), hills 160-560 m, secondary forest. Soil TREE 190-2,019 ppm, average 542 ppm. — [Fauzi et al. 2026](https://gsm.org.my/wp-content/uploads/2026/05/02-Fauzi-et-al-30.6.2026.pdf)
- Kampung Purun, Kuala Pilah, Negeri Sembilan, Tampin Pluton (Main Range), rubber, 80-240 m. Soil TREE 254-1,826 ppm, average 677 ppm (highest average). — same
- Ladang Pagoh, Muar, Johor, Bukit Mor Granite, oil palm, 20-140 m. Soil TREE 23-769 ppm, average 196 ppm (weak). Rock TREE up to 571 ppm. — same
- Five-area paper summary: TREE in weathered profiles 222-677 ppm (area averages 196-677 ppm); TLREE 144-566, THREE 62-111; sampling 1 km2 grid at 200 m spacing, to 8 m depth, minimum 3 m. — same
- NRES state totals: Selangor 600 km2 / 750,000 t; Negeri Sembilan 550 km2 / 687,500 t; Johor 450 km2 / 562,500 t; Melaka 100 km2 / 125,000 t TREE. — [NRES Business Model](https://www.nres.gov.my/ms-my/pustakamedia/Penerbitan/Business%20Model%20for%20the%20Development%20of%20Ion-Adsorption%20Clay%20Rare%20Earths%20Industry%20in%20Malaysia.pdf)
- Johor Muar and Kelantan/Perak/Kedah spots named in a government statement (Yahoo/NST syndication): Kelantan Tanah Merah, Jeli; Kedah Baling, Kulim; Perak Kati, Trong, Grik; Johor Muar (no figures). — [Yahoo News](https://sg.news.yahoo.com/lynas-issue-lingers-government-pinpoints-040411786.html)

**Pahang (priority)**
- Sungai Wang, Hulu Jelai sub-district, Lipis: Pahang approved 220 ha (May 2024) as the state's pioneer NR-REE mine; handled by Pahang Land and Mines Office and Pahang Mining Corporation; chosen because JMG report flagged Lipis and Raub as REE-rich (small amount in Bentong). No grade, depth or coordinates published in anything I found. Orang Asli land dispute nearby. — [Malay Mail 2024 (via search summary; direct fetch 403)](https://www.malaymail.com/news/malaysia/2024/05/10/mb-sungai-wang-approved-as-pioneer-rare-earth-element-mine-at-pahang-state-assembly/133602); [FMT](https://www.freemalaysiatoday.com/category/nation/2024/05/10/sungai-wang-approved-for-pahangs-first-non-radioactive-ree-project)
- Pahang Mining Corporation operates mineral-testing lab and activity in Kuantan, Kuala Lipis, Raub, Muadzam (NRES Table 4.3). Perbadanan Kemajuan Negeri Pahang runs an IAC research station in Kuala Lipis. — [NRES Business Model](https://www.nres.gov.my/ms-my/pustakamedia/Penerbitan/Business%20Model%20for%20the%20Development%20of%20Ion-Adsorption%20Clay%20Rare%20Earths%20Industry%20in%20Malaysia.pdf)
- JMG potential area for Pahang: 1,000 km2, 1,250,000 t TREE inferred (NRES table). A Dec 2025 Bernama/industry article quotes a state figure of about 1.4 Mt REE (RM37.4 bn) and names Kuantan, Raub, Lipis, Jerantut, Cameron Highlands; treat as state claim, not JMG-classified. — [NRES](https://www.nres.gov.my/ms-my/pustakamedia/Penerbitan/Business%20Model%20for%20the%20Development%20of%20Ion-Adsorption%20Clay%20Rare%20Earths%20Industry%20in%20Malaysia.pdf); [Rare Earth Exchanges](https://rareearthexchanges.com/news/pahangs-rm37-4b-rare-earth-claim-promise-precaution-and-the-malaysia-factor-investors-cant-ignore/)
- Kuantan weathered granite profiles (UMPSA conference paper, 2022): three profiles; saprolite is the enriched zone with negative Ce anomaly; leachable fraction mostly LREE (80-90%); soil 64-107 ppm; cited profile averages KG1 105, KG3 397, KG4 99.5 ppm total REE (from a second search snippet, not verified against the paper). Mostly below the 500 ppm rule of thumb. Exact sample locations not obtained (full text blocked). — [UTM library record](https://libmast.utm.my/Record/UMPir36661/Description); [Core copy](https://core.ac.uk/download/328824272.pdf) (not read)
- "NW Pahang" weathered granite IAC: Ubaidillah et al. 2024, IOP Conf. Ser. Earth Environ. Sci. 1422, 012018 (cited in the JMG guidelines paper). I could not open it, so no numbers. — [JMG guidelines, Warta Geologi 52(2)](https://gsm.org.my/wp-content/uploads/2026/08/GN-1-5.8.2026.pdf)
- JMG guideline worked example: average TREE 609.89 ppm over 1 km2 and 10 m depth gives about 5.9 t... as printed "5,946,428 kg = 5.946 metric tonne/km2" (the printed units look wrong; 5,946,428 kg is about 5,946 t, so likely a typo in the paper). Uses bulk density 1.5 t/m3 and 65% recovery. >300 ppm "promising", >500 ppm "suitable for exploitation". — [JMG guidelines](https://gsm.org.my/wp-content/uploads/2026/08/GN-1-5.8.2026.pdf)
- Lynas Malaysia: plant at Gebeng, Kuantan, feed from Mount Weld, Australia. Not a deposit. A RM1 bn Lynas / JS Link magnet plant is planned in Kuantan (3,000 t/y). — [The Star 2026-11-25](https://www.thestar.com.my/news/nation/2026/11/25/malaysia-has-estimated-161-million-metric-tonnes-of-rare-earth-resources-says-minister)

**Kelantan**
- NST 2022: Kelantan NR-REE potential over 2.5 Mt, about RM125 bn, in Tanah Merah, Gua Musang, Jeli (US$12/kg basis; JMG research). — [NST](https://nst.com.my/amp/news/nation/2022/11/851873/kelantan-has-nr-ree-worth-about-rm125-bil-three-its-10-districts)
- Ladang Subong, Gua Musang: about 1,400 ha under exploration, announced May 2026, Japanese government-to-government collaboration, state-corporation land (news; I could not open the article). — [The Star 2026-05-24](https://www.thestar.com.my/news/nation/2026/05/24/kelantan-explores-ree-potential-in-gua-musang); [Utusan](https://www.utusan.com.my/nasional/2026/05/kelantan-teroka-potensi-ree-di-ladang-subong-gua-musang/)
- UMK study of IAC in Gua Musang: highest REE at Pulai (iron nodules); a Jeli study reports high REE in three samples but the figure "8000 to 200 ppm" is garbled in the snippet and cannot be used. — [BIO Web Conf 2023](https://www.bio-conferences.org/10.1051/bioconf/20237304005) (abstract only via search summary)
- JMG potential area Kelantan: 2,050 km2, 2,562,500 t TREE.

**Terengganu**
- Largest JMG potential area: 5,750 km2, 7,187,500 t TREE (8,373,438 t TREO) inferred. 2014 ASM-JMG survey covered granite weathering areas in Setiu, Hulu Terengganu, Marang, Dungun, Kemaman (search summary of Utusan/Bernama). Two areas approved for sampling/exploration (April 2025?). About 70% of state REE reported in permanent forest reserves; concession via MBI Modal. I found no Kenyir-specific document and no site grade. — [NRES](https://www.nres.gov.my/ms-my/pustakamedia/Penerbitan/Business%20Model%20for%20the%20Development%20of%20Ion-Adsorption%20Clay%20Rare%20Earths%20Industry%20in%20Malaysia.pdf); [JMG press-clipping index](https://gis.jmg.gov.my/berita/99-keratan-akhbar/1410-terengganu-exploring-international-partnerships-to-develop-non-radioactive-rare-earth-element-sector-says-mb)

### Inferences
- The 12 usable "point-like" IAC anchors are: Bukit Enggang, Kg Bandar, Tibang, Kerling, Kg Purun, Ladang Pagoh, Kenering, Sungai Wang, Ladang Subong, Kuantan profiles (KG1/3/4), Temoh, Gua Musang Pulai. Of those, quantitative TREE exists for six (the JMG Western Belt five plus Bukit Enggang).
- A defensible label set at granite-pluton resolution: Bukit Enggang Granite (Kedah), Kupang Granite (Baling), Main Range Granite near Slim River, Kalumpang Granite (Kerling), Tampin Pluton (Kuala Pilah), Bukit Mor Granite (Muar). Labelling the polygon of the pluton is more honest than a point.
- Ladang Pagoh (196 ppm avg) is a likely hard negative or weak positive. Use the 300 ppm and 500 ppm JMG thresholds to define label classes.
- The JMG state "potential area" km2 values mean the exact polygons exist in JMG's GIS (Figure 4.3 of NRES document: >300-500, >500-1,000, >1,000 ppm classes and HREE >50/>100 ppm). A data request to JMG for those shapefiles would beat all point labels combined.

### Gaps
- No lat/lon from any source for any site. No grade for Sungai Wang, Raub, Lipis, Kuantan with sample locations, Kenyir/Hulu Terengganu, Jeli, Tanah Merah.
- Could not open: Kuantan UMP/core paper full text, Ubaidillah 2024 NW Pahang, Gua Musang BIO paper, Sanematsu Malaysia work (I found no Sanematsu paper on Malaysian profiles; his Thai and Chinese work is the reference, cited by JMG authors).
- No ASX-listed company with Peninsular Malaysia IAC tenements was found. NRES says two Chinese firms procured tenements in Kedah and Perak via local companies, unnamed.
- I did not find the Bukit Merah (Perak) IAC study the brief hinted at; Bukit Merah only appears as the 1980s ARE plant.
- Menteri Besar Kedah Incorporated (MBI Kedah) site: no coordinates.

## 2. Amang, tin tailings and processing sites: useful as labels?

### Takeaway
Amang and tin-tailing monazite/xenotime sites (Kinta Valley, Klang Valley) mark where heavy minerals were concentrated, not in-place REE. They are weak labels. They are better used as stream-sediment or provenance evidence linking to source granites (Main Range). Processing plants (Lynas Gebeng, ARE Bukit Merah) must not be labels.

### Cited Findings
- Monazite, zircon, xenotime are common by-products of alluvial tin mining; sources trace to the tin granites. — [NRES Business Model](https://www.nres.gov.my/ms-my/pustakamedia/Penerbitan/Business%20Model%20for%20the%20Development%20of%20Ion-Adsorption%20Clay%20Rare%20Earths%20Industry%20in%20Malaysia.pdf)
- Kinta and Klang Valley placers contain monazite and xenotime linked to Late Triassic S-type granites. — [Fauzi et al. 2026](https://gsm.org.my/wp-content/uploads/2026/05/02-Fauzi-et-al-30.6.2026.pdf)
- USM amang studies use Kinta Valley samples; amang REE minerals monazite, zircon, ilmenite, xenotime, struverite; monazite-(Ce) and xenotime-(Y) main phases; 80% liberation below 125 um. — [Characterizing the Amang, KEM 908](https://www.scientific.net/KEM.908.494) (abstract via search); [USM eRepo](https://erepo.usm.my/handle/123456789/18671)
- Monazite concentrate from Ipoh tin tailings (2020, Mining, Metall. Explor. 37:415-431); gravity separation of tin tailings at Kampar, Perak (USM). — [USM eRepo Kampar](https://erepo.usm.my/entities/publication/e0c992d2-ee96-448a-b297-7c05e348abd1/full)
- JMG figures cited by a Thai journal: Malaysian monazite+xenotime output rose from 25 t (2009) to 1,654 t (2018), from alluvial tailings in Ipoh. — [Thai Geosci J](https://ph03.tci-thaijo.org/index.php/TGJ/article/download/1787/1366/8310) (secondary, from a search snippet)
- Bukit Merah / Papan (Perak): Asian Rare Earth plant (Mitsubishi JV) extracted yttrium from monazite, 1980s to early 1990s; thorium waste buried at Papan. Not a deposit. — [Wikipedia](https://www.wikipedia.org/wiki/1982_Bukit_Merah_radioactive_pollution); [Consumers Assoc. chronology](https://consumer.org.my/?p=559)
- Bauxite as REE host: NRES says some JMG reconnaissance samples were from bauxite; a UMS paper uses bauxite from Goh (Bukit Goh), Kuantan, and says bauxite occurs mainly in Pahang, Johor, Sarawak with Sc, La, Ce, Nd; I could not read the numbers (PDF text blocked). — [UMS paper](https://jurcon.ums.edu.my/ojums/index.php/SE/article/download/6174/4133/23978); [NRES](https://www.nres.gov.my/ms-my/pustakamedia/Penerbitan/Business%20Model%20for%20the%20Development%20of%20Ion-Adsorption%20Clay%20Rare%20Earths%20Industry%20in%20Malaysia.pdf)

### Inferences
- Kinta Valley / Ipoh / Kampar / Gopeng tailings: fine as a regional "monazite provenance" layer; do not label as deposits.
- Bukit Goh, Kuantan bauxite is the only named bauxite REE locality; grade unknown. Do not label until numbers are read.

### Gaps
- No verified TREO % for Kinta amang; no list of ex-mining pond sites; no Peninsular primary monazite/xenotime/allanite granite deposit documented as an in-place resource. Allanite is only listed as a granite accessory.

## 3. What did JMG publish nationally (16.1 Mt, 274,887 t, states, map of potential areas)? What did the NRES business-model document list?

### Takeaway
The 16.1 Mt figure is an inferred TREE resource from the 11th Malaysia Plan reconnaissance (2017-2020, 13,000 km2, 10 states, 500-1,000 m spacing). The NRES document gives a per-state table. The 274,887 t "measured" is a later figure from 12MP follow-up work with 50-200 m sampling and no per-state breakdown is public.

### Cited Findings
- NRES Table 4.2 (read from the PDF), inferred resources, TREE (TREO = TREE x 1.165, bulk density 1.9 t/m3): Terengganu 5,750 km2 7,187,500 t; Kelantan 2,050 / 2,562,500; Perak 1,350 / 1,687,500; Kedah 1,005 / 1,256,250; Pahang 1,000 / 1,250,000; Selangor 600 / 750,000; Negeri Sembilan 550 / 687,500; Johor 450 / 562,500; Sarawak 100 / 125,000; Melaka 100 / 125,000. Total 12,955 km2, 16,193,750 t TREE (18,865,721 t TREO). Top five: Terengganu, Kelantan, Perak, Kedah, Pahang. Peninsular rows imply 12,755 km2. Note: values equal exactly 1,250 t/km2 in every row, so this is a uniform-density extrapolation, not site grade. Note also that Sarawak, not Penang or Perlis, is the tenth state. — [NRES Business Model](https://www.nres.gov.my/ms-my/pustakamedia/Penerbitan/Business%20Model%20for%20the%20Development%20of%20Ion-Adsorption%20Clay%20Rare%20Earths%20Industry%20in%20Malaysia.pdf)
- Other NRES points: 5% of inferred resource upgrades to measured gives 950,000 t TREO over 650 km2; 75% conversion gives 710,000 t reserves; 30,000 t/y TREO target gives 23 years; also "potentially upgradable to 60,000 t mineable" (inconsistent wording in the same document); HREE share over 30%; samples included weathered limestone, ultrabasic rock and bauxite as well as granite. — same
- Funding: 11MP RM3.8 m reconnaissance; 12MP RM15.0 m per NRES (but the minister's Nov 2026 statement says RM1.89 m for 12MP follow-up; sources differ). — NRES; [The Star 2026-11-25](https://www.thestar.com.my/news/nation/2026/11/25/malaysia-has-estimated-161-million-metric-tonnes-of-rare-earth-resources-says-minister)
- 274,887 t measured as of 2025 (12MP phase 1). Phase 2 (13MP, 2026-2030): RM38.49 m, 160 km2 across 10 states; 2026: RM9 m, 30 km2 in six unnamed states, target met by October 2026. Largest deposits in Terengganu, Kelantan, Perak, Pahang, Kedah. No state split of the measured figure. — [The Star](https://www.thestar.com.my/news/nation/2026/11/25/malaysia-has-estimated-161-million-metric-tonnes-of-rare-earth-resources-says-minister); [The Vibes](https://www.thevibes.com/articles/news/129956/govt-estimates-16.1-million-tonnes-of-rare-earth-resources-only-274887-tonnes-measured); [Metal.com](https://news.metal.com/en/newscontent/C7H4CIZMSZLMLSDQNME6HF7LO75BAILWMSY7GZA-malaysia-identifies-274887-mt-of-rare-earth-elements-across-10-states) (says "10 states")
- 144,220 ha outside permanent forest reserves have potential for REE mines (NST July 2025). — [NST](https://www.nst.com.my/amp/news/nation/2025/07/1251786/govt-identifies-sites-rare-earth-mining-potential)
- History: ASM 2013-14 preliminary study; JMG 2016 reconnaissance (REE, Th, Sc) found almost all granitic weathered profiles over 300 ppm TREE; JMG guideline JMG.GP.20 (2015), second edition 2026. — [Fauzi 2026](https://gsm.org.my/wp-content/uploads/2026/05/02-Fauzi-et-al-30.6.2026.pdf); [JMG guidelines](https://gsm.org.my/wp-content/uploads/2026/08/GN-1-5.8.2026.pdf)
- The map: NRES Figures 3.14 (IAC occurrences vs tin fields), 4.3 (REE ppm classes, HREE classes), 4.5 (Perak). Also a JMG GIS press-clipping site exists. Vector data are not published in the document. — NRES.
- Date discrepancy: search snippets dated the 274,887 t news both to Nov 2025 and Nov 2026; the 2026-dated Star article is what I fetched.

### Inferences
- Because the per-state tonnage is uniform at 1,250 t/km2 (inferred), do not use it as a continuous target. Use the km2 polygons as coarse positive regions only.

### Gaps
- Per-state split of the 274,887 t; names of the six 2026 states; vector map of potential areas.

## 4. Papers with geochemistry of weathering profiles over specific granites

### Takeaway
Best coordinate-free but pluton-named sources are the JMG-authored Bull. GSM papers. Sanematsu-type work on Peninsular Malaysia was not found.

### Cited Findings
- Fauzi et al. 2023 (Bukit Enggang Granite) and Fauzi et al. 2026 (Kupang, Main Range at Slim River, Kalumpang, Tampin, Bukit Mor granites). Sample grids at 200 m; location maps in figures only. — links above.
- Kuantan weathered profiles (UMPSA 2022). — [UTM record](https://libmast.utm.my/Record/UMPir36661/Description)
- Temoh, Perak (USM 2025), Dinding district Western Tin Belt (USM thesis), Gua Musang (UMK 2023; USM 2024 Petrogeochemistry of Gua Musang granitoids, Panggong Lalat granites). — [USM Gua Musang](https://erepo.usm.my/entities/publication/61fa91c0-4d5c-402c-ada5-6567f0d8dd8e)
- Sanematsu & Watanabe (2016) is the source of the ">50% greater than parent rock" criterion used by Fauzi. Sanematsu's published work in the results is from Thailand (Phuket Kata Beach 12 m profile: 578-1,084 ppm below 4.5 m) and China, not Malaysia. — [Fauzi 2023](https://gsm.org.my/wp-content/uploads/2023/11/Final-3-Fauzi.pdf)

### Inferences
- Phuket is useful as an analogue of the Western Belt but not as a label.

### Gaps
- Sample coordinates for every paper above sit in figures or tables I could not extract; request from authors (JMG, afif@jmg.gov.my per paper).

## 5. Company and government releases naming sites

### Takeaway
Government statements name districts, never coordinates. Lynas and the Chinese partners are processing, not exploration.

### Cited Findings
- Perak: Malaco Mining + Carester SAS (France) MoU 4 July 2025 for a 13,000 t/y separation plant (location not stated); Kenering ISL project. — [The Star](https://www.thestar.com.my/news/nation/2026/11/25/malaysia-has-estimated-161-million-metric-tonnes-of-rare-earth-resources-says-minister)
- Kelantan: non-binding MoU with Lynas for mixed rare earth carbonate supply (2025); Ladang Subong. — [FMT](https://www.freemalaysiatoday.com/category/nation/2025/05/30/lynas-kelantan-ink-mou-for-mixed-rare-earth-carbonate-supply)
- Pahang: Sungai Wang approval; Pahang denied claims of illegal oxide production in Lipis (Feb 2024). — [Pahang govt PDF](https://pahang.gov.my/pahang/resources/PDF/Berita/2024/Februari/(13hb)_KERAJAAN_PAHANG_NAFI_PENGELUARAN_NADIR_BUMI_OKSIDA_DI_LIPIS.pdf)
- Terengganu: Mineral Council and research centre; two areas approved for sampling (unnamed). — [JMG press clipping](https://gis.jmg.gov.my/berita/99-keratan-akhbar/1410-terengganu-exploring-international-partnerships-to-develop-non-radioactive-rare-earth-element-sector-says-mb)
- Kedah: MBI Kedah / Jangka Bakat Minerals / Xiamen Tungsten.
- Hulu Jelai (Pahang) rare earth mine "can fit in 924 football fields" (Malaysiakini) is the Sungai Wang project under another name; not verified. — [Malaysiakini](https://www.malaysiakini.com/news/566497)

### Gaps
- No ASX or other listed explorer with a named Peninsular site found. No MIDA or MyREE site list found.

## Table: all sites

Lat/lon are [geocoded] town-level centroids from my own knowledge, approximate to about 10 km or more. "none" means I will not guess. They are for locating the nearest town only.

| Name | Lat | Lon | Coordinate basis | Type | Grade / resource | Usable as label | Source |
|---|---|---|---|---|---|---|---|
| Bukit Enggang Granite, NE of Sik, Kedah | 5.81 | 100.74 | [geocoded] Sik town; site is NE of it, forest reserve | IAC, weathered granite | Soil TREE 432-1,455 ppm, avg 944; profile 3-7 m | Yes, strongest (but coordinate only to pluton/town) | https://gsm.org.my/wp-content/uploads/2023/11/Final-3-Fauzi.pdf |
| Kampung Bandar / Bukit Setang, Baling, Kedah | 5.68 | 100.92 | [geocoded] Baling town | IAC, Kupang Granite | TREE 185-996 ppm, avg 435 | Yes (moderate) | https://gsm.org.my/wp-content/uploads/2026/05/02-Fauzi-et-al-30.6.2026.pdf |
| Ulu Muda (Kedah) | none | none | not stated; forest catchment | IAC claim (news) | RM62 bn claim, no grade | No (no grade, no location) | https://www.freemalaysiatoday.com/category/nation/2020/12/03/kedah-to-tap-into-rm62-billion-worth-of-rare-earth-element |
| Kulim (Kedah) | 5.37 | 100.56 | [geocoded] Kulim town | Named potential area; Jerai/Kulim placer monazite earlier | no figures | No (area only) | https://sg.news.yahoo.com/lynas-issue-lingers-government-pinpoints-040411786.html |
| Kenering (Gerik), Perak | none | none | Mukim Kenering named; no coords stated | IAC pilot, in-situ leaching | 2,161 ha; Grik zone 450 km2, 562,500 t TREE inferred | Yes (operating pilot; location at mukim level) | https://www.nst.com.my/amp/news/nation/2025/07/1251786/govt-identifies-sites-rare-earth-mining-potential |
| Selama / Trong, Kerian, Perak | none | none | JMG potential area | IAC potential area | 300 km2, 375,500 t TREE | Yes, coarse (area) | NRES Business Model PDF (URL in section 1) |
| Kati, Kuala Kangsar, Perak | none | none | JMG potential area | IAC potential area | 350 km2, 437,500 t | Yes, coarse | NRES Business Model PDF |
| Batu Gajah, Kinta, Perak | 4.47 | 101.04 | [geocoded] Batu Gajah town | IAC potential area | 250 km2, 312,500 t | Yes, coarse | NRES Business Model PDF |
| Tibang, near Slim River, Perak | 3.83 | 101.40 | [geocoded] Slim River town | IAC, Main Range Granite | TREE 79-1,056 ppm, avg 403 | Yes (moderate) | https://gsm.org.my/wp-content/uploads/2026/05/02-Fauzi-et-al-30.6.2026.pdf |
| Temoh, Perak | 4.35 | 101.25 | [geocoded] Temoh village; approximate | IAC, weathered granite | no ppm in abstract | Maybe (no grade) | https://erepo.usm.my/entities/publication/24a96822-74fe-4ec9-abbe-87b1c866286f/full |
| Kerling, Hulu Selangor | 3.62 | 101.62 | [geocoded] Kerling locality; approximate | IAC, Kalumpang Granite | TREE 190-2,019 ppm, avg 542 | Yes (moderate-strong) | https://gsm.org.my/wp-content/uploads/2026/05/02-Fauzi-et-al-30.6.2026.pdf |
| Kampung Purun, Kuala Pilah, N. Sembilan | 2.74 | 102.25 | [geocoded] Kuala Pilah town | IAC, Tampin Pluton | TREE 254-1,826 ppm, avg 677 | Yes (strong grade) | same |
| Ladang Pagoh, Muar, Johor | 2.05 | 102.57 | [geocoded] Muar town (Pagoh is NE, about 2.15,102.73 not verified) | IAC, Bukit Mor Granite | TREE 23-769 ppm, avg 196 | Weak positive / likely negative | same |
| Sungai Wang, Hulu Jelai, Lipis, Pahang | none | none | name only; Lipis town is about 4.18, 102.05 [geocoded] | IAC pioneer NR-REE project | 220 ha approved; no grade | Yes, as unquantified positive at mukim level | https://www.freemalaysiatoday.com/category/nation/2024/05/10/sungai-wang-approved-for-pahangs-first-non-radioactive-ree-project |
| Raub, Pahang | 3.79 | 101.86 | [geocoded] Raub town | IAC named area (JMG) | no grade | Coarse only | https://www.malaymail.com/news/malaysia/2024/05/10/mb-sungai-wang-approved-as-pioneer-rare-earth-element-mine-at-pahang-state-assembly/133602 |
| Kuantan weathered granite profiles KG1, KG3, KG4, Pahang | 3.81 | 103.33 | [geocoded] Kuantan town; exact site not read | IAC, weathered granite | avg 105 / 397 / 99.5 ppm (unverified) | Weak (mostly under 500 ppm; locations unknown) | https://libmast.utm.my/Record/UMPir36661/Description |
| Jerantut, Cameron Highlands (Pahang) | none | none | named in a Dec 2025 article only | IAC claim | no grade | No | https://rareearthexchanges.com/news/pahangs-rm37-4b-rare-earth-claim-promise-precaution-and-the-malaysia-factor-investors-cant-ignore/ |
| Ladang Subong, Gua Musang, Kelantan | none | none | name only; Gua Musang town about 4.88, 101.97 [geocoded] | IAC exploration | about 1,400 ha | Yes, unquantified | https://www.thestar.com.my/news/nation/2026/05/24/kelantan-explores-ree-potential-in-gua-musang |
| Pulai, Gua Musang, Kelantan | none | none | name only | IAC (iron nodules; highest REE in that study) | no usable figure | Weak | https://www.bio-conferences.org/10.1051/bioconf/20237304005 |
| Tanah Merah, Jeli, Kelantan | none | none | district names | IAC named areas; Kelantan >2.5 Mt claim | JMG Kelantan 2,050 km2, 2,562,500 t | Coarse only | https://nst.com.my/amp/news/nation/2022/11/851873/kelantan-has-nr-ree-worth-about-rm125-bil-three-its-10-districts |
| Setiu, Hulu Terengganu, Marang, Dungun, Kemaman | none | none | district names from survey | IAC survey zones | Terengganu 5,750 km2, 7,187,500 t | Coarse only | NRES Business Model PDF |
| Muar (Johor) | 2.05 | 102.57 | [geocoded] Muar town | IAC named area | Johor 450 km2, 562,500 t | Coarse only | https://sg.news.yahoo.com/lynas-issue-lingers-government-pinpoints-040411786.html |
| Bukit Goh bauxite, Kuantan, Pahang | none | none | place name only (paper sample: Goh, Kuantan) | Bauxite-hosted REE | unknown | No (grade unread) | https://jurcon.ums.edu.my/ojums/index.php/SE/article/download/6174/4133/23978 |
| Kinta Valley amang / tin tailings (Ipoh, Kampar, Gopeng) | 4.60 | 101.08 | [geocoded] Ipoh | Placer/amang monazite-xenotime | 1,654 t mon+xen in 2018 (national, secondary) | No (placer; shows source granite, not in-place) | https://www.scientific.net/KEM.908.494 |
| Kampar tin tailings, Perak | 4.31 | 101.15 | [geocoded] Kampar town | Placer/tailings monazite | gravity recovery study | No (tailings) | https://erepo.usm.my/entities/publication/e0c992d2-ee96-448a-b297-7c05e348abd1/full |
| Sungai Tiang / Bukit Enggang stream sediments, Kedah | none | none | name only | Stream-sediment monazite, up to 24% in concentrates | up to 24% monazite | Maybe as provenance support for Bukit Enggang, not separate | https://gsm.org.my/wp-content/uploads/2023/11/Final-3-Fauzi.pdf |
| Asian Rare Earth plant, Bukit Merah, Perak (and Papan waste site) | 5.02 | 100.68 | [geocoded] Bukit Merah, approximate | Processing plant / waste | thorium waste | No (plant, not deposit) | https://consumer.org.my/?p=559 |
| Lynas LAMP, Gebeng, Kuantan, Pahang | 3.97 | 103.38 | [geocoded] Gebeng, approximate | Processing plant (imported feed) | n/a | No (plant) | https://www.thestar.com.my/news/nation/2026/11/25/malaysia-has-estimated-161-million-metric-tonnes-of-rare-earth-resources-says-minister |
| Malaco / Carester plant (Perak, site unstated) | none | none | not stated | Separation plant | 13,000 t/y | No (plant) | same |
| Kelantan, Selangor, N. Sembilan, Melaka state polygons (JMG) | none | none | JMG maps only | IAC potential areas | Selangor 600 km2, N. Sembilan 550, Melaka 100 | Coarse only; request GIS | NRES Business Model PDF |
