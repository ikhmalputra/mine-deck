# Guided journey on one persistent map / 3-D scene

Scope note: ~20 tool calls. Several fetches failed (Esri blog 403, Segel & Heer PDF timeout). Items marked "snippet" come from search summaries, not full-page reads. NYT/Reuters/WaPo 3-D graphics, The Pudding, Furnas fisheye, Material guidance, Figma/Miro/tldraw and Shepherd/Intro.js were NOT researched; see Gaps.

## 1. Story maps and scrollytelling: how the camera is bound to steps

### Takeaway
Every story-map tool stores one camera/layer state per step (centre, zoom, pitch, bearing, visible layers) and applies it when the step becomes active. Trigger is scroll (docked/floating panels) or click (slideshow). Back/forward is just re-applying a stored state, so each step must set its full state, not a delta.

### Cited Findings
- Mapbox storytelling template: each chapter has `location` (center, zoom, pitch, bearing), `speed`, `curve`; `mapAnimation` is flyTo (default), easeTo or jumpTo; `rotateAnimation` slowly orbits after arrival; `alignment` places text left/right/center/full; a `hidden` chapter shows no text but still triggers its camera and layer changes; `callback` runs custom code per chapter. — [mapbox/storytelling README](https://github.com/mapbox/storytelling)
- Same template: `onChapterEnter` / `onChapterExit` arrays set layer opacity; built on Scrollama; `auto` option advances chapters; cannot be embedded in an iframe because it needs the full page. README says nothing about URL hashes or deep links (only that chapter `id` becomes the div id). — [mapbox/storytelling README](https://github.com/mapbox/storytelling)
- Re-entry caveat: a chapter can enter the screen twice (scrolling down, then up), so layer state must be set explicitly in `onChapterEnter` and reset in `onChapterExit`, or the state is wrong when moving backwards. Authors pick each view by moving the map and copying values; choose the view allowing for where the text block sits. — [Mapbox: how to build a scrollytelling map](https://www.mapbox.com/blog/how-to-build-a-scrollytelling-map)
- ArcGIS StoryMaps sidecar: full-display block pairing media with narrative; each slide has a media panel and narrative panel. Docked and floating layouts use vertical scroll navigation; Slideshow layout uses horizontal click navigation (suits less text). Layout can be changed at any time. Media can be a web map, web scene or express map. Map choreography = duplicate a slide and change extent and visible layers per copy. — [USGS-hosted ArcGIS StoryMaps help: add sidecars](https://earthquake.usgs.gov/arcgis/help/en/storymaps/author-and-share/add-sidecars.htm) (same text on [CA DWR mirror](https://gis.water.ca.gov/arcgis/help/en/storymaps/author-and-share/add-sidecars.htm))
- ArcGIS "map actions": buttons (from the narrative panel) or inline links (text toolbar) that change the map view/layers on demand; a button with no configured view acts as "initial map view" reset; several allowed per slide, label each. This is the built-in "leave the script, then return" control. — same help page
- ArcGIS mobile: slideshow uses tap/swipe and an "Expand map" control to enable pan/zoom; docked/floating stack the media above the narrative. Map pan/zoom is locked by default during narrative and unlocked deliberately. — same help page
- ArcGIS Map tour block: up to 100 stops, up to five media per stop; a separate block from sidecar. Snippet only. — [Esri blog search results](https://www.esri.com/arcgis-blog/products/story-maps/constituent-engagement/exploring-six-options-for-presenting-tours-in-arcgis-storymaps) (page itself returned 403)
- ArcGIS StoryMaps auto-generates a direct link to a heading/section (deep link per section). Snippet only. — [Esri: heading links](https://www.esri.com/arcgis-blog/products/arcgis-storymaps/constituent-engagement/storymaps-heading-links)
- Google Earth Projects: "Present" takes a project fullscreen and flies viewers place to place through a narrative; Voyager is a showcase of guided tours, quizzes and layers (50+ stories at launch). Dated 2019; current camera-path controls not verified. — [Google blog: new creation tools](https://blog.google/products-and-platforms/products/earth/new-google-earth-creation-tools/), [TechCrunch/SCMP coverage via search](https://techcrunch.com/2017/06/26/google-earth-comes-to-the-classroom-with-new-educational-tours-and-lesson-plans)
- Cesium Stories: free no-code app; multiple scenes; mixes Google Photorealistic 3D Tiles or Cesium World Terrain with your own 2D/3D data; shared by link or embed. Snippet only; scene/camera binding details not read. — [Cesium Stories intro](https://cesium.com/learn/ion/stories-introduction/)
- CesiumJS primitives for a custom journey: `camera.flyTo` with orientation and easing, chained flights, `lookAtTransform` to orbit a point, and `KmlTour` playlists of fly-to and wait entries. — [CesiumJS camera tutorial](https://cesium.com/learn/cesiumjs-learn/cesiumjs-camera/), [KmlTourFlyTo](https://cesium.com/learn/cesiumjs/ref-doc/KmlTourFlyTo.html)
- Segel & Heer (InfoVis 2010): characterise narrative visualisations along author-driven flow vs reader-driven discovery; seven genres (magazine, annotated chart, partitioned poster, flow chart, comic strip, slide show, video); interactive patterns: martini glass (narrow guided stem, then open exploration), interactive slideshow, drill-down story. Reverse martini glass = explore first, author findings after. — [IDL paper page](https://idl.uw.edu/papers/narrative), [EU data viz guide: martini glass](https://data.europa.eu/apps/data-visualisation-guide/martini-glass-story-structure), [MSR-TR-2016-14](https://microsoft.com/en-us/research/wp-content/uploads/2016/04/MSR-TR-2016-14-Storytelling-Techniques.pdf)
- Chrome guidance for drill-down UIs: push a history entry per level (pushState/popstate) so deep links and Back work; swipe is not discoverable, so give an explicit control. General pattern, not story-specific. — [Chrome: stack drill down](https://developer.chrome.com/docs/modern-web-guidance/guides/ui-components/stack-drill-down)

### Inferences
- For the mine deck, the five steps map to Segel & Heer's drill-down/interactive-slideshow: a fixed order of five stored camera states, with free exploration at each stop. Martini glass fits the end: guided stem 1-5, then open sandbox.
- Per-step stored state should include camera + layer set + selected object + filters, and be applied idempotently (same result entering from either direction), per Mapbox re-entry caveat.
- A click "Next/Back" model (ArcGIS Slideshow) fits a work tool better than scroll-hijacking, because steps need user input (upload data) that scroll cannot gate. Scrollytelling suits read-only explainers. (Judgement, not sourced.)
- A "return to step view" button equals ArcGIS's initial-view map action; make it persistent.

### Gaps
- No source read on Scrollama deep-link/hash syncing or on back-button breakage in scroll stories.
- NYT, Reuters, Washington Post 3-D graphics and The Pudding not researched (no sourced findings).
- Cesium Stories and Google Earth current camera-binding details not verified.
- Esri blog pages blocked (403); tour-option details are from search snippets.

## 2. Workflow on a canvas: wizards, tours, coach marks

### Takeaway
NN/g: overlays and tour chains are skipped or resented; explain one interaction at a time, in context. Wizards suit infrequent, unfamiliar tasks, and hurt experts and interdependent steps, so give a fast alternative and always let users see all steps.

### Cited Findings
- NN/g on instructional overlays (Aurora Harley, 16 Feb 2014, mobile-focused): users cannot read an overlay and use the app at once; chains of tips raise dismissal; wordy text-only tips are skipped; overlays that look like the real UI get tapped by mistake. Advice: one interaction at a time, shown when relevant; only primary tasks or unusual interactions; visuals with ultra-short text; make overlays visually distinct from the UI. — [NN/g: mobile instructional overlay](https://www.nngroup.com/articles/mobile-instructional-overlay/)
- NN/g on wizards: good for infrequent/unfamiliar tasks; poor for repeat use and experts (offer a faster alternative); problems: click cost, hard to carry info across steps, lost work on quit, modal wizards block the rest of the app. Recommends a progress indicator listing all steps with the current one highlighted, short descriptive labels, Back/Next labelled with the step name, save-and-resume, help beside not over the wizard. NN/g warns against tab-style jump-to-any-step in a true wizard; if any order works, a wizard may be the wrong pattern. — [NN/g: wizards](https://www.nngroup.com/articles/wizards/)
- NN/g on progressive disclosure: initial screen signals importance; two levels is the practical maximum; strong information scent on the "more" control; staged (wizard-like) disclosure fails when users must go back and forth between interdependent steps. — [NN/g: progressive disclosure](https://www.nngroup.com/articles/progressive-disclosure/)
- Stepper vs checklist: ordered stages = stepper; flexible-order tasks = checklist. Linear steppers disable steps more than one ahead; ServiceNow says make a purely linear stepper read-only; completed steps should stay clickable to edit. — [SaaSFrame stepper patterns](https://www.saasframe.io/patterns/stepper), [ServiceNow now-stepper](https://horizon.servicenow.com/components/now-stepper), [Stepperize docs](https://docsearch.algolia.com/mcp/docs/repo/damianricobelli/stepperize), [Inspoai](https://www.inspoai.io/blogs/stepper-ui-design)
- Games shy from forced guidance: reviewers advise turning off floating markers and keeping a compass; some titles make the HUD and waypoints toggleable. — [PC Gamer: Avowed settings](https://pcgamer.com/games/rpg/you-know-the-drill-avoweds-default-waypoint-and-ui-settings-are-way-too-handholdy-so-you-should-change-them-asap), [TechRadar: Warlock](https://www.techradar.com/gaming/were-trying-to-go-easy-on-the-hand-holding-invoke-says-warlock-dungeons-and-dragons-hud-and-waypoint-guidance-will-be-minimal-and-can-even-be-toggled-on-and-off-so-as-not-to-overwhelm-players-and-encourage-exploration)

### Inferences
- The five steps are interdependent (data in step 2 changes steps 3-5), so a strict wizard is the wrong pattern. Use a stepper rail that is a map, not a gate: all steps visible, any unblocked step reachable, Next/Back named after the step ("Next: What is in the ground").
- Skip the modal coach-mark tour. Replace with a single first-visit line in the step panel and contextual one-line hints at the moment of need.
- Offer an expert path (jump to any unblocked step, collapse the guide panel), per NN/g wizard advice.

### Gaps
- No sourced findings on Figma/Miro/tldraw canvases, CAD/BIM step workflows, Shepherd or Intro.js.
- NN/g overlay article is 2014 and mobile; applicability to desktop spatial tools is inferred.

## 3. Focus+context and semantic zoom; keeping orientation

### Takeaway
Shneiderman's mantra (overview first, zoom and filter, then details on demand) is the baseline; his taxonomy adds "relate", "history" and "extract", which map directly onto step breadcrumbs, undo/back and exporting results.

### Cited Findings
- Shneiderman 1996 "The Eyes Have It": mantra is "a starting point"; seven tasks: overview, zoom, filter, details-on-demand, relate, history, extract; seven data types incl. 1D/2D/3D, temporal, multi-dimensional, tree, network. — [UMD repository record](https://drum.lib.umd.edu/items/155a868e-fb83-4115-9899-9187ea8c0498), [PDF copy](https://webspace.science.uu.nl/~telea001/uploads/VACourse/Shneiderman96.pdf)
- Game UI orientation devices: minimap and top-of-screen compass show the "targeted" next objective; a straight-line arrow misleads when a wall blocks the way, so the waypoint should show a reachable route. — [Game Developer: quest UX](https://www.gamedeveloper.com/design/clearly-and-considerately-ux-designing-of-quest), [Unreal forum: HUD waypoint](https://forums.unrealengine.com/t/best-practice-for-a-smart-hud-waypoint-system/109051)

### Inferences
- Suggested mapping (my proposal): country/SEA → tenement → drill-hole/line → block → pit/plant as zoom bands; each journey step owns a default band, and details change with band (semantic zoom) while the step rail stays fixed.
- Orientation kit: persistent step rail (where in the journey), breadcrumb (where in space), compass/north arrow, and an inset overview with the camera footprint.
- A "Fit this step" button (like ArcGIS's initial-view reset) returns the camera.

### Gaps
- Furnas fisheye and semantic-zoom papers not fetched; no sourced examples of country→block zoom in mining tools.
- Shneiderman PDF not read in full; only metadata and task list confirmed.

## 4. Progressive disclosure: answer first, evidence on demand

### Takeaway
Show the answer and its confidence on screen; put "how we know" behind one clearly labelled control, one level deep.

### Cited Findings
- NN/g: put frequently needed content on the first screen; make the path to more obvious with strong information scent; limit entry points; two disclosure levels max. — [NN/g: progressive disclosure](https://www.nngroup.com/articles/progressive-disclosure/)
- NN/g overlay research: short text, one idea at a time; users scan rather than read. — [NN/g overlays](https://www.nngroup.com/articles/mobile-instructional-overlay/)
- ArcGIS sidecar: Slideshow layout suits smaller amounts of narrative text. — [ArcGIS help](https://earthquake.usgs.gov/arcgis/help/en/storymaps/author-and-share/add-sidecars.htm)

### Inferences
- Per step: one headline answer + one confidence cue + one "How we know" drawer (level 2). No third level; link out to a data table or report instead.
- Text budget per step (my suggestion, not sourced): a headline, up to about three short lines, and the next action.

### Gaps
- Material Design disclosure guidance not fetched; no sourced word-count limits for on-canvas text.

## 5. Step state: blocked, waiting for data, lighting up

### Takeaway
Use a stepper for ordered stages and checklist behaviour for flexible tasks; a disabled step needs a stated reason and a link to the missing prerequisite. Game trackers separate "blocked" from "hidden" and show why.

### Cited Findings
- Disabled step conventions: disabled steps cannot be clicked, linear mode blocks skipping; disable only when there is a real reason; assistive tech should skip disabled step buttons. — [Telerik Blazor stepper](https://www.telerik.com/blazor-ui/documentation/components/stepper/steps/state), [Cegid](https://composedesign.ila.cegid.com/development/components/stepper/), [freeCodeCamp form stepper](https://design.freecodecamp.org/components/form-stepper.md)
- Quest-log design: inactive quests can be hidden unless showing them motivates unlocking; "blocked" is its own state and its treatment depends on the cause (item, level, location, other quest), so show the reason rather than a generic padlock. — [Game Developer: quest UX](https://www.gamedeveloper.com/design/clearly-and-considerately-ux-designing-of-quest) (via search summary)
- Players must be able to look up "what do I do next"; objectives are hard to remember (Hotel Dusk offers no recap). Older games remind the player (Zelda owl). — [Game Accessibility Guidelines](https://gameaccessibilityguidelines.com/?p=2321), [TV Tropes: Where Was I Going Again](https://tvtropes.org/pmwiki/pmwiki.php/Main/WhereWasIGoingAgain)
- A tracker mode that updates only on change was recommended over always-moving markers. — [PC Gamer: Veilguard wayfinding](https://www.pcgamer.com/games/dragon-age/before-you-play-dragon-age-the-veilguard-you-really-should-change-the-annoying-wayfinding-settings)

### Inferences
- Step states for the deck (proposal): done, current, ready, waiting-on-you (with the exact missing input), and preview (shown with sample/demo data and a label). A step 2 "waiting on you: upload soil samples" should still let steps 3-5 open in preview with baseline or public data, so the journey never dead-ends.
- "Lights up" = when data arrives, run checks, then change the step state and offer the next action, and animate once, not continuously.
- Tax software and onboarding-checklist examples (TurboTax etc.) were not sourced; treat as unverified.

### Gaps
- No primary sources on tax software step trackers or onboarding checklist completion effects.

## 6. URL and state: each step as a URL

### Takeaway
Treat step plus camera plus selection as route state; use history entries so Back and reload work. Evidence found is general, not map-specific.

### Cited Findings
- Chrome: add a history entry per drill-down level with pushState and handle popstate, so deep links open the right view. — [Chrome: stack drill down](https://developer.chrome.com/docs/modern-web-guidance/guides/ui-components/stack-drill-down)
- Mapbox template exposes no hash/deep-link handling (README); ArcGIS StoryMaps generates per-heading links; MapLibre storymap template offers per-chapter bookmark links and "return to top". — [Mapbox README](https://github.com/mapbox/storytelling), [Esri: heading links](https://www.esri.com/arcgis-blog/products/arcgis-storymaps/constituent-engagement/storymaps-heading-links), [digidem/maplibre-storymap](https://www.github.com/digidem/maplibre-storymap)

### Inferences
- Proposal: path = `/project/:id/step/:n`; query/hash holds camera (lon,lat,zoom,pitch,bearing), selected object id and layer set; push history on step change, replace on camera drift (debounced) so Back does not step through every pan.
- On load, if the URL camera differs from the step default, honour the URL (it is a shared view) and show "Back to step view".
- Share links must carry step and selection but not private uploaded data; check access on open.

### Gaps
- No source found on debouncing camera state into URLs, or on Scrollama hash sync; the pushState/replaceState split is my design judgement.
