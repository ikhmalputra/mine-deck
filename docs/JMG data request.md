# Draft: data request from PMC to JMG

This is a draft for Pahang Mining Corporation (PMC) to adapt and send. Fill every `[ ]` before sending. Send one copy to JMG headquarters and one to JMG Pahang. Put it on PMC letterhead, and cite the Pahang state government's support if PMC has it. JMG's FAQ gives its helpdesk as helpdesk@jmg.gov.my. Its online route for digital data is the MyGEMS Geospatial Data Application.

Why these items: `reports/Gold and REE prospectivity models.md` shows that the open data cannot rank gold ground in Pahang much better than chance. The mine-deck model (E5) puts 5 of 20 hidden gold sites in its best 20% of ground; guessing does that well 37% of the time. Adding the open EMAG2v3 magnetics gave no clear gain. The items below are the layers that no open source replaces.

---

[PMC reference no.]
[Date]

Ketua Pengarah
Jabatan Mineral dan Geosains Malaysia
[Address]

s.k. Pengarah, Jabatan Mineral dan Geosains Malaysia Negeri Pahang
[Address]

Dear Sir/Madam,

**Request for geoscience data over Pahang for mineral exploration planning**

Pahang Mining Corporation [Sdn. Bhd.] asks for the geoscience data listed below, to plan gold and rare-earth exploration in Pahang. We will use the data to choose where to sample and drill first, so that field work starts on the most promising ground.

We ask for the following over the State of Pahang, in digital form where it exists:

1. **Geology and structure.** Geological map units and faults, as GIS vectors, at the finest scale held (1:63,360 or better), with the legend. This includes the Bentong–Raub suture zone and the Central Belt.
2. **Stream-sediment geochemistry.** The regional stream-sediment database, from the programme that began in 1977, with sample coordinates, the element suite and analytical methods, and detection limits. We are most interested in Au, As, Sb, Bi, Cu, Pb, Zn, W, Sn, Th, U and the rare-earth elements.
3. **Airborne magnetics and radiometrics.** Gridded total magnetic intensity and radiometric (K, Th, U) data, with flight-block outlines, line spacing, flying height and survey year. This includes the 1980 Central Belt survey and the 2016 East Coast Economic Region survey, if they cover Pahang.
4. **Rare-earth potential areas.** The ion-adsorption clay REE potential-area polygons for Pahang, with the method used to draw them.
5. **Mineral occurrences.** JMG's mineral occurrence and prospect points for Pahang, with commodity and source.
6. **Terms.** The price of each item, the licence terms, and any condition on how PMC may use or show the data.

We confirm that PMC will use the data only for this purpose, will not pass it to third parties without JMG's written consent, and will credit JMG in any output that uses it. [Add any further undertaking PMC gives, for example on data security.]

Please contact [name, position, phone, email] about this request.

Thank you for your help.

Yours faithfully,

[Signature]
[Name]
[Position]
Pahang Mining Corporation [Sdn. Bhd.]

---

## Second request: Sabah and Sarawak

Use this only if PMC wants the other two states mapped. The model cannot read 85% of their ground. Send one copy each to JMG Sabah and JMG Sarawak, with the same opening and closing as above. Replace the list with:

1. **Geology and structure.** Geological map units and faults of [Sabah / Sarawak], as GIS vectors, at the finest scale held (1:250,000 or better), with the legend.
2. **Mineral occurrences.** Gold and copper-gold occurrence, mine and prospect points, with commodity, deposit type and coordinate datum. For Sarawak this includes the Bau district. For Sabah it includes Mamut, the Tawau and Semporna ground and the Segama area.
3. **Stream-sediment geochemistry.** Samples with coordinates, element suite, methods and detection limits.
4. **Airborne magnetics and radiometrics.** Whatever surveys exist, with their outlines and years.
5. **Use of the online rock maps.** Written permission to use the MyGEMS layers "Lithology of Sabah" and "Lithology of Sarawak" in PMC's software, with credit to JMG.
6. **Terms.** The price of each item and the licence terms.

---

## Before sending, check

- The 1980 and 2016 survey details come from search summaries, not JMG documents. Ask JMG to confirm what exists rather than relying on these names.
- Whether either airborne survey covers the Bentong–Raub zone and the western Pahang gold belt is not known.
- JMG may want the letter in Bahasa Malaysia. Translate it if so.
- When data arrives, add the regional layers to `tools/peninsula/build.py` and keep each one only if the hidden-site test improves. Load tenement-scale data, such as soil assays or a ground survey, on the mine-deck Data page.
