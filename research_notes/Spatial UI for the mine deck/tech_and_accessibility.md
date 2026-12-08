# Technical and accessibility approach for a full-screen spatial web UI (axum + maud + one hand-written WebGL renderer, no build step)

Research date: 2026-12-08. About 20 tool calls. Several fetches returned partial pages; items I could not source are in Gaps. No claims about Cesium, Google Maps or Apple Maps accessibility are made, because I found no sources.

## 1. Architecture: persistent canvas, HTML overlay panels, fragment swaps, URL/history, library choice

### Takeaway
The canvas should live outside any swapped region, and fragments should swap only into overlay panels. htmx `hx-preserve` and Turbo `data-turbo-permanent` exist for keeping a stateful element across swaps, but both need a stable `id`. htmx's history snapshot can restore a panel on Back, and an optional View Transition gives a cross-fade. No source compares deck.gl, three.js or MapLibre against a hand-written renderer for this use case.

### Cited Findings
- htmx `hx-preserve` keeps an element unchanged when an ancestor is replaced, matched by `id`. The element is not inherited, and htmx warns iframes and some videos cannot be preserved properly. It can also move the element when partial or out-of-band responses are swapped. Avoid `hx-swap="none"` on requests whose response may include a preserved element. — [htmx hx-preserve](https://htmx.org/attributes/hx-preserve/)
- Turbo Drive matches `data-turbo-permanent` elements by `id` before each render and moves them from the old page into the new one, keeping their data and event listeners. — [Turbo handbook](https://turbo.hotwired.dev/handbook/building)
- htmx essay on scripting: keep a widget's complex client-side model isolated from the DOM, treat non-hypermedia widgets as "islands", and connect them to htmx through custom events and `hx-trigger`. Client state is fine when it need not sync with the server. — [Hypermedia-friendly scripting](https://htmx.org/essays/hypermedia-friendly-scripting/)
- `hx-boost` turns anchors and forms into AJAX requests (default target `body`) and degrades gracefully without JavaScript. — [htmx docs](https://htmx.org/docs/)
- `hx-push-url` adds a history entry. htmx snapshots the DOM before the request and restores it on Back. A pushed URL must return a full page when loaded directly. On a cache miss htmx re-requests the URL with `HX-History-Restore-Request: true`. Setting `htmx.config.historyRestoreAsHxRequest` to false lets the server tell partial from full requests by the `HX-Request` header. Default `historyCacheSize` is 10. — [htmx docs](https://htmx.org/docs/)
- `hx-history-elt` narrows the snapshot from `body` to one element, and that element must exist on every page. `hx-history="false"` keeps a page out of the cache. — [htmx docs](https://htmx.org/docs/)
- htmx `hx-swap="... transition:true"` enables the View Transitions API per swap, falls back to a normal swap where unsupported, and `htmx:beforeTransition` can cancel it. — [htmx docs](https://htmx.org/docs/)
- View Transitions: `document.startViewTransition()` starts a same-document (SPA) transition and returns a `ViewTransition`. — [MDN](https://developer.mozilla.org/en-US/docs/Web/API/View_Transition_API)
- Same-document support starts at Chrome 111. For newer sub-features the Chrome page shows Firefox 144 and Safari 18.x badges. It does not state basic same-document support for Safari or Firefox. — [Chrome for Developers](https://developer.chrome.com/docs/web-platform/view-transitions/same-document)
- View Transition caveats: the page is frozen while the update callback's promise is pending, so fetch first and call `startViewTransition()` after. Only one transition runs at a time. Duplicate `view-transition-name` values make it skip. Treat it as an enhancement, since a failed transition should not put the app in an error state. — [Chrome for Developers](https://developer.chrome.com/docs/web-platform/view-transitions/same-document)
- deck.gl: basic layers hold about 60 FPS to roughly 1M items on a 2015 dual-GPU MacBook Pro, falling to 10-20 FPS near 10M. Changing `data` regenerates all GPU buffers. About 99% of buffer-update CPU time goes to accessor calls. Typed arrays bypass this. Toggle `visible` rather than adding and removing layers. Close to 100 layers gave no layer-count problem, but it is not designed for thousands. — [deck.gl performance](https://deck.gl/docs/developer-guide/performance)
- MapLibre GL JS: a third-party aggregator lists v5.24.0 at about 1008 KB minified (not gzipped, approximate). v6 ships as ES modules only. — [depscope listing via search](https://mcp.depscope.dev/pkg/npm/maplibre-gl); [MapLibre v5 to v6 guide](https://maplibre.org/maplibre-gl-js/docs/guides/v5-to-v6-migration-guide/)
- Mapbox GL JS v3.32 core bundle is 394 KB gzip (327 KB brotli); a different library, so only a rough reference. — [Mapbox optimisation docs (search snippet)](https://docs.mapbox.com/mapbox-gl-js/guides/optimization/)

### Inferences
- Layout that follows from the sources: `<canvas id="scene">` and an `<aside id="panel">` as siblings under `<body>`. `hx-boost` or `hx-get` targets `#panel` only. The canvas is never inside a swap target, so `hx-preserve` is not needed. It is only a safety net if you boost whole-`body` navigation. Whole-body swap plus `hx-preserve` on a `<canvas>` is not documented anywhere I found; test it before relying on it.
- Use `hx-push-url` for each journey step, plus a full-page route per URL (maud renders the shell and the panel). On `htmx:historyRestore` or `popstate`, a small JS handler should read the URL or a `data-step` attribute and set camera and scene state, because the htmx snapshot restores only DOM, not WebGL state. Set `hx-history="false"` on panels or use `hx-history-elt` on the panel so the canvas is not snapshotted. This is my design, not a documented pattern.
- Camera state in the URL (hash or query) gives shareable views. No source retrieved covers this for these tools.
- Do not fire a View Transition on the canvas; apply it to the panel only, guarded by `prefers-reduced-motion`. The fetch-before-transition rule means panel content should be fetched, then swapped inside `startViewTransition`.
- Keep the single small renderer. deck.gl and MapLibre need a bundler or a large prebuilt file (about 1 MB minified for MapLibre) and bring their own accessibility gaps. Only adopt them if you need vector-tile terrain, a tile pipeline or globe projection. The sources give no head-to-head evidence either way; this is a judgement based on the no-build constraint.

### Gaps
- No source found on how Felt or Kepler.gl keep their canvas alive across navigation (both are React SPAs; the persistence is by construction, not by a documented technique).
- No source on htmx plus MapLibre or Turbo plus MapLibre worked examples.
- No gzip size for MapLibre v5, deck.gl or three.js (only the unverified MapLibre figure above). Measure with `gzip -c` on the dist file.
- Safari and Firefox support status for basic same-document View Transitions not confirmed from a primary page (MDN compat tables did not load).
- Terrain-tile handling in a hand-written renderer was not researched.

## 2. Performance: budgets, instancing, LOD, picking, render-on-demand, DPR, battery

### Takeaway
Batch aggressively (instancing), pick with an ID buffer read asynchronously or a 1-pixel render, size the canvas by device pixels with a cap, and render only on demand. Published mobile draw-call budgets vary widely (100-500) and none is authoritative.

### Cited Findings
- MDN: batch draws ("1000 sprites in a single drawArrays/drawElements call"), use texture atlases to avoid batch splits, and use degenerate triangles to join strips. — [MDN WebGL best practices](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices)
- MDN: `getError()`, `get*Parameter()`, `checkFramebufferStatus()`, `getBufferSubData()` and synchronous `readPixels()` can force a GPU round trip. Read into a pixel-pack buffer and poll a fence (`fenceSync` + `flush` + async wait) instead. — [MDN WebGL best practices](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices)
- MDN: compile all shaders, then link all programs, then check status; use `KHR_parallel_shader_compile`. Check compile status only if linking fails. — [MDN WebGL best practices](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices)
- MDN: `canvas.width = width * devicePixelRatio` can cause moiré at non-integer ratios. Prefer a `ResizeObserver` with `box: "device-pixel-content-box"`, store the pending size and apply it before drawing (resizing clears the canvas, and observer callbacks run after rAF callbacks). Listen to `matchMedia` for DPR changes. `alpha:false` may help on some platforms. — [MDN WebGL best practices](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices)
- MDN: handle `webglcontextlost`, offering lower quality settings. The page lists `webglcontextrestored` but gives no restore example. — [MDN WebGL best practices](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices)
- MDN's page says nothing about instancing, `antialias` or `preserveDrawingBuffer`; it lists `ANGLE_instanced_arrays` and `WEBGL_multi_draw` only as reference entries. — [MDN WebGL best practices](https://developer.mozilla.org/en-US/docs/Web/API/WebGL_API/WebGL_best_practices)
- ID-buffer picking: render objects with a flat shader that outputs a numeric ID into an offscreen framebuffer, with depth resolving overlaps, then `readPixels` at the mouse and decode (0 = nothing). A 1x1 framebuffer with a frustum narrowed to the pixel avoids rendering a full-size ID texture. — [WebGL Fundamentals: picking](https://webglfundamentals.org/webgl/lessons/webgl-picking.html)
- deck.gl picking uses the same offscreen technique, with limits of 16M items per layer and 256 pickable layers, and a small cost. Keep `pickable` false on non-interactive layers. — [deck.gl performance](https://deck.gl/docs/developer-guide/performance)
- deck.gl: high-DPI means about 4x pixels, and `useDevicePixels` is on by default; turn it off if not needed. Overdraw dominates: a 5 px-radius point covers about 100 pixels. Mobile devices render well but are more sensitive to memory pressure. — [deck.gl performance](https://deck.gl/docs/developer-guide/performance)
- Draw-call budgets: PlayCanvas suggests about 100-200 for low-end mobile; Amazon's Vega docs advise fewer than 500 per frame under OpenGL ES; a third-party guide cites 200-500 (unverified). — [PlayCanvas](https://developer.playcanvas.com/user-manual/optimization/guidelines/); [Amazon Vega](https://developer.amazon.com/docs/vega/0.24/webview-webgl-best-practices.html)
- A Firefox bug report states per-draw CPU overhead is higher in WebGL than native, so batching and instancing matter more. It is a closed bug, not guidance. — [Mozilla bug 1286265](https://bugzilla.mozilla.org/show_bug.cgi?id=1286265)
- A three.js forum post reports switching repeated props to `InstancedMesh` cut draw calls to single digits (anecdote). — [three.js forum](https://discourse.threejs.org/t/cutting-webgl-draw-calls-with-instancedmesh-and-explicit-geometry-disposal/97954)

### Inferences
- Drillhole intervals map well to one instanced cylinder or tube (or box) mesh with per-instance start, end, radius and attribute value. Blocks map to one instanced box with per-instance position, size and value. That gives a handful of draw calls regardless of count. Instancing in WebGL2 is core; WebGL1 needs `ANGLE_instanced_arrays`. This follows from the instancing sources but is my application of them.
- Practical targets (my synthesis, not a source): under 100 draw calls, a few hundred thousand triangles on phones, DPR cap at 2 (1.5 on low-end), render on demand (dirty flag set by camera, data or selection change; rAF only while animating), and an idle loop that stops. No source retrieved gives a triangle budget or battery figures.
- For picking, use the ID buffer at reduced resolution or the 1x1 technique on pointer move (throttled to one pick per frame) and pixel-pack buffer plus fence for any non-click readback. A synchronous `readPixels` on click is acceptable (one stall per user click).
- LOD: no source retrieved. Reasonable approach is level-of-detail by distance (lower radial segments, merge distant drillhole intervals to a line), but treat as unsourced.

### Gaps
- No authoritative source for a triangle budget or draw-call budget on mid-range phones in 2026; the figures above are vendor docs for other platforms.
- No source on render-on-demand pattern specifics, battery impact, or `antialias`/`preserveDrawingBuffer` cost.
- No source on LOD strategies for drillhole or block-model data in WebGL.
- No benchmarks specific to mid-range phones in late 2026.

## 3. Text and labels in 3-D

### Takeaway
HTML labels are accessible and crisp but get slow at high counts and cannot be depth-occluded by the scene. SDF text scales better but needs its own collision pass. A hybrid fits: a small, decluttered, priority-ranked set of HTML labels (also useful for screen readers), and no per-sample text.

### Cited Findings
- A three.js forum user reported Chrome frame rates under 5 fps with a few dozen HTML labels over a canvas, while Firefox held up (anecdote, one framework wrapper). — [three.js forum](https://discourse.threejs.org/t/many-html-elements-from-three-js-fiber-drei-causes-low-framerate-in-chrome/28540)
- Autodesk's Forge Viewer write-up attributes slow DOM labels to overdraw of the DOM layer over WebGL and says 3D-rendered text can be occluded by geometry while HTML cannot. — [Autodesk APS blog](https://aps.autodesk.com/blog/how-do-you-add-labels-forge-viewer)
- CSS and WebGL do not share a depth buffer, so an HTML label cannot tell whether it is behind a 3D object. — [three.js forum](https://discourse.threejs.org/t/how-to-implement-text-labels-for-a-viewer-application/7397)
- three.js manual describes aligning HTML elements to 3D by projecting a 3D position to screen space each frame. — [three.js manual](https://threejs.org/manual/en/align-html-elements-to-3d)
- Mapbox collision detection treats labels as non-overlapping and ranks by priority so lower-priority labels drop first. — [Mapbox GL native wiki](https://github.com/mapbox/mapbox-gl-native/wiki/Collision-Detection)
- A 50k-label discussion suggests drawing sub-pixel labels as points. — [three.js forum](https://discourse.threejs.org/t/adding-text-in-three-js/64992)
- GOV.UK-aligned Scottish Government map guidance: use direct text labels, sentence case, large enough fonts, sufficient label contrast against the basemap. — [Scottish Gov Design System](https://designsystem.gov.scot/guidance/maps/building-accessible-maps)

### Inferences
- Declutter recipe (my synthesis of the Mapbox approach): project candidate anchors to screen, sort by priority (selected, then hovered, then high grade, then rest), place greedily using axis-aligned rectangles on a coarse grid, hide on collision, cap at about 20-40 labels, and update only when the camera settles or on a throttled interval. Positions written via `transform: translate3d` on absolutely positioned elements avoid layout.
- HTML labels fit the "fewer than ~50 labels" case, which a decluttered mine view normally satisfies. Check the 5 fps anecdote against your own measurements before accepting it.

### Gaps
- No benchmark comparing HTML and SDF labels with real numbers.
- No source on SDF text implementation details for a no-build hand-written renderer (atlas generation, msdfgen, tiny-sdf). Not researched.

## 4. Accessibility: WCAG 2.2 for canvas, keyboard camera, parallel data view, live regions, reduced motion, colour

### Takeaway
A canvas is opaque to assistive technology and has no built-in keyboard support, so the accessible product is a parallel DOM: a real table or list of the same objects, a keyboard route to every camera and selection action, a live-region announcer, and button alternatives to dragging. Every point in the brief maps to a WCAG 2.2 SC with a Understanding document. Esri is the only major vendor I found documenting map keyboard accessibility.

### Cited Findings
- 2.5.7 Dragging Movements (AA): any dragging function must also work with a single pointer without dragging. Browser scrolling is excluded unless the page suppresses or reimplements it. The page's map example: if users can drag the map, provide up, down, left and right buttons. — [WCAG 2.2 Understanding 2.5.7](https://www.w3.org/WAI/WCAG22/Understanding/dragging-movements.html)
- 2.1.1 Keyboard: all functionality operable via keyboard with no specific timing. Exempt only path-dependent input (freehand drawing). Resizing, straight lines and dragging an object to a location are not exempt. — [WCAG 2.2 Understanding 2.1.1](https://www.w3.org/WAI/WCAG22/Understanding/keyboard.html)
- 1.4.11 Non-text Contrast (AA): UI components, states, focus indicators and meaningful graphic parts need at least 3:1 against adjacent colours (not rounded). Heat-map gradients are an "essential" presentation; chart slices or lines need 3:1 unless labelled with text. The page does not address maps directly. Hue-only distinctions risk failing 1.4.1. — [WCAG 2.2 Understanding 1.4.11](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html)
- 2.3.3 Animation from Interactions (AAA): non-essential motion animation triggered by interaction must be disableable. Sufficient techniques: C39 (CSS `prefers-reduced-motion`), SCR40 (JavaScript use of the query), or a user setting. Parallax and extra effects added to scrolling count. — [WCAG 2.2 Understanding 2.3.3](https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html)
- Chrome's View Transition guide: `skipTransition()` skips only the animation, and the DOM update still runs. It cautions that reduced motion does not always mean no motion, and a subtle animation that shows relationships may be better. — [Chrome for Developers](https://developer.chrome.com/docs/web-platform/view-transitions/same-document)
- Three.js forum accessibility thread proposals: a parallel semantic DOM hidden with a visually-hidden technique (not `display:none`); landmarks (nav and main); all controls keyboard-operable with visible instructions; a "warp mode" to jump to sections; touch alternatives like a virtual joystick; a `role="alert"` announcer for route changes; support 200% text zoom and 320 px reflow; test with NVDA. Forum thread, not a standard. — [three.js forum](https://discourse.threejs.org/t/accessibility-for-3d-websites/87092.md)
- Search summary of canvas accessibility sources: content drawn on canvas is invisible to assistive tech, a data table inside `<canvas>` fallback is read as one undifferentiated string, so link to a separate real table. Mixed-quality sources (blogs, old mailing lists). — [Quorum accessible WebGL tutorial](https://quorumlanguage.com/tutorials/accessibility/accessibleGraphicsWebGL.html); [W3C canvas use cases wiki](https://www.w3.org/WAI/PF/HTML/wiki/Canvas_Accessibility_Use_Cases)
- GOV.UK Publishing guidance for charts: leave image alt text blank and add a description below, a table of the raw data, or a link to accessible raw data. Tables need one header row, a descriptive header per column, one item per cell, and "no data" instead of empty cells. — [GOV.UK publishing guidance](https://guidance.publishing.service.gov.uk/writing-to-gov-uk-standards/create-accessible-content/make-content-accessible)
- Defra Digital: all essential geographic information must be available in a non-visual format such as text or a list. GOV.UK Design System brand guidance: every map should include a text description. — [Defra data visualisation](https://digital.defra.gov.uk/design/data-visualisation); [GOV.UK brand maps](https://brand.design-system.service.gov.uk/data/maps)
- Scottish Government Design System: make the map operable by mouse and keyboard, use visible focus, provide pan and zoom controls and alternative ways to complete tasks, avoid vibrant basemaps and greyscale, offer high contrast, test with users. — [Scottish Gov Design System](https://designsystem.gov.scot/guidance/maps/building-accessible-maps)
- Esri: ArcGIS Maps SDK for JavaScript 5.2 added keyboard exploration of map features (Shift + arrow keys, Enter, Space) when the Map, Scene or Link Chart has focus and the popup is enabled. An Esri community idea asking for keyboard movement between features was still open at snapshot. Esri dashboards use two levels: Tab between panels, Enter to move focus inside. — [Esri doc/blog via search results](https://www.esri.com/arcgis-blog/products/js-api-arcgis/developers/navigate-maps-your-way-new-keyboard-accessibility-features) (direct fetch returned 403; detail comes from the search snippet only); [Esri community thread](https://community.esri.com/t5/arcgis-javascript-maps-sdk-ideas/accessibility-keyboard-navigation-to-navigate/idi-p/1670218)
- 2025 arXiv paper on browser-based 3D surface and point data for blind and low-vision users: co-design with two blind researchers and one sighted researcher found synchronised audio (sonification), text and visual feedback plus keyboard and gamepad navigation helped structure discovery and orientation. It slices 3D data into planar 2D slices with tri-axis navigation. Small co-design sample. — [Explore, Listen, Inspect (arXiv 2508.08554)](https://arxiv.org/html/2508.08554v1)
- MIT Umwelt and screen-reader chart work: text descriptions at several levels of detail, drill down with a few keystrokes. — [MIT News](https://news.mit.edu/2022/data-visualization-accessible-blind-0602); [Umwelt paper](https://vis.mit.edu/pubs/umwelt.pdf)

### Inferences
- Mapping the brief's SCs onto the design:
  - 1.1.1: `role="img"` with `aria-label` or `aria-labelledby` plus `aria-describedby` on the canvas pointing to a short scene description, and a real table of the same objects linked next to it. Do not rely on `<canvas>` fallback content.
  - 2.1.1 and 2.4.7: make the canvas focusable (`tabindex="0"`) with a visible focus ring. Suggested keys: arrows to orbit or pan, `+`/`-` to zoom, `Home` to reset, Tab to move into the list of objects. Esri's pattern (Shift+arrows to step through features, Enter/Space to open) is a precedent. Draw the selected object with a canvas-side highlight that meets 3:1.
  - 2.5.7: visible on-screen buttons for pan, orbit, zoom, plus click-to-select; no function should need drag only.
  - 2.3.3 (AAA, so optional but cheap): check `matchMedia('(prefers-reduced-motion: reduce)')` and replace camera flights with a jump cut (or a very short fade); listen for `change`. Camera fly-to is the animation at risk; also consider a manual toggle in the UI.
  - 1.4.11: every data-bearing mark (hole interval colours, block fills, selection outline) needs 3:1 against neighbours or a text/table equivalent; the parallel table can serve as the equivalent, as the chart guidance suggests.
- Parallel data view: render a `<table>` (or list) from the same JSON the renderer uses, from maud on the server. Selecting a row selects the object in 3D, and selecting in 3D focuses the row, so one scene-state object drives both. Put it in the panel (not visually hidden) so sighted keyboard users benefit too. Visually hidden is only for descriptive text.
- Live region: one polite `aria-live` (`role="status"`) element for selection and camera-state announcements ("Hole DH-12 selected, 3 intervals"), and a separate `role="alert"` only for errors. Announce step changes after the panel swap; set focus to the panel heading after navigation (htmx boost does not do this for you). I found no authoritative source on htmx focus management; this is general practice.
- Palettes: use viridis or cividis for sequential data, and encode category with shape or pattern plus a legend in the table, never colour alone (SC 1.4.1). I did not retrieve a source for viridis or cividis; cite the original matplotlib or Nuñez et al. papers if the report needs one.
- Esri is the only vendor documentation found; Google Maps, Cesium and Apple Maps are unsourced here.

### Gaps
- No Cesium, Google Maps Platform or Apple Maps accessibility documentation found (searches returned unrelated material).
- No source retrieved for viridis or cividis colour-vision properties.
- 2.4.7 Focus Visible and 1.1.1 Understanding pages not fetched; the SC statements above for these two come from the brief, not a retrieved page.
- ARIA live region best practice (politeness, rate limiting) not sourced.
- No peer-reviewed paper specifically on keyboard exploration of a 3D geoscience scene; the arXiv 2025 paper is the closest and is small-sample.
- Esri's 5.2 keyboard details come from a search snippet because the blog fetch returned 403.

## 5. Testing a canvas UI without heavy tooling

### Takeaway
Test the scene state object and the DOM, not pixels, and keep a few cropped canvas screenshots in one fixed environment as a smoke check. Headless WebGL needs a software GL flag, and sources disagree on which.

### Cited Findings
- Capture only the canvas via an element screenshot, not a full-page screenshot. Wait for an app-owned ready signal and check that a WebGL context exists and the canvas has a non-zero pixel (via `readPixels`) to catch blank output. — [Playwright WebGL screenshot guide](https://freedom251.com/how-to-screenshot-a-webgl-page-in-playwright/) (secondary blog)
- Playwright `toHaveScreenshot()` baselines need a consistent environment (same Playwright and browser versions, OS image, headless mode). — same secondary source and [createit](https://www.createit.com/?p=3319)
- Headless Chromium software-WebGL flags: sources cite `--use-gl=angle --use-angle=swiftshader-webgl` (one says `--enable-unsafe-swiftshader` is also needed); one source says `--use-angle=gl` moves rendering to Mesa llvmpipe and cut a 3D page capture from about 24 s to about 6 s but needs a GL surface; `--disable-gpu` forces SwiftShader. Chromium developers warn against passing `--use-gl=swiftshader-webgl` directly. — [Microlink: WebGL without a GPU](https://microlink.io/blog/webgl-without-a-gpu); [Chromium SwiftShader doc](https://chromium.googlesource.com/chromium/src/+/da170c2267b2201954efe1c8fa5d2d89ab09f7bf/docs/gpu/swiftshader.md)
- three.js forum advises testing with Chrome's accessibility view and a real screen reader such as NVDA. — [three.js forum](https://discourse.threejs.org/t/accessibility-for-3d-websites/87092.md)

### Inferences
- Minimal harness: expose `window.__scene = { camera, selection, step, visibleIds }` (or a `data-*` attributes on the canvas) and a `ready` flag. Playwright asserts on it after keyboard actions ("press ArrowRight, camera azimuth changed", "Tab to table row 3, selection is DH-12"). This tests the keyboard and accessibility contract without pixels.
- Use the ID-buffer to test picking in code: call `pick(x, y)` and assert the returned ID, avoiding screenshots.
- Accessibility checks: Playwright's accessibility snapshot (`browser_snapshot` style) for the parallel DOM, and the `prefers-reduced-motion` emulation to assert no camera animation. Both are Playwright features I know of but did not retrieve a source for here.
- Screenshot diffs: keep to 3-5 canvas-only baselines, fixed viewport, DPR 1, software GL, and a tolerance; regenerate on one CI image or locally only. The no-GitHub-CI memory note means this is a local run.

### Gaps
- No primary Playwright documentation fetched (only secondary blogs); no current (2026) confirmation of which headless GL flag works on macOS arm64.
- No source on Kepler.gl or Felt test approaches.
- No source for a lightweight screen-reader test automation.
