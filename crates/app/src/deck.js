// Mine Deck: step 1 on the spatial deck. All of Malaysia in 3-D, coloured by
// where the model (E5) ranks the ground for gold and greyed where it is
// unsure. The camera opens on the whole country, then flies to the test cell.
// Every number comes from /scene/country.json (coarse, the whole country) and
// /scene/corridor.json (fine, round the target); this file only draws them.
(function () {
  'use strict';
  // ---------- the Why drawer ----------
  // Wired first: it holds the full reason, so it must work without WebGL.
  var why = document.querySelector('.why'), drawer = document.getElementById('why');
  function openWhy(on) {
    drawer.hidden = !on; why.setAttribute('aria-expanded', String(on));
    document.body.classList.toggle('why-open', on);
    if (on) drawer.querySelector('.shut').focus(); else why.focus();
  }
  why.addEventListener('click', function () { openWhy(drawer.hidden); });
  drawer.querySelector('.shut').addEventListener('click', function () { openWhy(false); });
  document.addEventListener('keydown', function (e) { if (e.key === 'Escape' && !drawer.hidden) openWhy(false); });

  // A lost GPU leaves a blank canvas; a reload draws it again, once, so a failing GPU cannot loop.
  document.addEventListener('webglcontextlost', function () {
    if (sessionStorage.getItem('deck-gl-reload')) return;
    sessionStorage.setItem('deck-gl-reload', '1'); location.reload();
  }, true);

  var S = window.MineStage, root = document.getElementById('scene');
  if (!S || !root) return;
  var hex = S.PAL.hex, mix = S.mix, clamp = S.m.clamp, lerp = S.m.lerp;
  // One scene unit is 10 m. Fine ground is the 2.8 km model cell split UP ways.
  var U = 0.1, UP = 4, EX = 3, FAR = 400000;
  var C = { low: hex('#2f2e2b'), mid: hex('#6e6a62'), core: hex('#c9c2b3'), rust: hex('#c7623a'), unsure: hex('#5e5a53'),
    sea: hex('#1b2023'), sure: hex('#c9c2b3'), doubt: hex('#4a4843'), line: hex('#e08a5f') };
  var reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  var params = new URLSearchParams(location.search);
  var state = window.__scene = { step: +document.body.dataset.step, lens: params.get('lens') === 'sure' ? 'sure' : 'chance', ready: false, camera: null, view: 'all', selection: null };
  document.body.dataset.lens = state.lens;

  var st = new S.Stage(root);
  if (!st.ok) { document.body.classList.add('nogl'); state.ready = true; return; }
  st.spinOn = false; st.maxDist = FAR;
  // The shed: a charcoal sky and soft, even light.
  st.sky = { zen: [0.03, 0.03, 0.028], hor: [0.05, 0.048, 0.045], gnd: [0.02, 0.02, 0.02], sunCol: [2.4, 2.3, 2.15] };
  st.exposure = 0.8; st.setSun(300, 38);

  // Colour of the ground for the chosen lens. Rank 0 is the best ground.
  function chance(rank) { return clamp(1 - Math.log10(Math.max(rank, 0.005) / 0.005) / 2, 0, 1); }
  function ramp(t) {
    return t < 0.45 ? mix(C.low, C.mid, t / 0.45) : t < 0.75 ? mix(C.mid, C.core, (t - 0.45) / 0.3) : mix(C.core, C.rust, (t - 0.75) / 0.25);
  }
  // The refits move most cells' rank by 8 to 28 points; grey scales across that span.
  // Sabah and Sarawak have no refits: the sure lens shows them as unsure, but the
  // chance lens shows their rank ungreyed, as the Discovery map does.
  var SD_LO = 0.08, SD_HI = 0.28;
  function colour(rank, sd, refit) {
    var u = clamp((sd - SD_LO) / (SD_HI - SD_LO), 0, 1);
    if (state.lens === 'sure') return mix(C.sure, C.doubt, u);
    return mix(ramp(chance(rank)), C.unsure, u * 0.6 * refit);
  }

  // ---------- sampling one grid, in metres ----------
  // A 3 x 3 box blur, so the coast's 0.5 line runs along the shore, not along cell edges.
  function blur(a, nx, ny) {
    var o = new Float32Array(a.length);
    for (var j = 0; j < ny; j++) for (var i = 0; i < nx; i++) {
      var s = 0, n = 0;
      for (var b = -1; b <= 1; b++) for (var c = -1; c <= 1; c++) { var ii = i + c, jj = j + b; if (ii >= 0 && jj >= 0 && ii < nx && jj < ny) { s += a[jj * nx + ii]; n++; } }
      o[j * nx + i] = s / n;
    }
    return o;
  }
  function grid(d) {
    var g = d.grid;
    return { d: d, g: g, refit: d.sd.map(function (v, k) { return v === null && d.rank[k] !== null ? 0 : 1; }), mask: blur(d.rank.map(function (r) { return r === null ? 0 : 1; }), g.nx, g.ny), x1: g.x0 + g.nx * g.dx, y1: g.y0 + g.ny * g.dy, fx: function (x) { return (x - g.x0) / g.dx - 0.5; }, fy: function (y) { return (y - g.y0) / g.dy - 0.5; } };
  }
  function cell(G, arr, i, j, fill) { i = clamp(i, 0, G.g.nx - 1); j = clamp(j, 0, G.g.ny - 1); var v = arr[j * G.g.nx + i]; return v === null ? fill : v; }
  function linear(G, arr, x, y, fill) {
    var fx = G.fx(x), fy = G.fy(y), i = Math.floor(fx), j = Math.floor(fy), u = fx - i, v = fy - j;
    return lerp(lerp(cell(G, arr, i, j, fill), cell(G, arr, i + 1, j, fill), u), lerp(cell(G, arr, i, j + 1, fill), cell(G, arr, i + 1, j + 1, fill), u), v);
  }
  // Catmull-Rom across the cells, so 2.8 km steps read as hills, not terraces.
  function cubic(G, arr, x, y, fill) {
    var fx = G.fx(x), fy = G.fy(y), i = Math.floor(fx), j = Math.floor(fy), u = fx - i, v = fy - j;
    var cr = function (p0, p1, p2, p3, t) { return p1 + 0.5 * t * (p2 - p0 + t * (2 * p0 - 5 * p1 + 4 * p2 - p3 + t * (3 * (p1 - p2) + p3 - p0))); };
    var row = function (b) { return cr(cell(G, arr, i - 1, b, fill), cell(G, arr, i, b, fill), cell(G, arr, i + 1, b, fill), cell(G, arr, i + 2, b, fill), u); };
    return cr(row(j - 1), row(j), row(j + 1), row(j + 2), v);
  }
  // How much of a point is land, 0 to 1, interpolated so the coast runs smooth, not in cell steps.
  function land(G, x, y) { return linear(G, G.mask, x, y, 0); }

  var A, P, BL; // the whole country, the fine patch, the width of the blend between them
  // How much of the fine patch to use at a point: 1 inside, 0 outside, smooth across one coarse cell.
  function weight(x, y) {
    var e = 2 * P.g.dx, d = Math.min(x - P.g.x0 - e, P.x1 - e - x, y - P.g.y0 - e, P.y1 - e - y);
    return clamp(d / BL, 0, 1);
  }
  function both(fn, x, y) { var w = weight(x, y), a = w < 1 ? fn(A, x, y) : 0, b = w > 0 ? fn(P, x, y) : 0; return lerp(a, b, w); }
  // Ground height in scene units.
  function H(x, y) { return Math.max(both(function (G, x, y) { return cubic(G, G.d.elev, x, y, 0); }, x, y), 0) * U; }
  function groundColour(x, y) {
    var l = both(land, x, y);
    if (l < 0.35) return C.sea;
    var r = both(function (G, x, y) { return linear(G, G.d.rank, x, y, 1); }, x, y);
    var sd = both(function (G, x, y) { return linear(G, G.d.sd, x, y, SD_HI); }, x, y);
    var refit = both(function (G, x, y) { return linear(G, G.refit, x, y, 0); }, x, y);
    return mix(C.sea, colour(r, sd, refit), clamp((l - 0.35) / 0.3, 0, 1));
  }

  // Grid lines: the country's cell centres, with the patch's finer ones in its span.
  function axis(a0, ad, an, p0, pd, pn) {
    var lo = p0 + pd / 2, hi = p0 + (pn - 0.5) * pd, out = [];
    for (var k = 0; k < an; k++) { var v = a0 + (k + 0.5) * ad; if (v < lo || v > hi) out.push(v); }
    for (var q = 0; q <= (pn - 1) * UP; q++) out.push(lo + q * pd / UP);
    return out.sort(function (a, b) { return a - b; });
  }

  // One mesh for all of Malaysia, fine round the target: no seams to hide.
  function build() {
    var X = axis(A.g.x0, A.g.dx, A.g.nx, P.g.x0, P.g.dx, P.g.nx), Y = axis(A.g.y0, A.g.dy, A.g.ny, P.g.y0, P.g.dy, P.g.ny);
    var nx = X.length, ny = Y.length, Z = new Float32Array(nx * ny);
    var T = { p: new Float32Array(nx * ny * 3), n: new Float32Array(nx * ny * 3), c: new Float32Array(nx * ny * 3), e: new Float32Array(nx * ny), i: new Uint32Array((nx - 1) * (ny - 1) * 6) };
    for (var j = 0; j < ny; j++) for (var i = 0; i < nx; i++) Z[j * nx + i] = H(X[i], Y[j]);
    var z = function (i, j) { return Z[clamp(j, 0, ny - 1) * nx + clamp(i, 0, nx - 1)]; };
    for (j = 0; j < ny; j++) for (i = 0; i < nx; i++) {
      var k = j * nx + i, il = Math.max(i - 1, 0), ir = Math.min(i + 1, nx - 1), jd = Math.max(j - 1, 0), ju = Math.min(j + 1, ny - 1);
      // Shaded as if unexaggerated, like the rest of the renderer: lee slopes stay readable.
      var gx = (z(ir, j) - z(il, j)) / ((X[ir] - X[il]) * U), gy = (z(i, ju) - z(i, jd)) / ((Y[ju] - Y[jd]) * U);
      var nl = Math.hypot(gx, gy, 1), col = groundColour(X[i], Y[j]);
      T.p[3 * k] = X[i] * U; T.p[3 * k + 1] = Y[j] * U; T.p[3 * k + 2] = Z[k];
      T.n[3 * k] = -gx / nl; T.n[3 * k + 1] = -gy / nl; T.n[3 * k + 2] = 1 / nl;
      T.c[3 * k] = col[0]; T.c[3 * k + 1] = col[1]; T.c[3 * k + 2] = col[2];
    }
    var q = 0;
    for (j = 0; j < ny - 1; j++) for (i = 0; i < nx - 1; i++) {
      var a = j * nx + i, b = a + 1, c = a + nx + 1, d = a + nx;
      T.i[q++] = a; T.i[q++] = b; T.i[q++] = c; T.i[q++] = a; T.i[q++] = c; T.i[q++] = d;
    }
    st.mesh('ground', T, null, { rough: 0.95, shadow: false });
    // Open sea round the grid, so its edge never shows against the sky.
    var F = S.T0(), m = 4e5;
    S.box(F, A.g.x0 * U - m, A.g.y0 * U - m, -6, A.x1 * U + m, A.y1 * U + m, -1, C.sea, 1);
    st.mesh('sea', F, null, { rough: 1, shadow: false });
  }

  function at(x, y, lift) { return [x * U, y * U, H(x, y) + (lift || 0)]; }
  function marks() {
    var t = A.d.target, near = null;
    // Every listed site as a dot; the target's nearest one named.
    A.d.sites.forEach(function (s) {
      st.label('', at(s.x, s.y, 4), 'dot');
      if (s.name === t.near) near = s;
    });
    if (near) st.label(near.name, at(near.x, near.y, 4), 'site');
    // A dashed line from that site to the target: the distance the answer quotes.
    if (near) {
      var L = { p: [], c: [] }, n = 60;
      for (var k = 0; k < n; k += 2) {
        var a = at(lerp(near.x, t.x, k / n), lerp(near.y, t.y, k / n), 40), b = at(lerp(near.x, t.x, (k + 1) / n), lerp(near.y, t.y, (k + 1) / n), 40);
        L.p.push(a[0], a[1], a[2], b[0], b[1], b[2]); L.c.push(C.line[0], C.line[1], C.line[2], C.line[0], C.line[1], C.line[2]);
      }
      st.mesh('reach', null, L, { lit: false, shadow: false });
    }
    // The test cell: a raised rust frame round the 2.8 km cell, lit from within.
    var h = t.half * U, w = 26, z1 = H(t.x, t.y) + 30, cx = t.x * U, cy = t.y * U, F = S.T0();
    S.box(F, cx - h - w, cy - h - w, 0, cx + h + w, cy - h, z1, C.rust, 0.6);
    S.box(F, cx - h - w, cy + h, 0, cx + h + w, cy + h + w, z1, C.rust, 0.6);
    S.box(F, cx - h - w, cy - h, 0, cx - h, cy + h, z1, C.rust, 0.6);
    S.box(F, cx + h, cy - h, 0, cx + h + w, cy + h, z1, C.rust, 0.6);
    st.mesh('target', F, null, { rough: 0.6, emis: 0.5, shadow: false });
    st.glow('target', { p: [cx, cy, z1 + 40], c: [0.78, 0.38, 0.23], s: [h * 2.4] }, { gain: 0.5 });
    st.label('Test here', at(t.x, t.y, 60), 'target');
  }

  // ---------- views ----------
  var views = {}, auto = true;
  function copy(v) { return JSON.parse(JSON.stringify(v)); }
  function setViews() {
    var lo = [A.g.x0 * U, A.g.y0 * U, 0], hi = [A.x1 * U, A.y1 * U, 300];
    st.frameBox(lo, hi, { yaw: 0, pitch: 1.0, zoom: 0.74, intro: false, target: [0, -(hi[1] - lo[1]) * 0.06, 0] });
    views.all = copy(st.goal);
    var t = A.d.target, o = st.origin, span = Math.max(P.x1 - P.g.x0, P.y1 - P.g.y0) * U;
    views.step = { yaw: -0.35, pitch: 0.72, dist: span * 0.95, target: [t.x * U - o[0], t.y * U - o[1], 0] };
  }
  function go(name, slow) {
    state.view = name; auto = name === 'step';
    st.goal = copy(views[name]); st.home = copy(views.step);
    st.introT = slow ? 0 : undefined;
  }

  var LEGEND = {
    chance: ['Bottom half', 'Best 1%'],
    sure: ['Refits disagree', 'Refits agree']
  };
  function setLens(lens, announce) {
    state.lens = lens; document.body.dataset.lens = lens;
    document.querySelectorAll('.lens button').forEach(function (b) { b.setAttribute('aria-pressed', String(b.dataset.lens === lens)); });
    document.getElementById('legend-lo').textContent = LEGEND[lens][0];
    document.getElementById('legend-hi').textContent = LEGEND[lens][1];
    var q = new URLSearchParams(location.search); if (lens === 'chance') q.delete('lens'); else q.set('lens', lens);
    history.replaceState(null, '', location.pathname + (q.toString() ? '?' + q : ''));
    if (A) build();
    if (announce) document.getElementById('live').textContent = 'Ground coloured by ' + (lens === 'sure' ? 'how sure the model is' : 'chance of gold') + '.';
  }
  document.querySelectorAll('.lens button').forEach(function (b) { b.addEventListener('click', function () { setLens(b.dataset.lens, true); }); });
  document.querySelectorAll('.cam button').forEach(function (b) {
    b.addEventListener('click', function () {
      st.touched = true;
      var c = b.dataset.cam;
      if (!A) return;
      if (c === 'fit') go('step', !reduce);
      else if (c === 'all') go('all', !reduce);
      else { st.introT = undefined; auto = false; st.goal.dist = clamp(st.goal.dist * (c === 'in' ? 0.8 : 1.25), 200, FAR); }
    });
  });

  // Until someone moves the view, keep the test cell in the open ground above the strip.
  root.addEventListener('pointerdown', function () { auto = false; });
  root.addEventListener('wheel', function () { auto = false; }, { passive: true });
  var strip = document.querySelector('.strip'), lens = document.querySelector('.lens');
  function keepClear() {
    if (!auto || !A || st.introT !== undefined) return false;
    // Judge from where the camera is, so only once it has caught up with where it is going.
    var c = st.cam, gg = st.goal;
    if (Math.abs(c.dist - gg.dist) > gg.dist * 0.01 || Math.hypot(c.target[0] - gg.target[0], c.target[1] - gg.target[1]) > gg.dist * 0.005) return false;
    var t = A.d.target, p = st.project(at(t.x, t.y));
    if (!p) return false;
    var right = drawer.hidden ? lens.getBoundingClientRect().left : drawer.getBoundingClientRect().left;
    var open = [right * 0.5, strip.getBoundingClientRect().top * 0.52];
    var dx = p[0] - open[0], dy = p[1] - open[1];
    if (Math.hypot(dx, dy) < 8) return false;
    var k = gg.dist / st.canvas.clientHeight * 0.25, R = [Math.cos(gg.yaw), Math.sin(gg.yaw)], F = [-Math.sin(gg.yaw), Math.cos(gg.yaw)];
    gg.target = [gg.target[0] + R[0] * dx * k - F[0] * dy * k, gg.target[1] + R[1] * dx * k - F[1] * dy * k, gg.target[2]];
    st.home = copy(gg); views.step = copy(gg);
    return true;
  }
  var draw = st.onframe;
  st.onframe = function (dt, t) {
    // Haze that scales with the view, so the far edge fades at every zoom.
    st.fog = 0.2 / Math.max(st.cam.dist, 1);
    state.camera = st.goal;
    var moved = keepClear();
    return (draw ? draw(dt, t) : false) || moved;
  };

  var json = function (u) { return fetch(u).then(function (r) { return r.json(); }); };
  Promise.all([json('/scene/country.json'), json('/scene/corridor.json')]).then(function (d) {
    A = grid(d[0]); P = grid(d[1]); BL = 1.5 * A.g.dx;
    st.ex = EX;
    setLens(state.lens, false);
    marks();
    setViews();
    if (reduce) { go('step', false); st.cam = copy(st.goal); }
    else {
      go('all', false); st.cam = copy(st.goal); auto = false;
      // The opening shot: hold on all of Malaysia, then fly to the test cell.
      setTimeout(function () { if (!st.touched) go('step', true); }, 1200);
    }
    state.ready = true;
  });
})();
