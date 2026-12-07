// Mine Deck: the Exploration centre on the shared stage. The rainforest
// ground over the deposit, the orebody glowing through it, the drilling
// campaign hole by hole, and the pit dug bench by bench, year by year
// (E14/E15). Every number comes from /exploration/scene.json; the land
// beyond the drilled area is drawn for context only.
(function () {
  'use strict';
  var S = window.MineStage;
  if (!S) return;
  var PAL = S.PAL, M = S.m, T0 = S.T0, box = S.box, cylinder = S.cylinder;
  var clamp = M.clamp, PAD = 80; // ground drawn in detail this far beyond the block model

  function Explore(root) {
    this.root = root;
    this.ui = new S.UI(root);
    this.st = new S.Stage(root.querySelector('.view'));
    if (!this.st.ok) { this.ui.say('', 'This browser has no WebGL, so the 3-D view cannot draw.'); this.ui.ready(); return; }
    var self = this, ui = this.ui;
    root.addEventListener('input', function (e) { self.onControl(e); });
    root.addEventListener('change', function (e) { self.onControl(e); });
    this.player = ui.player(function () { self.update(); }, function () { return self.mode() === 'mine' ? 1100 : 520; });
    this.st.onhover = function (ray, x, y) { self.hover(ray, x, y); };
    this.st.onleave = function () { ui.hideTip(); };
    this.st.spinOn = true;
    this.load();
  }

  Explore.prototype.mode = function () { return this.ui.val('mode'); };

  Explore.prototype.load = function () {
    var self = this, q = new URLSearchParams(), ui = this.ui;
    ['price', 'mcost', 'pcost', 'prec', 'slope', 'rate'].forEach(function (k) { var v = ui.val(k); if (v !== null) q.set(k, v); });
    var est = new URLSearchParams(location.search).get('est'); if (est) q.set('est', est);
    ui.say('Designing the pit…');
    fetch('/exploration/scene.json?' + q.toString()).then(function (r) { return r.json(); }).then(function (s) {
      var first = !self.s;
      self.s = s; self.build(first); self.update(); ui.ready();
      if (first) setTimeout(function () { if (!self.st.touched) self.player.start(); }, 2600);
    });
  };

  Explore.prototype.build = function (first) {
    var s = this.s, g = s.grid, st = this.st, self = this;
    if (first) {
      var lo = [g.x0, g.y0, g.z0], hi = [g.x0 + g.nx * g.dx, g.y0 + g.ny * g.dy, Math.max.apply(null, s.ground)];
      st.ex = this.ui.val('ex');
      st.frameBox(lo, hi, { yaw: -0.62, pitch: 0.3, zoom: 2.1, target: [0, 0, (hi[2] - 40 - (lo[2] + hi[2]) / 2) * st.ex] });
      // Shadows over the site and its surrounds; haze over the country beyond.
      st.bounds = [[g.x0 - 600, g.y0 - 600, g.z0], [g.x0 + g.nx * g.dx + 600, g.y0 + g.ny * g.dy + 600, hi[2] + 120]];
      st.fog = 0.00011;
      var W = g.nx * g.dx + 2 * PAD, H = g.ny * g.dy + 2 * PAD, zmin = Math.min.apply(null, s.ground);
      this.ras = { x0: g.x0 - PAD, y0: g.y0 - PAD, d: 5, nx: Math.round(W / 5) + 1, ny: Math.round(H / 5) + 1 };
      this.land = new S.Landscape(st, { cx: g.x0 + g.nx * g.dx / 2, cy: g.y0 + g.ny * g.dy / 2, hx: W / 2, hy: H / 2, z0: zmin, hole: true, margin: 1300, trees: { R: 950, s: 11 },
        siteZ: function (x, y) { return self.zGround(x, y); } });
      this.land.o.siteZ = function (x, y) { return self.siteZ(x, y); };
      this.land.o.siteCol = function (x, y, z) { return self.inSite(x, y) ? self.siteCol(x, y, z) : null; };
      this.land.plant();
    }
    var stk = s.ellipsoid.strike * Math.PI / 180;
    this.along = [Math.sin(stk), Math.cos(stk)];
    var c = s.ellipsoid.centre;
    this.clip0 = this.along[0] * c[0] + this.along[1] * c[1];
    this.assays = [];
    s.holes.forEach(function (h) { h.assays.forEach(function (a) { self.assays.push({ order: h.order, a: a }); }); });
    // Ellipsoid as three rings.
    var E = { p: [], c: [] }, ax = s.ellipsoid.axes, rg = s.ellipsoid.ranges, col = PAL.action;
    for (var k = 0; k < 3; k++) for (var i = 0; i < 64; i++) {
      var p = [], ang = [i / 64 * 2 * Math.PI, (i + 1) / 64 * 2 * Math.PI];
      ang.forEach(function (t) {
        var u = k === 0 ? [0, 1] : k === 1 ? [0, 2] : [1, 2];
        p.push(M.add(c, M.add(M.scl(ax[u[0]], rg[u[0]] * Math.cos(t)), M.scl(ax[u[1]], rg[u[1]] * Math.sin(t)))));
      });
      E.p.push(p[0][0], p[0][1], p[0][2], p[1][0], p[1][1], p[1][2]); E.c.push(col[0], col[1], col[2], col[0], col[1], col[2]);
    }
    st.mesh('ellipsoid', null, E, { shadow: false, xray: 0.5 });
    this.resetTime();
  };

  Explore.prototype.inSite = function (x, y) { return this.land.inSite(x, y); };
  // The detailed ground over the site, rebuilt as the pit grows.
  Explore.prototype.siteMesh = function () {
    var L = this.land, o = L.o, d = 4, nx = Math.round(2 * o.hx / d) + 1, ny = Math.round(2 * o.hy / d) + 1, self = this;
    var T = L.grid(o.cx - o.hx, o.cy - o.hy, nx, ny, d, function (x, y) { return self.siteZ(x, y); }, null, 40);
    this.st.mesh('land_site', T, null, { rough: 0.92, tex: 3 });
    // Rain collects in the bottom of a pit: a sump pond on the lowest bench.
    var R = this.ras, W = T0(), deep = -1, at = 0;
    if (R.depth) for (var k = 0; k < R.depth.length; k++) if (R.depth[k] > deep) { deep = R.depth[k]; at = k; }
    if (deep > 25) {
      var x = R.x0 + (at % R.nx) * R.d, y = R.y0 + Math.floor(at / R.nx) * R.d, zw = this.siteZ(x, y) + 2.2;
      S.quad(W, [o.cx - o.hx, o.cy - o.hy, zw], [o.cx + o.hx, o.cy - o.hy, zw], [o.cx + o.hx, o.cy + o.hy, zw], [o.cx - o.hx, o.cy + o.hy, zw], [0.2, 0.3, 0.26]);
    }
    this.st.mesh('sump', W, null, { rough: 0.2, shadow: false });
  };

  Explore.prototype.resetTime = function () {
    var s = this.s, t = this.ui.t, mine = this.mode() === 'mine';
    t.max = mine ? s.pit.years.length : s.holes.length;
    if (+t.value > +t.max) t.value = t.max;
    this.spark();
  };

  // Original ground from the survey: bilinear between column centres.
  Explore.prototype.zGround = function (x, y) {
    var s = this.s, g = s.grid, fx = clamp((x - g.x0) / g.dx - 0.5, 0, g.nx - 1), fy = clamp((y - g.y0) / g.dy - 0.5, 0, g.ny - 1);
    var i = Math.min(Math.floor(fx), g.nx - 2), j = Math.min(Math.floor(fy), g.ny - 2), u = fx - i, v = fy - j, z = s.ground;
    return M.lerp(M.lerp(z[j * g.nx + i], z[j * g.nx + i + 1], u), M.lerp(z[(j + 1) * g.nx + i], z[(j + 1) * g.nx + i + 1], u), v);
  };

  // The pit as the ground would really look: column floors smoothed into
  // one surface, then cut into benches (bench height = block height), with
  // the cleared ground around it and a pad at every drilled collar.
  Explore.prototype.dig = function (dug, drilled) {
    var s = this.s, g = s.grid, R = this.ras, nx = R.nx, ny = R.ny, D = new Float32Array(nx * ny), Q = new Float32Array(nx * ny), i, j;
    for (j = 0; j < ny; j++) for (i = 0; i < nx; i++) {
      var x = R.x0 + i * R.d, y = R.y0 + j * R.d, I = Math.floor((x - g.x0) / g.dx), J = Math.floor((y - g.y0) / g.dy), k = dug[I + ',' + J];
      if (k !== undefined) { D[j * nx + i] = Math.max(0, this.zGround(x, y) - (g.z0 + k * g.dz)); Q[j * nx + i] = 1; }
    }
    var blur = function (A, r, n) { for (var p = 0; p < n; p++) { var B = new Float32Array(A.length); for (j = 0; j < ny; j++) for (i = 0; i < nx; i++) { var t = 0, c = 0; for (var a = -r; a <= r; a++) { var ii = i + a; if (ii >= 0 && ii < nx) { t += A[j * nx + ii]; c++; } } B[j * nx + i] = t / c; } for (j = 0; j < ny; j++) for (i = 0; i < nx; i++) { t = 0; c = 0; for (a = -r; a <= r; a++) { var jj = j + a; if (jj >= 0 && jj < ny) { t += B[jj * nx + i]; c++; } } A[j * nx + i] = t / c; } } return A; };
    // Deepen the blur where it thinned the floor, so the pit keeps its depth.
    blur(D, 2, 3);
    R.depth = D; R.clear = blur(Q, 6, 2);
    var pads = [];
    s.holes.forEach(function (h) { if (h.order < drilled) pads.push(h.trace[0]); });
    R.pads = pads;
  };
  Explore.prototype.ras = null;
  Explore.prototype.rasAt = function (A, x, y) {
    var R = this.ras, fx = clamp((x - R.x0) / R.d, 0, R.nx - 1.001), fy = clamp((y - R.y0) / R.d, 0, R.ny - 1.001), i = Math.floor(fx), j = Math.floor(fy), u = fx - i, v = fy - j, n = R.nx;
    return M.lerp(M.lerp(A[j * n + i], A[j * n + i + 1], u), M.lerp(A[(j + 1) * n + i], A[(j + 1) * n + i + 1], u), v);
  };
  Explore.prototype.siteZ = function (x, y) {
    var g = this.s.grid, z = this.zGround(x, y);
    if (!this.ras || !this.ras.depth) return z;
    var d = this.rasAt(this.ras.depth, x, y);
    if (d < 0.05) return z;
    var zp = z - d, u = (zp - g.z0) / g.dz, n = Math.floor(u), f = u - n;
    var zt = g.z0 + g.dz * (n + S.smoothstep(0.58, 0.97, f));
    return Math.min(z, M.lerp(zp, zt, S.smoothstep(0.5, 5, d)));
  };
  Explore.prototype.siteCol = function (x, y, z) {
    var R = this.ras; if (!R || !R.depth) return null;
    var depth = this.zGround(x, y) - z, n = S.fbm(x / 23, y / 23);
    if (depth > 0.8) {
      var c = depth < 12 ? PAL.laterite : depth < 20 ? S.mix(PAL.laterite, PAL.saprolite, (depth - 12) / 8) : depth < 38 ? PAL.saprolite : depth < 50 ? S.mix(PAL.saprolite, PAL.rock, (depth - 38) / 12) : depth < 80 ? PAL.rock : PAL.freshRock;
      return M.scl(c, 0.85 + 0.3 * n);
    }
    var cl = this.rasAt(R.clear, x, y);
    for (var k = 0; k < R.pads.length; k++) { var p = R.pads[k]; if (Math.abs(x - p[0]) < 9 && Math.abs(y - p[1]) < 9) return M.scl(PAL.cleared, 1.1 + 0.2 * n); }
    if (cl > 0.03 + 0.05 * n) return M.scl(PAL.cleared, 0.8 + 0.35 * n);
    return null;
  };

  // The orebody as one smooth surface at the cut-off (surface nets over the
  // block centres), coloured by the richest block it wraps.
  Explore.prototype.shell = function (F, G) {
    var g = this.s.grid, nx = g.nx, ny = g.ny, nz = g.nz, cx = nx + 1, cy = ny + 1, cz = nz + 1;
    var f = function (i, j, k) { return i < 0 || j < 0 || k < 0 || i >= nx || j >= ny || k >= nz ? -1.5 : F[(k * ny + j) * nx + i]; };
    var gr = function (i, j, k) { return i < 0 || j < 0 || k < 0 || i >= nx || j >= ny || k >= nz ? 0 : G[(k * ny + j) * nx + i]; };
    var vid = new Int32Array(cx * cy * cz).fill(-1), P = [], C = [], E = [], Nacc = [], I = [];
    var cid = function (i, j, k) { return ((k + 1) * cy + j + 1) * cx + i + 1; };
    var EDGES = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
    for (var k = -1; k < nz; k++) for (var j = -1; j < ny; j++) for (var i = -1; i < nx; i++) {
      var v = [], o = [], any = 0, all = 0, gm = 0;
      for (var q = 0; q < 8; q++) { var a = i + (q & 1), b = j + (q >> 1 & 1), c = k + (q >> 2 & 1); v.push(f(a, b, c)); o.push([a, b, c]); if (v[q] > 0) { any++; gm = Math.max(gm, gr(a, b, c)); } all++; }
      if (!any || any === all) continue;
      var sp = [0, 0, 0], ns = 0;
      EDGES.forEach(function (e) {
        var va = v[e[0]], vb = v[e[1]];
        if ((va > 0) === (vb > 0)) return;
        var t = va / (va - vb), A = o[e[0]], B = o[e[1]];
        sp[0] += A[0] + (B[0] - A[0]) * t; sp[1] += A[1] + (B[1] - A[1]) * t; sp[2] += A[2] + (B[2] - A[2]) * t; ns++;
      });
      vid[cid(i, j, k)] = P.length / 3;
      P.push(g.x0 + (sp[0] / ns + 0.5) * g.dx, g.y0 + (sp[1] / ns + 0.5) * g.dy, g.z0 + (sp[2] / ns + 0.5) * g.dz);
      var col = PAL.grade(gm); C.push(col[0], col[1], col[2]); E.push(Math.min(1, Math.max(0, (gm - 1.5) / 4)) + 0.15); Nacc.push(0, 0, 0);
    }
    var face = function (a, b, c, d, flip) {
      if (a < 0 || b < 0 || c < 0 || d < 0) return;
      if (flip) { var t = b; b = d; d = t; }
      I.push(a, b, c, a, c, d);
      var p = function (n) { return [P[n * 3], P[n * 3 + 1], P[n * 3 + 2]]; }, n1 = M.cross(M.sub(p(b), p(a)), M.sub(p(c), p(a))), n2 = M.cross(M.sub(p(c), p(a)), M.sub(p(d), p(a)));
      [a, b, c, d].forEach(function (n) { Nacc[n * 3] += n1[0] + n2[0]; Nacc[n * 3 + 1] += n1[1] + n2[1]; Nacc[n * 3 + 2] += n1[2] + n2[2]; });
    };
    for (k = 0; k < nz; k++) for (j = 0; j < ny; j++) for (i = 0; i < nx; i++) {
      var v0 = f(i, j, k) > 0;
      if ((f(i + 1, j, k) > 0) !== v0 && i + 1 <= nx) face(vid[cid(i, j - 1, k - 1)], vid[cid(i, j, k - 1)], vid[cid(i, j, k)], vid[cid(i, j - 1, k)], !v0);
      if ((f(i, j + 1, k) > 0) !== v0) face(vid[cid(i - 1, j, k - 1)], vid[cid(i - 1, j, k)], vid[cid(i, j, k)], vid[cid(i, j, k - 1)], !v0);
      if ((f(i, j, k + 1) > 0) !== v0) face(vid[cid(i - 1, j - 1, k)], vid[cid(i, j - 1, k)], vid[cid(i, j, k)], vid[cid(i - 1, j, k)], !v0);
    }
    // Faces on the low sides of the padded grid.
    for (k = -1; k < nz; k++) for (j = -1; j < ny; j++) for (i = -1; i < nx; i++) {
      if (i >= 0 && j >= 0 && k >= 0) continue;
      var w0 = f(i, j, k) > 0;
      if (j >= 0 && k >= 0 && (f(i + 1, j, k) > 0) !== w0) face(vid[cid(i, j - 1, k - 1)], vid[cid(i, j, k - 1)], vid[cid(i, j, k)], vid[cid(i, j - 1, k)], !w0);
      if (i >= 0 && k >= 0 && (f(i, j + 1, k) > 0) !== w0) face(vid[cid(i - 1, j, k - 1)], vid[cid(i - 1, j, k)], vid[cid(i, j, k)], vid[cid(i, j, k - 1)], !w0);
      if (i >= 0 && j >= 0 && (f(i, j, k + 1) > 0) !== w0) face(vid[cid(i - 1, j - 1, k)], vid[cid(i, j - 1, k)], vid[cid(i, j, k)], vid[cid(i - 1, j, k)], !w0);
    }
    // Relax the surface twice: each vertex toward the mean of its neighbours.
    var nv = P.length / 3, nb = [];
    for (n = 0; n < nv; n++) nb.push([]);
    for (n = 0; n < I.length; n += 3) for (var e = 0; e < 3; e++) { var A0 = I[n + e], B0 = I[n + (e + 1) % 3]; nb[A0].push(B0); nb[B0].push(A0); }
    for (var it = 0; it < 2; it++) {
      var P2 = P.slice();
      for (n = 0; n < nv; n++) { var L = nb[n]; if (!L.length) continue; var sx = 0, sy = 0, sz = 0; L.forEach(function (m) { sx += P[m * 3]; sy += P[m * 3 + 1]; sz += P[m * 3 + 2]; }); P2[n * 3] = M.lerp(P[n * 3], sx / L.length, 0.6); P2[n * 3 + 1] = M.lerp(P[n * 3 + 1], sy / L.length, 0.6); P2[n * 3 + 2] = M.lerp(P[n * 3 + 2], sz / L.length, 0.6); }
      P = P2;
    }
    var N = [];
    for (var n = 0; n < Nacc.length; n += 3) { var nn = M.norm([Nacc[n], Nacc[n + 1], Nacc[n + 2]]); N.push(nn[0], nn[1], nn[2]); }
    return { p: P, n: N, c: C, e: E, i: I };
  };

  Explore.prototype.update = function () {
    var s = this.s; if (!s) return;
    var st = this.st, ui = this.ui, g = s.grid, cut = ui.val('cut'), mode = this.mode(), t = +ui.t.value, self = this;
    if (st.ex !== ui.val('ex')) { st.ex = ui.val('ex'); st.shDirty = true; }
    var sec = ui.val('l_section');
    st.clip = [this.along[0], this.along[1], this.clip0 + ui.val('secpos'), sec ? ui.val('secw') / 2 : 0];
    var nb = g.nx * g.ny * g.nz, Fv = new Float32Array(nb).fill(-1.5), Gv = new Float32Array(nb), dug = {}, tonnes = 0, metal = 0, bt = g.dx * g.dy * g.dz * s.density;
    var drilled = mode === 'drill' ? t : s.holes.length, year = mode === 'mine' ? t : 0, b = s.blocks;
    this.visible = [];
    for (var i = 0; i < b.idx.length; i++) {
      var n = b.idx[i], gr = b.grade[i];
      var I = n % g.nx, J = Math.floor(n / g.nx) % g.ny, K = Math.floor(n / (g.nx * g.ny));
      if (b.year[i] !== null && b.year[i] < year) { var key = I + ',' + J; dug[key] = Math.min(dug[key] === undefined ? 1e9 : dug[key], K); continue; }
      if (gr === null) continue;
      if (mode === 'drill' && (b.stage[i] === null || b.stage[i] >= drilled)) continue;
      Fv[n] = Math.max(-1.5, Math.log(Math.max(gr, 1e-3) / cut)); Gv[n] = gr;
      if (gr < cut) continue;
      tonnes += bt; metal += bt * gr;
      var x0 = g.x0 + I * g.dx, y0 = g.y0 + J * g.dy, z0 = g.z0 + K * g.dz;
      this.visible.push([x0, y0, z0, x0 + g.dx, y0 + g.dy, z0 + g.dz, gr, b.pass[i], b.year[i], b.shell[i], b.stage[i]]);
    }
    // Mined-out blocks are gone; the dug columns' floors stay where mining reached.
    for (var key2 in dug) { var IJ = key2.split(','), I2 = +IJ[0], J2 = +IJ[1]; for (var K2 = dug[key2]; K2 < g.nz; K2++) Fv[(K2 * g.ny + J2) * g.nx + I2] = -1.5; }
    st.mesh('blocks', ui.val('l_blocks') ? this.shell(Fv, Gv) : null, null, { rough: 0.38, metal: 0.35, emis: 0.55, xray: 0.42 });
    // Holes: steel traces; assays as thicker sleeves in the grade colours.
    var L = { p: [], c: [] }, A = T0(), C = T0(), showH = ui.val('l_holes');
    if (showH) s.holes.forEach(function (h) {
      if (h.order >= drilled) return;
      var latest = mode === 'drill' && h.order === drilled - 1, col = latest ? [1, 0.92, 0.7] : [0.78, 0.8, 0.82];
      for (var i = 1; i < h.trace.length; i++) { var a = h.trace[i - 1], c = h.trace[i]; if (mode === 'mine' && a[2] > self.siteZ(a[0], a[1]) + 1) continue; L.p.push(a[0], a[1], a[2], c[0], c[1], c[2]); L.c.push(col[0], col[1], col[2], col[0], col[1], col[2]); }
      var p = h.trace[0]; if (mode === 'mine' && self.siteZ(p[0], p[1]) < p[2] - 2) return;
      box(C, p[0] - 4, p[1] - 4, p[2] - 0.5, p[0] + 4, p[1] + 4, p[2] + 0.8, PAL.concrete);
      if (latest) cylinder(C, [p[0], p[1], p[2]], [p[0], p[1], p[2] + 14], 1.4, PAL.steel, 8, 0.3);
    });
    if (showH) this.assays.forEach(function (x) {
      if (x.order >= drilled || x.a[6] < 0.3) return;
      if (mode === 'mine' && x.a[2] > self.siteZ(x.a[0], x.a[1]) + 1) return;
      cylinder(A, [x.a[0], x.a[1], x.a[2]], [x.a[3], x.a[4], x.a[5]], 2.6, PAL.grade(x.a[6]), 6, Math.min(1, x.a[6] / 4), false);
    });
    st.mesh('holes', A, L, { rough: 0.5, emis: 0.8, xray: 0.6, shadow: false });
    st.mesh('collars', C, null, { rough: 0.9 });
    // A glow at the newest collar.
    var gl = { p: [], c: [], s: [] };
    if (showH && mode === 'drill' && drilled > 0) { var hc = s.holes[drilled - 1].trace[0]; gl.p.push(hc[0], hc[1], hc[2] + 16); gl.c.push(1, 0.85, 0.55); gl.s.push(60); }
    st.glow('rig', gl, { gain: 1.4 });
    var lg = ui.val('l_ground');
    if (lg) { this.dig(dug, drilled); this.siteMesh(); this.land.replant(); }
    st.forests.forest && (st.forests.forest.visible = lg);
    ['land_site', 'land', 'land_far', 'river', 'sump'].forEach(function (k) { st.show(k, lg); });
    st.show('ellipsoid', ui.val('l_ellipsoid'));
    st.dirty = true; st.shDirty = true;
    this.tell(mode, drilled, year, tonnes, metal, cut);
    ui.sparkMark(t);
    (this.chartBars || []).forEach(function (r) { r.setAttribute('class', 'tb' + (+r.dataset.i < t ? ' on' : '')); });
    ui.legendRamp('Gold grade, g/t', function (u) { return PAL.gold(u); }, '0.1', '10');
  };

  function mass(v) { return v >= 1e6 ? (v / 1e6).toFixed(1) + ' Mt' : v >= 1e3 ? (v / 1e3).toFixed(0) + ' kt' : v.toFixed(0) + ' t'; }
  function koz(v) { return v >= 1e6 ? (v / 1e6).toFixed(2) + ' Moz' : Math.round(v / 1000) + 'k oz'; }

  Explore.prototype.tell = function (mode, drilled, year, tonnes, metal, cut) {
    var s = this.s, ui = this.ui, oz = metal / 31.1035;
    if (mode === 'drill') {
      var h = s.holes[Math.max(drilled - 1, 0)];
      ui.tl.textContent = drilled ? 'hole ' + drilled + ' / ' + s.holes.length : 'before drilling';
      ui.kpi([[drilled + '<small style="font-size:12px;color:#8d959e"> / ' + s.holes.length + '</small>', 'holes drilled'], [mass(tonnes), 'above ' + cut.toFixed(2) + ' g/t'], [koz(oz), 'gold in place', 'gold']]);
      ui.say(drilled ? 'Hole ' + h.id + ' lights up every block within 55 m of its samples.' : 'Nothing is known below the surface yet.',
        drilled === 0 ? 'Before any drilling, nothing is known below the rainforest. Press play to drill the ' + s.holes.length + ' holes in the order they were drilled.' :
          'After ' + drilled + ' of ' + s.holes.length + ' holes (latest ' + h.id + '), the samples reach ' + mass(tonnes) + ' above ' + cut.toFixed(2) + ' g/t, about ' + koz(oz) + ' in place. The orebody glows through the ground where it is hidden; blocks shown are the ones a sample now reaches, with grades from the full ' + s.method + ' model. Brighter gold is richer.');
    } else {
      var Y = s.pit.years, done = Y.slice(0, year), sum = function (k) { return done.reduce(function (a, y) { return a + y[k]; }, 0); };
      var total = Y.reduce(function (a, y) { return a + y.oz; }, 0);
      ui.tl.textContent = year ? 'year ' + year + ' / ' + Y.length : 'before mining';
      ui.kpi([[year ? Y[year - 1].depth.toFixed(0) + ' m' : '0 m', 'pit depth'], [koz(sum('oz')), 'gold poured', 'gold'], ['US$' + (sum('cash') / 1e6).toFixed(0) + 'm', 'cash, pre-capital']]);
      ui.say(year ? 'End of year ' + year + ' of ' + Y.length + '.' : 'The pit at US$' + s.pit.inputs.price.toFixed(0) + '/oz, ' + Y.length + ' years.',
        year === 0 ? 'The pit at US$' + s.pit.inputs.price.toFixed(0) + '/oz takes ' + Y.length + ' years at ' + (s.pit.inputs.rate / 1e6).toFixed(1) + ' Mt a year and recovers ' + koz(total) + '. Press play to dig it bench by bench.' :
          'End of year ' + year + ': ' + mass(sum('moved')) + ' moved, ' + mass(sum('ore')) + ' of ore milled, ' + koz(sum('oz')) + ' poured, the pit ' + Y[year - 1].depth.toFixed(0) + ' m deep, through laterite, saprolite and into fresh rock. Cash so far US$' + (sum('cash') / 1e6).toFixed(0) + 'm before capital and tax. Ore is anything above ' + s.pit.cutoff.toFixed(2) + ' g/t, the grade that pays its own processing.');
    }
  };

  Explore.prototype.spark = function () {
    var s = this.s, mine = this.mode() === 'mine', vals;
    if (mine) vals = s.pit.years.map(function (y) { return y.oz; });
    else {
      var cut = this.ui.val('cut'), b = s.blocks, n = s.holes.length, bt = s.grid.dx * s.grid.dy * s.grid.dz * s.density;
      vals = new Array(n).fill(0);
      for (var i = 0; i < b.idx.length; i++) if (b.grade[i] !== null && b.grade[i] >= cut && b.stage[i] !== null) vals[b.stage[i]] += bt * b.grade[i];
    }
    this.ui.sparkBars(vals);
    // The chart under the story: what each step adds.
    var c = this.root.querySelector('.tchart'), W = c.clientWidth || 400, H = 120, mx = Math.max.apply(null, vals.concat([1])), bw = (W - 8) / Math.max(vals.length, 1);
    var h = '<svg viewBox="0 0 ' + W + ' ' + H + '" width="100%" height="' + H + '">';
    vals.forEach(function (v, i) { var y = H - 18 - v / mx * (H - 26); h += '<rect class="tb" data-i="' + i + '" x="' + (4 + i * bw + 1) + '" y="' + y + '" width="' + Math.max(bw - 2, 1) + '" height="' + (H - 18 - y) + '"/>'; });
    h += '<text x="4" y="' + (H - 4) + '" class="tl">' + (mine ? 'gold poured each year' : 'gold each hole adds to what the samples reach') + '</text></svg>';
    c.innerHTML = h;
    this.chartBars = c.querySelectorAll('.tb');
  };

  Explore.prototype.onControl = function (e) {
    var n = e.target.name;
    if (!n || !this.s) return;
    if (['price', 'mcost', 'pcost', 'prec', 'slope', 'rate'].indexOf(n) >= 0) { if (e.type === 'change') this.load(); return; }
    if (e.type === 'change' && n !== 'mode') return;
    if (n === 'mode') { this.player.stop(); var t = this.ui.t; t.max = e.target.value === 'mine' ? this.s.pit.years.length : this.s.holes.length; t.value = e.target.value === 'mine' ? 0 : t.max; this.resetTime(); }
    if (n === 'cut') this.spark();
    this.update();
  };

  // Hover: the block under the pointer, or a collar near it.
  Explore.prototype.hover = function (ray, x, y) {
    if (!this.s) return;
    var best = null, bt = Infinity, d = ray.d, org = ray.o;
    (this.visible || []).forEach(function (b) {
      var lo = [b[0], b[1], b[2]], hi = [b[3], b[4], b[5]], t0 = -Infinity, t1 = Infinity;
      for (var k = 0; k < 3; k++) {
        if (Math.abs(d[k]) < 1e-12) { if (org[k] < lo[k] || org[k] > hi[k]) return; continue; }
        var a = (lo[k] - org[k]) / d[k], c = (hi[k] - org[k]) / d[k];
        if (a > c) { var s = a; a = c; c = s; }
        t0 = Math.max(t0, a); t1 = Math.min(t1, c);
      }
      if (t1 >= Math.max(t0, 0) && t0 < bt) { bt = t0; best = b; }
    });
    var s = this.s, st = this.st, hole = null, hd = 14;
    var drilled = this.mode() === 'drill' ? +this.ui.t.value : s.holes.length;
    s.holes.forEach(function (h) { if (h.order >= drilled) return; var p = st.project(h.trace[0]); if (p) { var dd = Math.hypot(p[0] - x, p[1] - y); if (dd < hd) { hd = dd; hole = h; } } });
    if (hole) {
      var best2 = hole.assays.reduce(function (m, a) { return a[6] > m ? a[6] : m; }, 0);
      this.ui.showTip('<b>Hole ' + hole.id + '</b><br>drilled ' + (hole.order + 1) + ' of ' + s.holes.length + '<br>' + hole.assays.length + ' assays, best ' + best2.toFixed(2) + ' g/t', x, y);
      return;
    }
    if (!best) { this.ui.hideTip(); return; }
    this.ui.showTip('<b>' + best[6].toFixed(2) + ' g/t</b> by ' + s.method + (best[7] ? ', search pass ' + best[7] : '') + '<br>block at ' + Math.round((best[0] + best[3]) / 2) + ' E, ' + Math.round((best[1] + best[4]) / 2) + ' N, ' + Math.round((best[2] + best[5]) / 2) + ' m<br>' +
      (best[8] === null ? 'outside the pit' : 'mined in year ' + (best[8] + 1) + ' (shell at ' + Math.round(s.pit.shells[best[9]] * 100) + '% of the price)') +
      (best[10] === null ? '' : '<br>first reached by hole ' + s.holes[best[10]].id), x, y);
  };

  document.querySelectorAll('[data-view=explore]').forEach(function (el) { new Explore(el); });
})();
