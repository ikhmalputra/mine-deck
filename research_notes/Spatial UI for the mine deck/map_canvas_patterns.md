# Map-first and spatial-canvas UI patterns, and a layout grammar for a full-screen 3-D/map decision tool

Research depth note: about 25 tool calls. Primary sources were fetched for Apple HIG, Felt and Palantir Foundry Map. Google Earth, ArcGIS, kepler.gl, Cesium and the games were covered only by search summaries. Several asked-for products (Mapbox Studio, Foursquare Studio, Bentley iTwin, MSFS, Total War, XCOM, Factorio, Civ VII, Meta/Android XR) were not researched. See Gaps in each section.

## Q1. How do map-first products arrange chrome over the map? (docked vs floating, never covering the map, how inspectors open)

### Takeaway
The products that were verified use a thin top toolbar, one left panel (layers/legend/search), and a right detail panel that stays hidden until something is selected. A bottom table or time strip opens on demand. Felt and Palantir Foundry Map are the clearest documented cases.

### Cited Findings
- Felt has five regions: toolbar (top), legend (left panel), detail panel, table, map. The detail panel opens on the right only when you select a layer or annotation. The table sits at the bottom and opens with "Open table" or the T key. Edit tools and the legend List tab appear only in edit mode (Edit map, Shift+E); viewers see neither. — [Felt help: Tour the interface](https://help.felt.com/getting-started/tour-the-interface)
- Felt's detail panel for a layer has Style, Filter, Components and Data tabs. — [Felt help: Tour the interface](https://help.felt.com/getting-started/tour-the-interface)
- Felt toolbar layout: map name on the left; build tools (Add to map, Data sources, Analysis) in the centre in edit mode; collaborators, basemap menu, Open table, Search, Comment, Share on the right. — [Felt help: Tour the interface](https://help.felt.com/getting-started/tour-the-interface)
- Felt's legend doubles as the viewer's layer switcher: related layers can be grouped so viewers switch between them with a slider or dropdown. Groups appear in the legend alongside data layers and can be toggled on and off. — [Felt help: Layers](https://help.felt.com/layers) (via search summary); [Felt blog: comments, public feedback and grouping](https://felt.com/blog/comments-public-feedback-and-grouping) (via search summary)
- Felt stacks visual weight in three tiers: basemap soft in the background, data layers on top, drawing and annotation tools prominent in the foreground. Annotations always draw above layers; points above lines above polygons/rasters regardless of list order. — [Felt blog / help via search summary](https://felt.com/blog/how-to-design-a-beautiful-map) (the stacking-order claim is from Felt's layer docs, [help.felt.com/layers](https://help.felt.com/layers))
- Palantir Foundry Map: left side holds Layers, Find (search objects and coordinates), Histogram (filter by property and time-series values) and Info. Right side holds Selection ("analyze details about and take actions on the selected items") and Time Selection. Bottom right holds Series (temporal analysis). Selection is made with a Select tool in the top toolbar: select all, invert, or select by drawn shape. — [Palantir Foundry: Map interface overview](https://palantir.com/docs/foundry/map/map-overview/)
- Palantir Workshop Map widget has overlay layers, a legend panel and a selection panel showing selected-object details; it renders with MapboxGL and is not supported on mobile. — [Palantir Foundry: Map widget](https://www.palantir.com/docs/foundry/workshop-widgets/map/) (via search summary)
- Palantir Gaia: left panel has a Data sources section for searching object types, with geometric and time filters applied before objects are added; a "Create shape" window in the left panel tags a drawn shape as an ontology object. — [Palantir: Add Ontology data to Gaia](https://www.palantir.com/docs/foundry/geospatial/add-ontology-data-to-gaia), [Create Ontology objects from Gaia](https://palantir.com/docs/foundry/object-link-types/create-ontology-objects-from-gaia/) (via search summary)
- Google Earth web Projects: Projects icon is in the left navigation. A Project Details panel holds the feature list; reordering it sets narrative order. Each feature is edited in a Property Editor panel. "Present" starts a narrative view that flies location to location with notes on top; full-screen slides serve as title cards or section breaks. — [Google Earth Outreach: Create a map or story](https://google.com/earth/outreach/learn/create-a-map-or-story-in-google-earth-web); sources are 2019-era launch coverage and the tutorial, so current layout may differ
- ArcGIS Experience Builder: the Widget Controller's panels historically opened floating beside the controller icon. A newer "Widget panel arrangement" setting lets a panel be floating or pinned to a fixed canvas area with adjustable position, size and offset (v11.2). Layout containers are Sidebar (two adjacent panels), Row, Flow Row, Accordion, Grid. Scene-related widgets: 3D Toolbox (daylight, weather, shadow, line of sight), Building Explorer, Fly Controller. — [Esri: What's new 11.2](https://doc.arcgis.com/en/experience-builder/11.2/get-started/whats-new.htm), [Esri developer guide: widgets overview](https://developers.arcgis.com/experience-builder/guide/widgets-overview/)
- kepler.gl: Filters are opened from the right navigation bar; interactions (tooltips, brushing, coordinates) and base map (style, globe controls) have their own side-panel sections; "Add More Data" is a top-right button. Docs disagree on whether filters apply to all layers or only layers of the same dataset. — [kepler.gl docs: Filters](https://docs.kepler.gl/docs/user-guides/e-filters), [Add data](https://docs.kepler.gl/docs/user-guides/b-kepler-gl-workflow/a-add-data-to-the-map), [Map settings](https://docs.kepler.gl/docs/user-guides/m-map-settings) (side-panel tab names via search summary only)
- CesiumJS Viewer ships widgets in `@cesium/widgets`: an Animation widget (play, pause, reverse, current time, "shuttle ring" for speed, a realtime button), a separate Timeline widget scrubbing a Clock, a base layer picker, geocoder, and navigation help. Animation and Timeline can be mounted standalone in any container. — [CesiumJS Animation reference](https://cesium.com/learn/cesiumjs/ref-doc/Animation.html), [@cesium/widgets on npm](https://www.npmjs.com/package/@cesium/widgets)
- Generic map-UI advice: keep controls inside the map frame; put zoom controls bottom left or right; put layer controls on the periphery with tooltips; low-contrast controls blend into the map (Apple Maps HIG). — [Adobe XD: map UI tips](https://xd.adobe.com/ideas/process/ui-design/designing-map-ui-tips-and-inspiration/), [UXPin: Map UI](https://www.uxpin.com/studio/blog/map-ui), [Apple HIG: Maps](https://developer.apple.com/design/human-interface-guidelines/maps.md) (all via search summary)

### Inferences
- Common pattern across Felt and Foundry Map: left = what is on the map (layers, legend, find); right = detail of the selected thing; bottom = tabular or temporal view. The right panel is empty or hidden until selection, so the map is uncovered by default.
- Esri's move from "floating beside the icon" to "pinned region" suggests floating panels cause overlap and layout problems in dense apps; docking is the more robust default.

### Gaps
- Not researched: Mapbox Studio, Foursquare Studio, deck.gl examples, Google Maps, Google Earth's own current (2026) layout. No panel pixel widths were found for any product.
- Felt and Palantir fetches gave region names and behaviours but no measured widths or map-share percentages.
- Palantir Gaia has no public description of a "targeting" panel; Gaia docs found were mainly API/admin.

## Q2. Apple visionOS (and spatial) principles that transfer to a 2-D screen showing 3-D content

### Takeaway
Apple's guidance reduces to: keep a few glass panels, anchor them to the content rather than the viewer, use depth only for hierarchy, keep targets large and spaced, and never put text on depth. Several rules (hit-target spacing, ornaments, limited windows) transfer directly.

### Cited Findings
- Ornament: floats in a plane parallel to its window and slightly in front; moves with the window; can sit on any edge; holds buttons, segmented controls, other views. Use it for "frequently needed controls or information in a consistent location that doesn't clutter the window". Keep it visible in general; hide only when people dive into content (video, photo). — [Apple HIG: Ornaments](https://developer.apple.com/design/human-interface-guidelines/ornaments.md)
- Ornament rules: if there are several, balance the window's visual weight and limit the number; keep ornament width the same as or narrower than the window; prefer borderless buttons on the glass background. — [Apple HIG: Ornaments](https://developer.apple.com/design/human-interface-guidelines/ornaments.md)
- Volume ornaments: avoid placing one on the same edge as the toolbar or tab bar; prefer only one additional ornament. — [Apple HIG: Windows](https://developer.apple.com/design/human-interface-guidelines/windows.md)
- Windows use an unmodifiable glass background. "Removing the glass material tends to cause UI elements and text to become less legible"; an opaque background "obscures people's surroundings and can make a window feel constricting and heavy". Glass adapts to lighting and uses specular reflections and shadows to communicate scale and position. — [Apple HIG: Windows](https://developer.apple.com/design/human-interface-guidelines/windows.md)
- Default window is 1280x720 pt, placed about 2 m from the wearer with an apparent width of about 3 m. Choose an initial size that minimises empty areas; set min and max sizes. — [Apple HIG: Windows](https://developer.apple.com/design/human-interface-guidelines/windows.md)
- Use a window for familiar UI; use a volume for bounded rich 3-D content. Place 2-D content inside a volume with attachments pinned to the 3-D content. Minimise 3-D depth inside a window because the system clips it. — [Apple HIG: Windows](https://developer.apple.com/design/human-interface-guidelines/windows.md)
- "Avoid displaying too many windows": too many obscure surroundings and make people feel "overwhelmed, constricted". — [Apple HIG: Spatial layout](https://developer.apple.com/design/human-interface-guidelines/spatial-layout.md)
- Hit targets: place regular buttons with centres at least 60 pt apart and 16 pt or more of space between them; do not let controls overlap other interactive elements. visionOS defines a point as an angle, so size holds at any distance. — [Apple HIG: Spatial layout](https://developer.apple.com/design/human-interface-guidelines/spatial-layout.md)
- Depth: "Use depth to communicate hierarchy" (a sheet makes the window recede on z). "Avoid adding depth to text". Depth suits large important elements (toolbar, tab bar), not small ones; changing depth too often tires the eyes. — [Apple HIG: Spatial layout](https://developer.apple.com/design/human-interface-guidelines/spatial-layout.md)
- Do not anchor content to the viewer's head; anchor it in space. Centre important content in the field of view; avoid distracting motion or bright high-contrast objects in the periphery during immersion. Digital Crown recentres content. — [Apple HIG: Spatial layout](https://developer.apple.com/design/human-interface-guidelines/spatial-layout.md)
- Prefer indirect gestures (look and pinch, hands low) over direct touch; reserve direct for nearby short manipulation. — [Apple HIG: Spatial layout](https://developer.apple.com/design/human-interface-guidelines/spatial-layout.md)
- Eyes: the rounder an item, the easier to target with gaze; borderless ornament buttons get a hover effect when looked at. — [Apple HIG: Eyes / Ornaments](https://developer.apple.com/design/human-interface-guidelines/eyes.md) (via search summary)
- Third-party only (not in Apple text): "ornaments overlap a window's bottom edge by 20 pt" and "avoid stacking translucent layers" — [think.design](https://think.design/?p=3742); not confirmed by Apple HIG, treat as unverified.

### Inferences
- Transfer to a 2-D screen: (a) glass panels with blur keep the scene visible behind chrome; (b) one primary panel plus at most one extra "ornament" strip per panel; (c) attach labels to scene objects (attachment) rather than floating HUD text; (d) 60 pt centres and 16 pt gaps are generous for mouse but right for touch/gaze; (e) use elevation/blur change to show which panel has focus; (f) do not put text on perspective-tilted surfaces.
- Glass legibility caveat: Apple keeps glass legible via system adaptive contrast; on a 2-D web page over a busy satellite or terrain map the designer must supply that contrast (scrim or minimum blur and tint). This is my inference, not an Apple statement.

### Gaps
- Meta Horizon OS and Android XR spatial guidelines were not searched (budget). No published figures for Apple's glass blur radius or opacity were found.

## Q3. Strategy and simulation game map UIs: what makes a dense simulation readable?

### Takeaway
Verified evidence is thin. What is sourced: Civ VI pulled gameplay out of menus and onto the map; lenses are map overlays that can over-tint the terrain; Cities: Skylines II has 33 info views opened from a top-left icon and auto-opened with related build menus; Anno prioritises function over ornament to cut cognitive load.

### Cited Findings
- Civ VI designer Dennis Shirk: wanted to pull gameplay "out of the UI system and into the map" wherever possible; a tutorial system is tied into the UI. — [The Sixth Axis interview](https://www.thesixthaxis.com/2016/08/03/interview-dennis-shirk-on-civilization-vi-and-finding-new-ways-to-play/) (via search summary)
- Civ VI lenses: base game has limited lenses; the community More Lenses mod adds nine (e.g. Barbarian lens). CQUI auto-activates a Scout lens when a scout or ranger is selected (toggle in settings), and an alternate settler lens with CTRL. Forum complaint: lenses cover too much map with solid colour (especially red), obscuring terrain; one suggestion is to tint only unimproved tiles. Colours look different over green land vs blue sea. — [CQUI Community Edition](https://github.com/civfanatics/CQUI_Community-Edition), [More Lenses thread](https://forums.civfanatics.com/threads/more-lenses-now-compatible-with-gathering-storm.606150/) (via search summary; community mods, not Firaxis rationale)
- Civ VII: 2K states "we missed the mark with UI at launch". — [2K Civ VII dev page](https://civilization.2k.com/civ-vii/from-the-devs/loading-screen/) (via search summary)
- Cities: Skylines II: 33 info views, opened from an icon at top-left; relevant views open automatically when the matching construction menu opens. — [gameplay.tips guide](https://gameplay.tips/guides/cities-skylines-ii-info-views-guide.html) (fan guide, via search summary)
- Cities: Skylines II after Iceflake took over: City Corner #15 (2026-11-12) shows old and new UI side by side, both adjustable, with an updated Coherent UI framework. — [Paradox: City Corner](https://www.paradoxinteractive.com/games/cities-skylines-ii/news/the-road-so-far) (via search summary; confirm date at source)
- Anno 1800 / Anno 117 UI team: functional over decorative to reduce cognitive load; dark blue base gives contrast for white, green, red, yellow; interface "integrated into the game rather than a separate overlay"; understated background for varied content. — [Anno Union devblog](https://www.anno-union.com/devblog-the-user-interface-team-and-a-deeper-dive-into-the-visuals/)
- Ubisoft's Anno UX supervisor (Ivana Randelshofer, Devcom talk) argues intuitive design cuts decoding time. — [Ubisoft news](https://news.ubisoft.com/en-us/article/3FpgxppxEUmS0dciV2vsY7/create-the-unknown-communicating-information-in-games-is-more-complicated-than-you-think) (via search summary)
- Stellaris: PC Gamer praises OS-style conventions (right-click menus), clear icons, good tooltips, strong galaxy map. Article body could not be read, so specifics unverified. — [PC Gamer](https://www.pcgamer.com/why-i-love-stellaris-slick-interface) (via search summary)
- Frostpunk 2 revised HUD and Idea Tree for clarity after delay. — [PCGamesN](https://www.pcgamesn.com/frostpunk-2/ui-improvements) (via search summary)

### Inferences
- Lens pattern for a decision tool: one lens at a time, selected from a fixed strip, with the overlay drawn as a translucent tint or outline that leaves terrain visible. Auto-switch the lens when the task changes (CQUI scout lens, C:S2 menu-linked views) but allow override.
- Civ's own critique (solid colour blocks hiding terrain) argues for transparency caps and contour/edge styles over fill.
- "Move gameplay onto the map" supports putting labels, status and affordances on scene objects rather than in side panels.

### Gaps
- Not found: Firaxis lens design rationale; Civ VII UI; Total War, XCOM, Factorio map, Microsoft Flight Simulator, Stellaris map modes and outliner, Frostpunk HUD specifics; GDC talks; Game UI Database entries; NN/g map articles (search returned none).

## Q4. Command-centre and digital-twin UIs: mixing KPIs with a 3-D scene

### Takeaway
Little firsthand evidence was gathered. Documented: Foundry Map places Time Selection (right) and a Series chart (bottom right) beside the map; Esri offers a Sidebar and Grid layout for dashboards; Cesium separates its clock/timeline widgets so they can be mounted anywhere.

### Cited Findings
- See Q1 for Palantir Foundry Map (Histogram and Series panels pair charts with the map) and Esri Experience Builder (Sidebar, Grid, 3D Toolbox).
- Cesium Animation and Timeline widgets can be constructed standalone in any container and need a resize call when the container changes. — [CesiumJS Animation reference](https://cesium.com/learn/cesiumjs/ref-doc/Animation.html)

### Inferences
- KPIs that belong to the selection go in the right inspector; KPIs about the whole scene go in one slim top or bottom strip; the time control is a bottom strip tied to the scene clock.

### Gaps
- No sources on Bentley iTwin, Unity/Unreal mining digital twins, Esri Dashboards, or Cesium ion app layouts. A report writer should treat this section as unresearched.

## Q5. Common rules: map share, panel widths, panel counts, layer/lens switching, selection to inspector

### Takeaway
Numeric rules were not found in any product doc. The documented common structure is: panels at screen edges, detail panel appears on selection, legend doubles as layer control, bottom strip for table or time.

### Cited Findings
- Detail panel hidden until selection (Felt); Selection panel on right (Foundry Map); selection tools in top toolbar (Foundry Map). — see Q1 sources.
- Felt's legend toggles layers and groups; Foundry's Layers panel manages layers and base layer; Civ lenses and C:S2 info views are single-select overlays from an icon. — see Q1, Q3 sources.
- Apple: limit windows and ornaments; 60 pt target centres, 16 pt gaps; keep ornament no wider than its window. — see Q2 sources.
- Apple Vision Pro default window 1280x720 pt is the only explicit panel size found. — [Apple HIG: Windows](https://developer.apple.com/design/human-interface-guidelines/windows.md)

### Inferences (proposed layout grammar for a full-screen 3-D/map decision tool; this is my synthesis, not sourced)
1. Scene fills 100% of the viewport as the base layer. All chrome is an overlay with glass-like blur and a tint that guarantees text contrast.
2. Four edge zones, each with one owner: top-left = identity and search; left = one "what is shown" panel (layers/lens, legend merged); right = one inspector, closed until selection; bottom = one strip (time or journey step). Camera controls sit in a corner cluster (bottom right).
3. Cap at three simultaneous panels plus the strip. Opening a fourth closes or collapses the oldest. (Apple "avoid too many windows"; Felt shows left plus on-demand right plus on-demand table.)
4. Panels dock to edges, not float freely, and collapse to a rail so the scene can be restored in one click (Esri docking lesson). Suggested working widths 280 to 360 px left, 320 to 400 px right (my guess; validate in a prototype), leaving at least about 50% of a 1440 px viewport clear.
5. One lens at a time, switched from a fixed strip. Lens colours are semi-transparent tints with a hard cap, drawn so terrain stays readable. The legend appears only for the active lens.
6. Selection model: click scene object selects and opens the inspector with the object's tabs; hover shows a short tooltip; Esc clears. Labels attach to the object (visionOS attachment idea).
7. Depth and elevation only for hierarchy: inspector above panels above scene; no 3-D text; keep controls 60 px centres with 16 px gaps for touch.
8. Guided narrative (Google Earth Present mode): a step list that drives the camera and lens together, with a "present" state that hides all panels except the narrative card.
9. Time control = one bottom strip bound to the scene clock (Cesium Animation + Timeline pattern; Foundry Time Selection).

### Gaps
- No sourced figures for panel width, map-share percentage or panel counts in any product. The numbers in item 4 are unvalidated starting points.
- No usability evidence (NN/g or academic) on floating versus docked panels was found; Roth and Harrower 2008 (Cartographic Perspectives) was listed in results but not read.
