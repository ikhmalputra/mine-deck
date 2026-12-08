// Mine Deck: step 1 on the spatial deck. The Lipis corridor and its
// surroundings in 3-D, coloured by where the peninsula model (E5) ranks the
// ground for gold, greyed where its refits disagree. Every number comes from
// /scene/corridor.json; this file only draws it and keeps the controls.
(function () {
  'use strict';
  var S = window.MineStage, root = document.getElementById('scene');
  if (!S || !root) return;
  var hex = S.PAL.hex, mix = S.mix, clamp = S.m.clamp;
  // One scene unit is 10 m, so the 110 km corridor sits inside the camera's range.
  var U = 0.1, UP = 4; // upsampling of the 2.8 km model cells, for smooth ground
  var C = { low: hex('#2f2e2b'), mid: hex('#6e6a62'), core: hex('#c9c2b3'), rust: hex('#c7623a'), unsure: hex('#5e5a53'),
    sea: hex('#1f2a30'), sure: hex('#c9c2b3'), doubt: hex('#4a4843'), line: hex('#8a8478') };
  var reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  var params = new URLSearchParams(location.search);
  var state = window.__scene = { step: +document.body.dataset.step, lens: params.get('lens') === 'sure' ? 'sure' : 'chance', ready: false, camera: null, selection: null };
  document.body.dataset.lens = state.lens;

  var st = new S.Stage(root);
  if (!st.ok) { document.body.classList.add('nogl'); state.ready = true; return; }
  st.spinOn = false;
  // The shed: a charcoal sky and soft, even light.
  st.sky = { zen: [0.03, 0.03, 0.028], hor: [0.05, 0.048, 0.045], gnd: [0.02, 0.02, 0.02], sunCol: [2.4, 2.3, 2.15] };
  st.exposure = 0.8; st.setSun(300, 38);
  st.fog = 0.000012;

  // Colour of the ground for the chosen lens. Rank 0 is the best ground.
  function chance(rank) { return clamp(1 - Math.log10(Math.max(rank, 0.005) / 0.005) / 2, 0, 1); }
  function ramp(t) {
    return t < 0.45 ? mix(C.low, C.mid, t / 0.45) : t < 0.75 ? mix(C.mid, C.core, (t - 0.45) / 0.3) : mix(C.core, C.rust, (t - 0.75) / 0.25);
  }
  // The refits move most cells' rank by 8 to 28 points; grey scales across that span.
  var SD_LO = 0.08, SD_HI = 0.28, SD_FULL = SD_HI;
  function colour(rank, sd) {
    if (rank === null) return C.sea;
    var u = clamp(((sd === null ? SD_FULL : sd) - SD_LO) / (SD_HI - SD_LO), 0, 1);
    if (state.lens === 'sure') return mix(C.sure, C.doubt, u);
    return mix(ramp(chance(rank)), C.unsure, u * 0.6);
  }

  var s, g, H; // scene, grid, height function in scene units
  function sample(arr, fx, fy, fill) {
    var i = Math.floor(fx), j = Math.floor(fy), u = fx - i, v = fy - j;
    var at = function (a, b) { a = clamp(a, 0, g.nx - 1); b = clamp(b, 0, g.ny - 1); var x = arr[b * g.nx + a]; return x === null ? fill : x; };
    return S.m.lerp(S.m.lerp(at(i, j), at(i + 1, j), u), S.m.lerp(at(i, j + 1), at(i + 1, j + 1), u), v);
  }
  // Catmull-Rom across the cells, so 2.8 km steps read as hills, not terraces.
  function cubic(arr, fx, fy, fill) {
    var i = Math.floor(fx), j = Math.floor(fy), u = fx - i, v = fy - j;
    var at = function (a, b) { a = clamp(a, 0, g.nx - 1); b = clamp(b, 0, g.ny - 1); var x = arr[b * g.nx + a]; return x === null ? fill : x; };
    var cr = function (p0, p1, p2, p3, t) { return p1 + 0.5 * t * (p2 - p0 + t * (2 * p0 - 5 * p1 + 4 * p2 - p3 + t * (3 * (p1 - p2) + p3 - p0))); };
    var row = function (b) { return cr(at(i - 1, b), at(i, b), at(i + 1, b), at(i + 2, b), u); };
    return cr(row(j - 1), row(j), row(j + 1), row(j + 2), v);
  }
  function nearest(arr, fx, fy) { return arr[clamp(Math.round(fy), 0, g.ny - 1) * g.nx + clamp(Math.round(fx), 0, g.nx - 1)]; }

  function build() {
    var nx = (g.nx - 1) * UP + 1, ny = (g.ny - 1) * UP + 1, dx = g.dx * U / UP, dy = g.dy * U / UP;
    var x0 = (g.x0 + g.dx / 2) * U, y0 = (g.y0 + g.dy / 2) * U;
    var T = S.T0();
    S.heightField(T, nx, ny, x0, y0, dx, dy, function (i, j) { return H(i / UP, j / UP); }, function (i, j, z, steep, ao) {
      var fx = i / UP, fy = j / UP, r = nearest(s.rank, fx, fy);
      if (r === null) return C.sea;
      return colour(sample(s.rank, fx, fy, 1), sample(s.sd, fx, fy, SD_FULL));
    });
    st.mesh('ground', T, null, { rough: 0.95 });
  }

  function marks() {
    var L = { p: [], c: [] }, lift = 6;
    var seg = function (a, b, col) { L.p.push(a[0], a[1], a[2], b[0], b[1], b[2]); L.c.push(col[0], col[1], col[2], col[0], col[1], col[2]); };
    var at = function (x, y) { return [x * U, y * U, H((x - g.x0) / g.dx - 0.5, (y - g.y0) / g.dy - 0.5) + lift]; };
    // The corridor, dashed: ground we drew the target from.
    var c = s.corridor, edges = [[c[0], c[1], c[2], c[1]], [c[2], c[1], c[2], c[3]], [c[2], c[3], c[0], c[3]], [c[0], c[3], c[0], c[1]]];
    edges.forEach(function (e) {
      var n = 40;
      for (var k = 0; k < n; k += 2) {
        var a = k / n, b = (k + 1) / n;
        seg(at(S.m.lerp(e[0], e[2], a), S.m.lerp(e[1], e[3], a)), at(S.m.lerp(e[0], e[2], b), S.m.lerp(e[1], e[3], b)), C.line);
      }
    });
    // Known sites: rings.
    s.sites.forEach(function (k) {
      var r = 900;
      for (var q = 0; q < 24; q++) {
        var a = q / 24 * 2 * Math.PI, b = (q + 1) / 24 * 2 * Math.PI;
        seg(at(k.x + r * Math.cos(a), k.y + r * Math.sin(a)), at(k.x + r * Math.cos(b), k.y + r * Math.sin(b)), C.core);
      }
      st.label(k.name, at(k.x + r, k.y), 'site');
    });
    st.mesh('marks', null, L, { lit: false, shadow: false });
    // The test cell: a raised rust frame around the 2.8 km cell, lit from within.
    var t = s.target, h = t.half * U, w = 26, z0 = 0, z1 = (H((t.x - g.x0) / g.dx - 0.5, (t.y - g.y0) / g.dy - 0.5) + 30);
    var cx = t.x * U, cy = t.y * U, F = S.T0();
    S.box(F, cx - h - w, cy - h - w, z0, cx + h + w, cy - h, z1, C.rust, 0.6);
    S.box(F, cx - h - w, cy + h, z0, cx + h + w, cy + h + w, z1, C.rust, 0.6);
    S.box(F, cx - h - w, cy - h, z0, cx - h, cy + h, z1, C.rust, 0.6);
    S.box(F, cx + h, cy - h, z0, cx + h + w, cy + h, z1, C.rust, 0.6);
    st.mesh('target', F, null, { rough: 0.6, emis: 0.5, shadow: false });
    st.glow('target', { p: [cx, cy, z1 + 40], c: [0.78, 0.38, 0.23], s: [h * 2.4] }, { gain: 0.5 });
    st.label('Test here', at(t.x + h + 300, t.y + h), 'target');
  }

  function frame(intro) {
    var lo = [g.x0 * U, g.y0 * U, 0], hi = [(g.x0 + g.nx * g.dx) * U, (g.y0 + g.ny * g.dy) * U, 220];
    var t = s.target, cx = (lo[0] + hi[0]) / 2, cy = (lo[1] + hi[1]) / 2;
    st.frameBox(lo, hi, { yaw: -0.35, pitch: 0.72, zoom: 0.95, intro: intro && !reduce, target: [t.x * U - cx, t.y * U - cy, 0] });
    auto = true;
  }

  var LEGEND = {
    chance: ['Chance of gold', 'Bottom half', 'Best 1%'],
    sure: ['How sure the model is', 'Refits disagree', 'Refits agree']
  };
  function setLens(lens, announce) {
    state.lens = lens; document.body.dataset.lens = lens;
    document.querySelectorAll('.lens button').forEach(function (b) { b.setAttribute('aria-pressed', String(b.dataset.lens === lens)); });
    var l = LEGEND[lens];
    document.getElementById('legend-h').textContent = l[0];
    document.getElementById('legend-lo').textContent = l[1];
    document.getElementById('legend-hi').textContent = l[2];
    var q = new URLSearchParams(location.search); if (lens === 'chance') q.delete('lens'); else q.set('lens', lens);
    history.replaceState(null, '', location.pathname + (q.toString() ? '?' + q : ''));
    if (s) build();
    if (announce) document.getElementById('live').textContent = 'Ground coloured by ' + l[0].toLowerCase() + '.';
  }
  document.querySelectorAll('.lens button').forEach(function (b) { b.addEventListener('click', function () { setLens(b.dataset.lens, true); }); });
  document.querySelectorAll('.cam button').forEach(function (b) {
    b.addEventListener('click', function () {
      st.touched = true; st.introT = undefined;
      if (b.dataset.cam === 'fit') { st.goal = JSON.parse(JSON.stringify(st.home)); auto = true; }
      else st.goal.dist = clamp(st.goal.dist * (b.dataset.cam === 'in' ? 0.8 : 1.25), 200, 50000);
    });
  });
  // Until someone moves the view, keep the test cell in the open ground left of the answer card.
  var auto = true, card = document.querySelector('.card');
  root.addEventListener('pointerdown', function () { auto = false; });
  root.addEventListener('wheel', function () { auto = false; }, { passive: true });
  function keepClear() {
    if (!auto || !s || st.introT !== undefined) return false;
    // Judge from where the camera is, so only once it has caught up with where it is going.
    var c = st.cam, gg = st.goal;
    if (Math.abs(c.dist - gg.dist) > gg.dist * 0.01 || Math.hypot(c.target[0] - gg.target[0], c.target[1] - gg.target[1]) > gg.dist * 0.005) return false;
    var t = s.target, p = st.project([t.x * U, t.y * U, H((t.x - g.x0) / g.dx - 0.5, (t.y - g.y0) / g.dy - 0.5)]);
    if (!p) return false;
    var open = [card.getBoundingClientRect().left * 0.55, window.innerHeight * 0.45];
    var dx = p[0] - open[0], dy = p[1] - open[1];
    if (Math.hypot(dx, dy) < 8) return false;
    var gl = st.goal, k = gl.dist / st.canvas.clientHeight * 0.25, R = [Math.cos(gl.yaw), Math.sin(gl.yaw)], F = [-Math.sin(gl.yaw), Math.cos(gl.yaw)];
    gl.target = [gl.target[0] + R[0] * dx * k - F[0] * dy * k, gl.target[1] + R[1] * dx * k - F[1] * dy * k, gl.target[2]];
    st.home = JSON.parse(JSON.stringify(gl));
    return true;
  }
  var draw = st.onframe;
  st.onframe = function (dt, t) { state.camera = st.goal; var moved = keepClear(); return (draw ? draw(dt, t) : false) || moved; };

  fetch('/scene/corridor.json').then(function (r) { return r.json(); }).then(function (data) {
    s = data; g = s.grid;
    // Ground height in scene units, gently exaggerated so ridges read from above.
    st.ex = 3;
    H = function (fx, fy) { return Math.max(cubic(s.elev, fx, fy, 0), 0) * U; };
    setLens(state.lens, false);
    marks();
    frame(true);
    state.ready = true;
  });
})();
