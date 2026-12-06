// Mine Deck: the Exploration centre on the shared stage. The rainforest
// ground over the deposit, the orebody glowing through it, the drilling
// campaign hole by hole, and the pit dug bench by bench, year by year
// (E14/E15). Every number comes from /exploration/scene.json; the land
// beyond the drilled area is drawn for context only.
(function () {
  'use strict';
  var S = window.MineStage;
  if (!S) return;
  var PAL = S.PAL, M = S.m, T0 = S.T0, box = S.box, cylinder = S.cylinder, quad = S.quad;
  var RING = 30; // context columns drawn around the block model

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
      st.frameBox(lo, hi, { yaw: -0.62, pitch: 0.62, zoom: 1.55, target: [0, 0, (hi[2] - 40 - (lo[2] + hi[2]) / 2) * st.ex] });
      // Shadows and haze over the whole drawn ground, ring included.
      st.bounds = [[g.x0 - RING * g.dx, g.y0 - RING * g.dy, g.z0], [g.x0 + (g.nx + RING) * g.dx, g.y0 + (g.ny + RING) * g.dy, hi[2] + 60]];
      st.fog = 0.00026;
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

  Explore.prototype.resetTime = function () {
    var s = this.s, t = this.ui.t, mine = this.mode() === 'mine';
    t.max = mine ? s.pit.years.length : s.holes.length;
    if (+t.value > +t.max) t.value = t.max;
    this.spark();
  };

  // The ground: original surface where undisturbed, benches where dug.
  Explore.prototype.ground = function (dug) {
    var s = this.s, g = s.grid, gz = s.ground, R = RING, NX = g.nx + 2 * R, NY = g.ny + 2 * R;
    var zc = function (i, j) {
      // Column ground height; outside the model, the edge carried out with hills.
      var ii = Math.max(0, Math.min(g.nx - 1, i)), jj = Math.max(0, Math.min(g.ny - 1, j)), z = gz[jj * g.nx + ii];
      var d = Math.max(ii - i, i - ii, jj - j, j - jj, 0);
      if (d > 0) { var x = g.x0 + (i + 0.5) * g.dx, y = g.y0 + (j + 0.5) * g.dy; z += (S.fbm(x / 420, y / 420) - 0.45) * 90 * Math.min(1, d / 12) + d * 0.4; }
      return z;
    };
    // Corner heights from the four columns around each corner.
    var CZ = new Float64Array((NX + 1) * (NY + 1));
    for (var j = 0; j <= NY; j++) for (var i = 0; i <= NX; i++) {
      var I = i - R, J = j - R;
      CZ[j * (NX + 1) + i] = (zc(I - 1, J - 1) + zc(I, J - 1) + zc(I - 1, J) + zc(I, J)) / 4;
    }
    var cz = function (I, J) { return CZ[(J + R) * (NX + 1) + I + R]; };
    var cn = function (I, J) {
      var gx = (cz(Math.min(I + 1, g.nx + R), J) - cz(Math.max(I - 1, -R), J)) / (2 * g.dx), gy = (cz(I, Math.min(J + 1, g.ny + R)) - cz(I, Math.max(J - 1, -R))) / (2 * g.dy);
      return M.norm([-gx, -gy, 1]);
    };
    var floorOf = function (I, J) { if (I < 0 || J < 0 || I >= g.nx || J >= g.ny) return null; var k = dug[I + ',' + J]; return k === undefined ? null : g.z0 + k * g.dz; };
    var near = function (I, J, r) { for (var a = -r; a <= r; a++) for (var b = -r; b <= r; b++) if (floorOf(I + a, J + b) !== null) return true; return false; };
    var T = T0(), F = T0(), X = function (I) { return g.x0 + I * g.dx; }, Y = function (J) { return g.y0 + J * g.dy; };
    // Corner colour: canopy, or cleared laterite around the pit.
    var cc = function (I, J) {
      var x = X(I), y = Y(J), n = cn(I, J);
      if (near(I - 1, J - 1, 1) || near(I, J, 1)) return M.scl(PAL.cleared, 0.85 + 0.3 * S.fbm(x / 35, y / 35));
      return S.forest(x, y, 1 - n[2]);
    };
    // Pit rock: laterite near surface, saprolite below, fresh rock deeper.
    var rock = function (depth, x, y, floor) {
      var c = depth < 12 ? PAL.laterite : depth < 20 ? S.mix(PAL.laterite, PAL.saprolite, (depth - 12) / 8) : depth < 38 ? PAL.saprolite : depth < 50 ? S.mix(PAL.saprolite, PAL.rock, (depth - 38) / 12) : depth < 80 ? PAL.rock : PAL.freshRock;
      return M.scl(c, floor ? 1.05 : 0.86);
    };
    for (var J = -R; J < g.ny + R; J++) for (var I = -R; I < g.nx + R; I++) {
      var f = floorOf(I, J), x0 = X(I), x1 = X(I + 1), y0 = Y(J), y1 = Y(J + 1);
      if (f === null) {
        var Q = [[I, J], [I + 1, J], [I + 1, J + 1], [I, J + 1]];
        S.quad4(F, Q.map(function (q) { return [X(q[0]), Y(q[1]), cz(q[0], q[1])]; }), Q.map(function (q) { return cn(q[0], q[1]); }), Q.map(function (q) { return cc(q[0], q[1]); }));
        continue;
      }
      var top = zc(I, J), depth = top - f;
      quad(T, [x0, y0, f], [x1, y0, f], [x1, y1, f], [x0, y1, f], rock(depth, x0, y0, true));
      // Walls up to each neighbour, drawn by the lower side.
      var edges = [[[x1, y0], [x1, y1], I + 1, J, [I + 1, J], [I + 1, J + 1]], [[x0, y1], [x0, y0], I - 1, J, [I, J + 1], [I, J]], [[x1, y1], [x0, y1], I, J + 1, [I + 1, J + 1], [I, J + 1]], [[x0, y0], [x1, y0], I, J - 1, [I, J], [I + 1, J]]];
      edges.forEach(function (e) {
        var nf = floorOf(e[2], e[3]), ta, tb;
        if (nf !== null) { if (nf <= f + 0.01) return; ta = tb = nf; } else { ta = cz(e[4][0], e[4][1]); tb = cz(e[5][0], e[5][1]); }
        var mid = (ta + tb) / 2 - f, steps = Math.max(1, Math.round(mid / g.dz));
        // Bench-high bands so the colours follow depth.
        for (var k = 0; k < steps; k++) {
          var z0 = f + mid * k / steps, z1 = f + mid * (k + 1) / steps, za0 = f + (ta - f) * k / steps, za1 = f + (ta - f) * (k + 1) / steps, zb0 = f + (tb - f) * k / steps, zb1 = f + (tb - f) * (k + 1) / steps;
          quad(T, [e[0][0], e[0][1], za0], [e[1][0], e[1][1], zb0], [e[1][0], e[1][1], zb1], [e[0][0], e[0][1], za1], rock(top - (z0 + z1) / 2, e[0][0], e[0][1], false));
        }
      });
    }
    return { pit: T, forest: F };
  };

  Explore.prototype.update = function () {
    var s = this.s; if (!s) return;
    var st = this.st, ui = this.ui, g = s.grid, cut = ui.val('cut'), mode = this.mode(), t = +ui.t.value, self = this;
    if (st.ex !== ui.val('ex')) { st.ex = ui.val('ex'); st.shDirty = true; }
    var sec = ui.val('l_section');
    st.clip = [this.along[0], this.along[1], this.clip0 + ui.val('secpos'), sec ? ui.val('secw') / 2 : 0];
    var B = T0(), dug = {}, tonnes = 0, metal = 0, bt = g.dx * g.dy * g.dz * s.density;
    var drilled = mode === 'drill' ? t : s.holes.length, year = mode === 'mine' ? t : 0, b = s.blocks;
    this.visible = [];
    for (var i = 0; i < b.idx.length; i++) {
      var n = b.idx[i], gr = b.grade[i];
      var I = n % g.nx, J = Math.floor(n / g.nx) % g.ny, K = Math.floor(n / (g.nx * g.ny));
      if (b.year[i] !== null && b.year[i] < year) { var key = I + ',' + J; dug[key] = Math.min(dug[key] === undefined ? 1e9 : dug[key], K); continue; }
      if (gr === null || gr < cut) continue;
      if (mode === 'drill' && (b.stage[i] === null || b.stage[i] >= drilled)) continue;
      tonnes += bt; metal += bt * gr;
      var x0 = g.x0 + I * g.dx, y0 = g.y0 + J * g.dy, z0 = g.z0 + K * g.dz;
      var fresh = mode === 'drill' && b.stage[i] === drilled - 1;
      if (ui.val('l_blocks')) box(B, x0 + 0.8, y0 + 0.8, z0 + 0.5, x0 + g.dx - 0.8, y0 + g.dy - 0.8, z0 + g.dz - 0.5, PAL.grade(gr), Math.min(1, Math.max(0, (gr - 2) / 4)) + (fresh ? 0.6 : 0));
      this.visible.push([x0, y0, z0, x0 + g.dx, y0 + g.dy, z0 + g.dz, gr, b.pass[i], b.year[i], b.shell[i], b.stage[i]]);
    }
    st.mesh('blocks', B, null, { rough: 0.5, metal: 0.2, emis: 0.7, xray: 0.38 });
    // Holes: steel traces; assays as thicker sleeves in the grade colours.
    var L = { p: [], c: [] }, A = T0(), C = T0(), showH = ui.val('l_holes');
    if (showH) s.holes.forEach(function (h) {
      if (h.order >= drilled) return;
      var latest = mode === 'drill' && h.order === drilled - 1, col = latest ? [1, 0.92, 0.7] : [0.78, 0.8, 0.82];
      for (var i = 1; i < h.trace.length; i++) { var a = h.trace[i - 1], c = h.trace[i]; L.p.push(a[0], a[1], a[2], c[0], c[1], c[2]); L.c.push(col[0], col[1], col[2], col[0], col[1], col[2]); }
      var p = h.trace[0]; box(C, p[0] - 4, p[1] - 4, p[2] - 0.5, p[0] + 4, p[1] + 4, p[2] + 0.8, PAL.concrete);
      if (latest) cylinder(C, [p[0], p[1], p[2]], [p[0], p[1], p[2] + 14], 1.4, PAL.steel, 8, 0.3);
    });
    if (showH) this.assays.forEach(function (x) {
      if (x.order >= drilled || x.a[6] < 0.3) return;
      cylinder(A, [x.a[0], x.a[1], x.a[2]], [x.a[3], x.a[4], x.a[5]], 2.6, PAL.grade(x.a[6]), 6, Math.min(1, x.a[6] / 4), false);
    });
    st.mesh('holes', A, L, { rough: 0.5, emis: 0.8, xray: 0.6, shadow: false });
    st.mesh('collars', C, null, { rough: 0.9 });
    // A glow at the newest collar.
    var gl = { p: [], c: [], s: [] };
    if (showH && mode === 'drill' && drilled > 0) { var hc = s.holes[drilled - 1].trace[0]; gl.p.push(hc[0], hc[1], hc[2] + 16); gl.c.push(1, 0.85, 0.55); gl.s.push(60); }
    st.glow('rig', gl, { gain: 1.4 });
    if (ui.val('l_ground')) { var gr2 = this.ground(dug); st.mesh('ground', gr2.forest, null, { rough: 0.9, tex: 1 }); st.mesh('pit', gr2.pit, null, { rough: 0.95, tex: 2 }); }
    st.show('ground', ui.val('l_ground')); st.show('pit', ui.val('l_ground'));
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
