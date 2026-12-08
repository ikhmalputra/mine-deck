# Mining and geoscience 3-D software: UI patterns and what a newcomer tool should copy or avoid

Research depth: ~20 tool calls. Vendor help pages were the main source. Several vendor pages (Datamine, Micromine, Deswik, Oasis montaj, VRIFY layer features) returned little or no UI detail. Gaps are listed per section. Items marked "unverified" in Inferences come from my background knowledge, not a fetched source.

## 1. Scene layout: panels, object tree, properties, timeline, sections, camera

### Takeaway
Pro tools share one skeleton: a data tree on the left, a 3-D scene in the centre, a separate list of "what is in the scene now", and a properties panel for the selected object. Leapfrog is the best documented. The others are only partly documented here.

### Cited Findings
- Leapfrog Geo main window has three parts: project tree (all data and tools, in folders), Scene View, and shape list. The Scene View tab = scene window + shape list + shape properties panel. — [Seequent help, Geo overview](https://help.seequent.com/Geo/2023.2/en-GB/Content/basics/overview.htm) (via search summary of 4.x–2025.x help)
- The shape list holds only objects currently in the scene. Each has a remove button, most have a visibility toggle. Changing appearance there does not change the object in the project tree. "Go to Project Tree" jumps from scene object to tree object. Objects enter the scene by drag from tree or "View Object" tick. — [Seequent help, The 3D Scene 2025.3](https://help.seequent.com/Geo/2025.3/en-GB/Content/basics/scene.htm)
- Leapfrog camera: mouse drag rotates, wheel zooms, both-button/wheel drag pans. Keys U, D, E, W, N, S snap to preset views (up, down, east...). Perspective (P) and orthographic (O) toggle. One saved view bookmark (Ctrl+B), lost on shutdown. "Home" resets view to fit all visible objects, so the default camera is "frame everything visible". — [Seequent help, The 3D Scene 2025.3](https://help.seequent.com/Geo/2025.3/en-GB/Content/basics/scene.htm)
- Leapfrog always shows viewing angle and scale in the lower-right of the scene window (Overlays tab controls it). The help page does not describe a compass or lighting controls. — same source
- Leapfrog slicer: toggled with Ctrl+/ ; hides data behind other objects; moving plane (Ctrl+;) is positioned by handles or by dip, dip azimuth, pitch, centre point fields, and is used to measure planar structures. Split views can show plan view or zoomed-out view; "View Unsliced" shows the same content without the slice. — same source
- Leapfrog scene details panel: clicking an object shows a data summary panel, filterable, dockable or floatable. — same source
- Leapfrog colouring rules: single colour (chip in shape list), category colourmap (lithology) edited via Edit Colours and Legend window, numeric colourmap auto-generated from data and customisable. Opacity slider in shape list. Legends hidden by default. — [Seequent help, Visualising Data 2025.2](https://help.seequent.com/Geo/2025.2/en-GB/Content/basics/visualise-data.htm)
- Leapfrog display filter: filters by a column, numeric uses a range slider (coarse, double-click for fine), category uses a select list, date/time supported. Applied only when "Enable filter" is ticked. Query filters live in the properties panel. — same source
- Maptek Evolution block model viewer: toolbar with Interactive mode (select blocks/points/objects; hold Alt to navigate) vs Hands Free mode (scroll zoom, drag rotate, middle-drag pan); rectangle/polygon/lasso selection; eye-dome lighting on by default for depth; orthographic/perspective; centre of rotation on selection; dark or light-grey background; coordinate grid only in plan view. A "View Manager" holds guideline layers (Vulcan linework). — [Maptek Evolution help](https://help.maptek.com/evolution/2025.2/topics/key-concepts/models/block-models/origin-block-models-view.htm)
- Maptek Evolution sectioning: pick model, pick axis X/Y/Z, drag a slider for section position, set section width (min 1 block), optional "lock to grid" so only whole blocks show. A Block Filter panel works the same way. — same source
- Maptek Vulcan can display only blocks above a cut-off to hide low grade; dynamic models can draw extents, centroids, and shade where slices meet the model. — [Maptek Vulcan 2026 help, Display Regular Model](https://help.maptek.com/vulcan/2026/topics/Block/Viewing/Block_Viewing_DisplayRegularModel.htm) and [Modify Dynamic Model](https://help.maptek.com/vulcan/2026/topics/Block/Viewing/Block_Viewing_ModifyDynamic.htm) (via search summary)
- Micromine: Vizex is the graphics module; a "record tree" in the viewport shows checked records glowing yellow, with a mode to show only focused items. Layers are saved in a Vizex layer types pane. — [Micromine Origin & Beyond knowledge base](https://micromine-origin-beyond.zendesk.com/) (search summary only; page context unclear)
- Datamine: the 3D window uses a "3D Data View Hierarchy" and lets users "spawn" many copies/variations of data from project files. — [Datamine Studio docs](https://docs.dataminesoftware.com/StudioNPVS/Latest/VR_Help/Visualizing%20in%20VR.htm) (search summary; this is Studio NPVS/Mapper VR help, not RM)
- Mira Geoscience ANALYST: free 3D viewer app to import, visualise, annotate, save and distribute 3D models; offers dynamic slicing and linked 2D/3D views; a project exports to one GEOH5 file that any stakeholder opens free in the viewer. Paid Pro tiers add creation, editing, processing. — [Mira Geoscience, 3D viewer](https://www.mirageoscience.com/mining-industry-software/geoscience-analyst/3d-viewer/)
- Deswik: Deswik.CAD 3-D is linked to Gantt-based Deswik.Sched. Layouts include task/resource Gantt, PERT, and linked 3-D solid animation viewers. Task solids in 3-D can take the colour of their Gantt bar, and task selection syncs between grid and 3-D. Free vSched / SViz view designs. — [Deswik scheduler visualisation](https://deswik.com/?p=134) and [Deswik interactive scheduling](https://deswik.com/?p=40) (via search summary; direct fetch of p=134 returned no UI detail)

### Inferences
- The recurring pattern is: tree (all data) vs scene list (what is on screen now) vs properties (how it looks). Two lists is a deliberate split; newcomers need only the second.
- Timeline = Gantt grid linked by selection to 3-D (Deswik). Period colouring is the colour of the schedule bar, so one colour key serves both views.
- Default camera in Leapfrog is "fit all visible"; none of these tools opens on a curated, story-led view.
- Always visible in Leapfrog: tree, shape list, scale and view angle. Legends are off by default (a weakness for newcomers; unverified whether other tools differ).

### Gaps
- Seequent Central web viewer: no UI detail found (panel layout, tools). Seequent articles only describe sharing and commenting.
- Datamine Studio RM and Discover: no layout page retrieved. Seequent Oasis montaj: nothing retrieved. Micromine Origin: only fragments. Maptek Vulcan Isis/Envisage window layout: not retrieved. Deswik period-colour settings: not found.
- No verified descriptions of default camera for Datamine, Micromine, Vulcan, Deswik.

## 2. How drillholes, block models, pits/schedules and flowsheets are drawn

### Takeaway
Drillholes and blocks are coloured by category or numeric colourmap, with cut-off/range filters and slice planes to cut through the volume. Pit and schedule displays colour solids by period/Gantt bar. Flowsheet displays were not found.

### Cited Findings
- Leapfrog: drillhole and block model colour options follow single / category / numeric rules; labels can be added to collars, intervals and 2-D slices; opacity, legend and display filter apply. Slice mode is set per object in the properties panel. — [Seequent help, Visualising Data 2025.2](https://help.seequent.com/Geo/2025.2/en-GB/Content/basics/visualise-data.htm)
- Leapfrog block models can show text on a 2-D slice (default value = the colouring column); filters via query filter in properties; display filter (2025.2) switches on/off without redefining and gives a range slider on numeric columns. — [Seequent help, Block Models 2025.3](https://help.seequent.com/Geo/2025.3/en-GB/Content/block-models/block-models.htm) and [Seequent community, block model filter and display](https://community.seequent.com/discussion/1854/src) (search summary)
- Vulcan: show all blocks or only blocks above cut-off; draw block extents or centroids. — [Maptek Vulcan 2026 help](https://help.maptek.com/vulcan/2026/topics/Block/Viewing/Block_Viewing_DisplayRegularModel.htm)
- Deswik: scheduled task solids animate in 3-D, coloured by Gantt bar colour; MineSched (3DS GEOVIA) documents animating schedules with blocks coloured by material class. — [Deswik](https://deswik.com/?p=134); [GEOVIA community tip](https://3dswym.3dexperience.com/post/geovia-user-community/minesched-tip-animate-minesched-schedules-with-blocks-colored-by-material-class_97PtFuPpSY6xCqktB8iepA) (search summary)
- Datamine Studio RM 2.0 Plots window: generate multiple overlays for a block model and swap between them. — [Datamine docs](https://docs.dataminesoftware.com/StudioRM/2.0/COMMON/Window_PLOTS_Overview.htm) (search summary)

### Inferences
- Pro tools expose every drawing option (trace, interval, disc, labels) as per-object settings. A newcomer tool should hard-code two or three good defaults.
- Slicing is the core "see inside" move across all tools: a plane with a slider (Maptek), or a movable slicer (Leapfrog).

### Gaps
- Leapfrog help page did not cover drillhole traces, discs, isosurfaces by name.
- No source found on drawing processing flowsheets in any of these tools. Flowsheets seem to live in separate process-simulation tools, not the 3-D scene (unverified).
- Grade-tonnage curve placement in the UI: not retrieved.

## 3. Resource classification, uncertainty, simulations, P10/P50/P90

### Takeaway
I found no vendor UI documentation on how measured/indicated/inferred, simulation or P10/P50/P90 are shown. Only the research literature on block-level classification was found.

### Cited Findings
- Resources are split into Inferred, Indicated, Measured in increasing geological confidence; most Inferred could be upgraded to Indicated with more exploration (JORC framing). — [CCG classification paper](https://ccg-server.engineering.ualberta.ca/CCG%20Publications/CCG%20Annual%20Reports/Report%205%20-%202003/22-uncertaintyclass.pdf) (search summary)
- Block-by-block classification based on confidence-interval width gives a "slightly noisy map or a map with isolated regions around drillholes"; smoothing may be needed before display. — same source family ([CCG 2004 resource classification](https://ccg-server.engineering.ualberta.ca/CCG%20Publications/CCG%20Annual%20Reports/Report%206%20-%202004/304-Resource%20Classification.pdf)) via search summary

### Inferences
- A classification layer is just a category colourmap on a block model. A smoothed polygon/shell per class is easier for non-specialists than noisy blocks.
- P10/P50/P90 is better shown as numbers or a range bar beside the scene than painted in 3-D (unverified design view).

### Gaps
- No vendor docs on resource-class colours, conditional simulation display or probability maps retrieved. Needs Leapfrog Edge, Vulcan, Datamine manuals.

## 4. Web and lightweight viewers: what they simplify

### Takeaway
Viewers drop modelling and keep spin, slice, measure, show/hide, and comment. Central and Leapfrog Viewer are aimed at non-experts, but Central needs an account.

### Cited Findings
- Leapfrog Viewer: anyone can view exported scene files; spin, slice, measure; choose which data/scenes/models show to cut clutter; see what data built the model; works offline in a free desktop app. Building and editing are not offered. — [Seequent Leapfrog Viewer](https://www.seequent.com/products-solutions/leapfrog-viewer/)
- Central web visualisation: share a link to open a 3-D scene in a browser; viewers can be guided to a point such as an area of uncertainty and join the discussion; access needs a Seequent ID and Central project permission; event log of access. Articles target stakeholders with little technical experience. — [Seequent, introducing web visualisation](https://www.seequent.com/the-power-of-connection-introducing-web-visualisation/)
- Sharing rules conflict: one Seequent page says public scenes can be shared by link or embedded; an FAQ says viewers must be Central users and guest invites are in development. Treat public-link claims with caution. — [Seequent public sharing](https://www.seequent.com/engaging-a-wider-audience-just-got-easier-with-centrals-public-sharing/) vs the FAQ summarised by search
- Mira viewer: free, one GEOH5 file as the shared package. — [Mira](https://www.mirageoscience.com/mining-industry-software/geoscience-analyst/3d-viewer/)
- Maptek Evolution: a viewer for block models and Vulcan linework (drop in .dgd.isis files). — [Maptek Evolution help](https://help.maptek.com/evolution/2025.2/topics/key-concepts/models/block-models/origin-block-models-view.htm)

### Inferences
- The common "executive" cut is: pre-built scene, view toggles, slice, measure, comment. No editing.
- Pointing a viewer at an area of uncertainty (Central) is a useful pattern for decisions.

### Gaps
- Deswik web, ArcGIS for mining, Cesium-based mining apps: not researched or not found. No Central web viewer UI screenshots described.

## 5. User complaints and what overwhelms non-experts

### Takeaway
Evidence is thin. Reviews say Leapfrog is easy to start but hard at advanced features; Vulcan and Micromine are described as steeper and costly. Treat all as low-grade evidence.

### Cited Findings
- G2 summary: Leapfrog praised for ease of use and dynamic modelling; many note a steep learning curve for advanced features, hard for students new to 3-D. Vulcan: mixed, "big learning curve", may be unaffordable for small/mid miners, 4.4/5 from 12 reviews. — [G2 Leapfrog Geo](https://www.g2.com/products/leapfrog-geo/reviews), [G2 Vulcan](https://www.g2.com/products/vulcan) (search summaries; direct fetch of G2 returned 403)
- An industry roundup says Micromine reviews note steep learning curves and limited training. The "outdated command-line interfaces, frequent crashes" comment refers to Deswik, not Micromine. — [highways.today roundup](https://highways.today/2026/01/13/top-7-mining-software-solutions/) (low-quality listicle)
- Research: mapping 3-D data to 2-D mouse/touch can give non-intuitive controls and add cognitive load. — [arXiv 2504.09355](https://arxiv.org/html/2504.09355v1)
- AuScope Loop3D project: earlier libraries needed Python skill and kept geoscientists away; a GUI with real-time 3-D visualisation was added so users can check models for errors. — [AuScope Loop](https://www.auscope.org.au/projects/the-loop-project)

### Inferences
- What likely overwhelms newcomers: many per-object style options, two lists (tree and scene list), keyboard-driven camera, no legend by default, jargon in tool names. (Inference from sections 1–2, not from user testing.)

### Gaps
- No Reddit, LinkedIn or forum threads retrieved. No peer-reviewed usability study of mining modelling software found.

## 6. Investor and board-facing 3-D displays (VRIFY)

### Takeaway
VRIFY Present packages a company's 3-D model, 360 imagery and slides into one presentation that works on a web page, iPad or offline. Public information shows the intent but not detailed layer or drillhole UI.

### Cited Findings
- VRIFY Present: "interactive 3D presentations" combining 3-D models, 360 site imagery and interactive corporate slides; presenters switch between slides and 3-D, adjust view live, add live annotations; iPads wirelessly connected; downloadable for low-connectivity; content reorganised per audience. — [VRIFY Present](https://vrify.com/product/present)
- Shows subsurface mineralisation in 3-D, proposed mine components, and project evolution over time on a virtual landscape; customers embed it on their own websites. — [VRIFY Present product page](https://www.vrify.com/product)
- Examples: US Gold Corp CK Gold model shows drilling results, proposed pit and development path; Bravo Luanga has property geology, drilling to date, plus 360° site visit; ICG Silver & Gold district-scale model with 40,000+ m of historical drilling (June 2026). — [Globe and Mail, US Gold](https://www.theglobeandmail.com/investing/markets/stocks/USAU/pressreleases/9601730/us-gold-corp-partners-with-vrify-technology-to-provide-3d-model-of-ck-gold-project/) (fetch 404; from search summary), [Nasdaq, ICG](https://www.nasdaq.com/press-release/icg-silver-gold-launches-interactive-vrify-presentation-showcasing-district-scale) (fetch timed out; search summary)
- VRIFY Signal automatically turns drill results from press releases into interactive 3-D (search summary only). — [VRIFY site](https://vrify.com/)
- VRIFY DORA (VRIFY Predict) uses AI models to highlight mineral potential by deposit type. — [VRIFY product](https://www.vrify.com/product)
- Funding: $6M Series A; a CB Insights figure ($14.66M) does not clearly reconcile. — [VRIFY news](https://vrify.com/resources/vrify-raises-6m-series-a-to-transform-how-mining-companies-communicate-and-drive-investment)

### Inferences
- VRIFY is presenter-led (guided story, annotations, slide switch), not a free-explore tool. This is the likely reason it works for boards.
- The investor view shows mineralisation, drilling and pit, not estimation uncertainty. No source shows resource class or confidence in VRIFY views (absence of evidence only).

### Gaps
- No VRIFY layer toggles, legend, drillhole styling, or screenshots described. The CIM article was paywalled. Other investor-deck 3-D examples were not searched beyond VRIFY.

## 7. What a spatial-first tool for a new Malaysian gold/rare-earth company should adopt or avoid

(Synthesis. Each point is inference from the sections above unless a source is named.)

Adopt
- Open on a fitted, curated camera (the "Home" idea from Leapfrog) with a saved story-led first view, not an empty scene.
- One list only: "what is on screen", with eye toggle and colour key. Hide the full data tree. Keep the "jump to source" link (Leapfrog shape list to tree).
- Always show scale, view angle, and a legend (Leapfrog hides legends by default; reverse that).
- Slice via one plane with a slider and width (Maptek pattern); a range slider for grade cut-off (Leapfrog display filter).
- Colour by category for geology/class, numeric ramp for grade. Hard-code the ramps.
- Click-to-summary panel on any object (Leapfrog scene details).
- Share as a single file/link with free viewing (Mira GEOH5, Leapfrog Viewer); point viewers at an uncertain area (Central).
- Presenter mode with annotations and slide switching for boards (VRIFY).
- Link a timeline/grid to 3-D by selection and shared colour (Deswik) for any schedule step.

Avoid
- Per-object style dialogs, keyboard-only camera shortcuts, and two parallel hierarchies.
- Painting noisy block-by-block classification; smooth it.
- Showing P10/P50/P90 only as colours in 3-D.
- Needing accounts to view (Central) for the board audience.
- Treating a pretty 3-D model as evidence of resource; VRIFY-type views do not show uncertainty in the sources found.

Not verified: any claim about Datamine, Micromine, Vulcan window layout, Oasis montaj, ArcGIS, Deswik web; flowsheet display; real user complaint threads.
