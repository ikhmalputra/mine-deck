// Mine Deck: the Discovery centre on the shared stage. The tenement under
// its rainforest, the evidence layers hanging above it like sheets of
// glass and settling into one map of where gold is likely, and the weight
// draws behind that map played one by one. Every number comes from
// /discovery/scene.json (E5); the draws are the engine's own, so after the
// last one the running counts are the engine's chance-of-a-target map.
(function () {
  'use strict';
  var S = window.MineStage;
  if (!S) return;
  var PAL = S.PAL, M = S.m, T0 = S.T0, box = S.box, cylinder = S.cylinder;
  var RING = 0; // the drape covers the tenement; the shared landscape goes on beyond it
  var DOUBT = function (t) { return S.mix([0.16, 0.2, 0.24], PAL.action, t); };

  function Discover(root) {
    this.root = root;
    this.ui = new S.UI(root);
    this.st = new S.Stage(root.querySelector('.view'));
    if (!this.st.ok) { this.ui.say('', 'This browser has no WebGL, so the 3-D view cannot draw.'); this.ui.ready(); return; }
    var self = this, ui = this.ui;
    root.addEventListener('input', function (e) { self.onControl(e); });
    root.addEventListener('change', function (e) { self.onControl(e); });
    this.player = ui.player(function () { self.update(); }, function () { return self.ui.val('mode') === 'stack' ? 45 : 140; });
    this.st.onhover = function (ray, x, y) { self.hover(ray, x, y); };
    this.st.spinOn = true;
    this.load();
  }

  var WEIGHTS = ['w_soil', 'w_arsenic', 'w_structure', 'w_rock', 'w_magnetics', 'sd', 'top'];

  Discover.prototype.load = function () {
    var self = this, q = new URLSearchParams(location.search), ui = this.ui;
    WEIGHTS.forEach(function (k) { q.set(k, ui.val(k)); });
    ui.say('Combining the evidence…');
    fetch('/discovery/scene.json?' + q.toString()).then(function (r) { return r.json(); }).then(function (s) {
      if (s.error) { ui.say('', s.error); ui.ready(); return; }
      var first = !self.s;
      self.s = s; self.build(first); self.update(); ui.ready();
      if (first) setTimeout(function () { if (!self.st.touched) self.player.start(); }, 2800);
    });
  };

  Discover.prototype.xy = function (c) { var g = this.s.grid; return [g.x0 + (c % g.nx + 0.5) * g.cell, g.y0 + (Math.floor(c / g.nx) + 0.5) * g.cell]; };
  // Height at a cell index, the edge carried out with hills beyond the tenement.
  Discover.prototype.zc = function (i, j) {
    var g = this.s.grid, ii = Math.max(0, Math.min(g.nx - 1, i)), jj = Math.max(0, Math.min(g.ny - 1, j)), z = this.s.terrain[jj * g.nx + ii];
    var d = Math.max(ii - i, i - ii, jj - j, j - jj, 0);
    if (d > 0) { var x = g.x0 + (i + 0.5) * g.cell, y = g.y0 + (j + 0.5) * g.cell; z += (S.fbm(x / 700, y / 700) - 0.45) * 120 * Math.min(1, d / 10) + d * 0.8; }
    return z;
  };
  Discover.prototype.zAt = function (x, y) {
    var g = this.s.grid, fx = (x - g.x0) / g.cell - 0.5, fy = (y - g.y0) / g.cell - 0.5, i = Math.floor(fx), j = Math.floor(fy), u = fx - i, v = fy - j;
    return M.lerp(M.lerp(this.zc(i, j), this.zc(i + 1, j), u), M.lerp(this.zc(i, j + 1), this.zc(i + 1, j + 1), u), v);
  };

  Discover.prototype.build = function (first) {
    var s = this.s, g = s.grid, st = this.st, n = g.nx * g.ny, self = this;
    if (first) {
      st.ex = this.ui.val('ex');
      var zm = s.terrain.reduce(function (a, z) { return a + z; }, 0) / n;
      st.frameBox([g.x0, g.y0, zm - 40], [g.x0 + g.nx * g.cell, g.y0 + g.ny * g.cell, zm + 60], { yaw: -0.4, pitch: 0.68, zoom: 0.98 });
      st.bounds = [[g.x0 - RING * g.cell, g.y0 - RING * g.cell, 0], [g.x0 + (g.nx + RING) * g.cell, g.y0 + (g.ny + RING) * g.cell, 600]];
      st.fog = 0.00009; st.shOff = 4;
      var c0 = this.xy(0), c1 = this.xy(n - 1);
      this.land = new S.Landscape(st, { cx: (c0[0] + c1[0]) / 2, cy: (c0[1] + c1[1]) / 2, hx: (c1[0] - c0[0]) / 2, hy: (c1[1] - c0[1]) / 2, z0: Math.min.apply(null, s.terrain), hole: true, relief: 0.45, margin: 2600, feather: 900, sink: 2,
        siteZ: function (x, y) { return self.zAt(x, y); } });
    }
    // Each draw's top cells, as the engine ranks them.
    var L = s.layers, k = Math.max(1, Math.ceil(n * s.top_share)), score = new Float64Array(n), idx = new Array(n);
    this.tops = []; this.topW = []; this.drawW = [];
    s.draws.forEach(function (w) {
      var tot = w.reduce(function (a, b) { return a + b; }, 0);
      if (tot <= 0) return;
      for (var c = 0; c < n; c++) { var sum = 0; for (var l = 0; l < L.length; l++) sum += L[l].values[c] * w[l]; score[c] = sum / tot; idx[c] = c; }
      idx.sort(function (a, b) { return score[b] - score[a]; });
      // Cells tied at the cut share the places left, as the engine counts them.
      var cut = score[idx[k - 1]], above = 0, end = 0;
      while (score[idx[above]] > cut) above++;
      end = above; while (end < n && score[idx[end]] === cut) end++;
      var tw = new Float64Array(end), share = (k - above) / (end - above);
      for (var i = 0; i < end; i++) tw[i] = i < above ? 1 : share;
      self.tops.push(Int32Array.from(idx.slice(0, end))); self.topW.push(tw); self.drawW.push(w);
    });
    this.k = k;
    // Corner normals and base colours of the ground, once.
    var NX = g.nx + 2 * RING, NY = g.ny + 2 * RING;
    this.grid = { NX: NX, NY: NY };
    this.base = []; this.cnorm = []; this.cpos = [];
    for (var j = 0; j < NY; j++) for (var i = 0; i < NX; i++) {
      var I = i - RING, J = j - RING, x = g.x0 + (I + 0.5) * g.cell, y = g.y0 + (J + 0.5) * g.cell;
      var gx = (this.zc(I + 1, J) - this.zc(I - 1, J)) / (2 * g.cell), gy = (this.zc(I, J + 1) - this.zc(I, J - 1)) / (2 * g.cell), nn = M.norm([-gx, -gy, 1]);
      this.cpos.push([x, y, this.zc(I, J)]); this.cnorm.push(nn); this.base.push(S.forest(x, y, (1 - nn[2]) * 3));
    }
    this.overlays();
    st.clearLabels();
    this.tLabels = s.targets.map(function (t) { return { t: t, l: st.label('T' + t.rank, [t.x, t.y, self.zAt(t.x, t.y) + 300], 'tgt') }; });
    this.nLabels = s.next.map(function (p) { return st.label('S' + p.rank, [p.x, p.y, self.zAt(p.x, p.y) + 170], 'nxt'); });
    this.sheetLabels = L.map(function (l) { return st.label(l.label, [g.x0, g.y0 + g.ny * g.cell, 0], 'dim'); });
    this.resetTime();
  };

  Discover.prototype.resetTime = function () {
    var t = this.ui.t, draws = this.ui.val('mode') === 'draws';
    t.max = draws ? this.tops.length : 100;
    if (+t.value > +t.max) t.value = t.max;
    if (draws) {
      var s = this.s, cells = s.targets.map(function (x) { return x.cell; });
      var tw = this.topW;
      this.ui.sparkBars(this.tops.map(function (tp, r) { var c = 0; for (var i = 0; i < tp.length; i++) if (cells.indexOf(tp[i]) >= 0) c += tw[r][i]; return c; }));
    } else this.ui.sparkBars([]);
    this.drawChart();
  };

  // Ground drape: the base canopy, tinted toward colour(c) by amount a(c).
  Discover.prototype.ground = function (colour, amount) {
    var s = this.s, g = s.grid, G = this.grid, T = T0(), self = this, C = new Array(G.NX * G.NY), E = new Float32Array(G.NX * G.NY);
    for (var j = 0; j < G.NY; j++) for (var i = 0; i < G.NX; i++) {
      var I = i - RING, J = j - RING, q = j * G.NX + i, b = this.base[q];
      if (I < 0 || J < 0 || I >= g.nx || J >= g.ny) { C[q] = b; continue; }
      var c = J * g.nx + I, a = amount(c);
      C[q] = a > 0 ? S.mix(b, colour(c), a) : b; E[q] = a * 0.35;
    }
    for (j = 0; j < G.NY - 1; j++) for (i = 0; i < G.NX - 1; i++) {
      [j * G.NX + i, j * G.NX + i + 1, (j + 1) * G.NX + i + 1, j * G.NX + i, (j + 1) * G.NX + i + 1, (j + 1) * G.NX + i].forEach(function (q) {
        var p = self.cpos[q], n = self.cnorm[q], c = C[q];
        T.p.push(p[0], p[1], p[2]); T.n.push(n[0], n[1], n[2]); T.c.push(c[0], c[1], c[2]); T.e.push(E[q]);
      });
    }
    return T;
  };

  // A floating sheet over the tenement for one evidence layer.
  Discover.prototype.sheet = function (values, lift) {
    var s = this.s, g = s.grid, T = T0(), F = { p: [], c: [] };
    var z = function (c) { return s.terrain[c] + lift; };
    for (var j = 0; j < g.ny - 1; j++) for (var i = 0; i < g.nx - 1; i++) {
      [j * g.nx + i, j * g.nx + i + 1, (j + 1) * g.nx + i + 1, j * g.nx + i, (j + 1) * g.nx + i + 1, (j + 1) * g.nx + i].forEach(function (c) {
        var x = g.x0 + (c % g.nx + 0.5) * g.cell, y = g.y0 + (Math.floor(c / g.nx) + 0.5) * g.cell, col = PAL.gold(values[c]);
        T.p.push(x, y, z(c)); T.n.push(0, 0, 1); T.c.push(col[0], col[1], col[2]); T.e.push(values[c] * values[c] * 0.5);
      });
    }
    var corners = [0, g.nx - 1, g.nx * g.ny - 1, g.nx * (g.ny - 1)];
    for (var k = 0; k < 4; k++) {
      var a = corners[k], b = corners[(k + 1) % 4], pa = this.xy(a), pb = this.xy(b);
      F.p.push(pa[0], pa[1], z(a), pb[0], pb[1], z(b)); F.c.push(0.9, 0.85, 0.7, 0.9, 0.85, 0.7);
    }
    return { T: T, F: F };
  };

  // Shears, the forest reserve, collars, soil samples, target and sample beacons.
  Discover.prototype.overlays = function () {
    var s = this.s, st = this.st, self = this;
    var drape = function (L, a, b, lift, col, steps) {
      for (var i = 0; i < steps; i++) {
        var f0 = i / steps, f1 = (i + 1) / steps, p0 = [M.lerp(a[0], b[0], f0), M.lerp(a[1], b[1], f0)], p1 = [M.lerp(a[0], b[0], f1), M.lerp(a[1], b[1], f1)];
        L.p.push(p0[0], p0[1], self.zAt(p0[0], p0[1]) + lift, p1[0], p1[1], self.zAt(p1[0], p1[1]) + lift); L.c.push(col[0], col[1], col[2], col[0], col[1], col[2]);
      }
    };
    var Ls = { p: [], c: [] }, Lr = { p: [], c: [] };
    s.shears.forEach(function (sh) { for (var o = -1; o <= 1; o += 2) drape(Ls, [sh.a[0] + o * 3, sh.a[1]], [sh.b[0] + o * 3, sh.b[1]], 4, [0.92, 0.9, 0.84], 120); });
    for (var i = 0; i < s.nogo.length; i++) drape(Lr, s.nogo[i], s.nogo[(i + 1) % s.nogo.length], 5, PAL.fail, 40);
    st.mesh('shears', null, Ls, {}); st.mesh('nogo', null, Lr, {});
    var C = T0(); s.collars.forEach(function (c) { var z = self.zAt(c[0], c[1]); box(C, c[0] - 6, c[1] - 6, z - 1, c[0] + 6, c[1] + 6, z + 2, PAL.concrete); cylinder(C, [c[0], c[1], z], [c[0], c[1], z + 22], 1.8, PAL.paint, 6); });
    st.mesh('collars', C, null, { rough: 0.7 });
    var So = { p: [], c: [], s: [] }; s.soil.forEach(function (c) { So.p.push(c[0], c[1], self.zAt(c[0], c[1]) + 3); So.c.push(0.55, 0.62, 0.7); So.s.push(14); });
    st.glow('soil', So, { gain: 0.7 });
    var Bt = T0(), Bn = T0(), Gt = { p: [], c: [], s: [] }, Gn = { p: [], c: [], s: [] };
    s.targets.forEach(function (t) { var z = self.zAt(t.x, t.y); cylinder(Bt, [t.x, t.y, z], [t.x, t.y, z + 280], 7, PAL.gold(0.95), 10, 1, false, 1); Gt.p.push(t.x, t.y, z + 4); Gt.c.push(1, 0.8, 0.4); Gt.s.push(170); Gt.p.push(t.x, t.y, z + 280); Gt.c.push(1, 0.85, 0.5); Gt.s.push(60); });
    s.next.forEach(function (p) { var z = self.zAt(p.x, p.y); cylinder(Bn, [p.x, p.y, z], [p.x, p.y, z + 150], 6, PAL.action, 10, 1, false, 1); Gn.p.push(p.x, p.y, z + 4); Gn.c.push(0.3, 0.8, 0.95); Gn.s.push(120); });
    st.mesh('targets', Bt, null, { lit: false, emis: 1.4, shadow: false }); st.glow('tglow', Gt, { gain: 1 });
    st.mesh('next', Bn, null, { lit: false, emis: 1.4, shadow: false }); st.glow('nglow', Gn, { gain: 1 });
  };

  Discover.prototype.surface = function () {
    var s = this.s, what = this.ui.val('colour');
    if (what === 'mean') return { c: function (c) { return PAL.gold(s.map.mean[c]); }, a: function (c) { return 0.25 + 0.75 * s.map.mean[c]; }, key: ['Prospectivity score', PAL.gold, 'low', 'high'] };
    if (what === 'sd') { var mx = Math.max.apply(null, s.map.sd) || 1; return { c: function (c) { return DOUBT(s.map.sd[c] / mx); }, a: function (c) { return 0.3 + 0.7 * s.map.sd[c] / mx; }, key: ['Uncertainty of the score', DOUBT, 'sure', 'unsure'] }; }
    return { c: function (c) { return PAL.gold(s.map.p_top[c]); }, a: function (c) { return 0.15 + 0.85 * s.map.p_top[c]; }, key: ['Chance of being a target', PAL.gold, '0%', '100%'] };
  };

  Discover.prototype.update = function () {
    var s = this.s; if (!s) return;
    var st = this.st, ui = this.ui, mode = ui.val('mode'), t = +ui.t.value, self = this, g = s.grid, L = s.layers;
    if (st.ex !== ui.val('ex')) { st.ex = ui.val('ex'); st.shDirty = true; }
    if (mode === 'stack') {
      var u = t / 100, sf = this.surface(), ease = u * u * (3 - 2 * u);
      st.mesh('ground', this.ground(sf.c, function (c) { return sf.a(c) * ease; }), null, { rough: 0.9, tex: 1, emis: 1 });
      var wmax = Math.max.apply(null, L.map(function (l) { return l.weight; }).concat([0.01]));
      L.forEach(function (l, k) {
        var lift = (L.length - k) * 110 * (1 - ease) + 6, lb = self.sheetLabels[k];
        if (u >= 0.97) { st.show('sheet' + k, false); lb.visible = false; return; }
        var sh = self.sheet(l.values, lift), a = (0.14 + 0.4 * l.weight / wmax) * (1 - ease * 0.9);
        st.mesh('sheet' + k, sh.T, sh.F, { alpha: Math.max(a, 0.05), lit: false, emis: 0.8, shadow: false, order: -lift });
        st.show('sheet' + k, true);
        lb.visible = true; lb.at = [g.x0, g.y0, s.terrain[0] + lift]; lb.el.textContent = l.label + ' × ' + l.weight.toFixed(1);
      });
      st.show('tops', false);
      ui.legendRamp(sf.key[0], sf.key[1], sf.key[2], sf.key[3]);
      ui.tl.textContent = u >= 0.97 ? 'merged' : Math.round(u * 100) + '% merged';
    } else {
      L.forEach(function (_, k) { st.show('sheet' + k, false); self.sheetLabels[k].visible = false; });
      var cnt = new Float64Array(g.nx * g.ny);
      for (var r = 0; r < t; r++) { var tp = this.tops[r], tw = this.topW[r]; for (var i = 0; i < tp.length; i++) cnt[tp[i]] += tw[i]; }
      this.cnt = cnt;
      st.mesh('ground', this.ground(function (c) { return PAL.gold(t ? cnt[c] / t : 0); }, function (c) { return t ? 0.15 + 0.85 * cnt[c] / t : 0; }), null, { rough: 0.9, tex: 1, emis: 1 });
      var B = T0();
      if (t > 0) {
        var tp2 = this.tops[t - 1], tw2 = this.topW[t - 1];
        // A cell that only shares a tied place stands lower, by its share.
        for (i = 0; i < tp2.length; i++) { var c = tp2[i], p = this.xy(c), z = s.terrain[c], h = g.cell / 2 - 4; box(B, p[0] - h, p[1] - h, z, p[0] + h, p[1] + h, z + 26 * tw2[i], PAL.gold(0.9), 0.6, true); }
      }
      st.mesh('tops', B, null, { metal: 0.6, rough: 0.35, emis: 1 }); st.show('tops', true);
      ui.legendRamp('Share of calls this ground is on top', PAL.gold, '0%', '100%');
      ui.tl.textContent = t ? 'call ' + t + ' / ' + this.tops.length : 'no calls yet';
    }
    st.show('shears', ui.val('l_shears')); st.show('nogo', ui.val('l_nogo')); st.show('collars', ui.val('l_collars'));
    st.show('soil', ui.val('l_soil')); st.show('targets', ui.val('l_targets')); st.show('tglow', ui.val('l_targets'));
    st.show('next', ui.val('l_next')); st.show('nglow', ui.val('l_next'));
    var inTop = function (cell, r) { var tp = self.tops[r]; for (var i = 0; i < tp.length; i++) if (tp[i] === cell) return self.topW[r][i] === 1; return false; };
    this.tLabels.forEach(function (x) {
      x.l.visible = ui.val('l_targets');
      x.l.el.classList.toggle('hot', mode === 'draws' && t > 0 && inTop(x.t.cell, t - 1));
    });
    this.nLabels.forEach(function (l) { l.visible = ui.val('l_next'); });
    st.dirty = true; st.shDirty = true;
    this.tell(mode, t);
    ui.sparkMark(mode === 'stack' ? t / 2 : t);
    this.markChart(mode, t);
  };

  Discover.prototype.tell = function (mode, t) {
    var s = this.s, ui = this.ui, L = s.layers, T = s.targets[0], pct = function (v) { return Math.round(v * 100) + '%'; }, txt, sub;
    var share = Math.round(s.top_share * 100), sure = s.targets.filter(function (x) { return x.p_top >= 0.95; }).length;
    var untested = s.targets.filter(function (x) { return !x.tested; }).length;
    if (mode === 'stack') {
      ui.kpi([[s.targets.length, 'targets'], [sure + '<small style="font-size:12px;color:#8d959e"> / ' + s.targets.length + '</small>', 'sure either way', 'gold'], [untested, 'not yet drilled', 'cyan']]);
      if (t < 5) { var kinds = (['No', 'One', 'Two', 'Three', 'Four', 'Five', 'Six', 'Seven', 'Eight'][L.length] || L.length) + ' kinds of evidence'; sub = kinds + ', each scored 0 to 1.'; txt = kinds + ' hang over the 4 × 3 km tenement, each scored from 0 (dark) to 1 (bright gold): ' + L.map(function (l) { return l.label.toLowerCase() + ' (weight ' + l.weight.toFixed(1) + ')'; }).join(', ') + '. The more solid a sheet, the more it counts. Press play to settle them onto the ground.'; }
      else if (t < 97) { sub = 'Settling the sheets onto the ground…'; txt = 'Merging: every spot on the ground takes the weighted average of the sheets above it, so a place bright in heavily weighted layers ends up glowing gold on the map.'; }
      else { sub = 'Gold where gold is likely; beacons mark the targets.'; txt = 'The combined map, draped over the forest. ' + (T ? 'Target 1 (' + T.rock.toLowerCase() + ', ' + (T.tested ? 'already drilled' : 'not yet drilled') + ') has a ' + pct(T.p_top) + ' chance of being in the top ' + share + '% of the ground. ' : '') + this.doubt() + 'The ' + s.next.length + ' cyan beacons are where one more soil sample would settle the most doubt. White posts are drill collars; the red line is the forest reserve, which scores nothing.'; }
    } else {
      var n = this.tops.length, c = T && t ? this.cnt[T.cell] : 0, self = this;
      var unsure = s.targets.filter(function (x) { return x.p_top > 0.05 && x.p_top < 0.95; });
      ui.kpi([[t + '<small style="font-size:12px;color:#8d959e"> / ' + n + '</small>', 'judgement calls'], [t ? pct(c / t) : '–', 'T1 on top', 'gold'], [unsure.length, 'flip with weights', unsure.length ? 'warn' : '']]);
      if (t === 0) { sub = 'Nobody knows the right weights.'; txt = 'Nobody knows the right weights. The engine draws them ' + n + ' times, each within the doubt you set on every weight, and asks each time which ' + share + '% of the ground comes out on top. Press play to watch.'; }
      else {
        var w = this.drawW[t - 1];
        sub = 'Call ' + t + ': the raised gold is the top ' + share + '% under these weights.';
        txt = 'Judgement call ' + t + ' of ' + n + ': ' + L.map(function (l, i) { return l.label.toLowerCase() + ' ' + w[i].toFixed(1); }).join(', ') + '. The raised gold squares are the top ' + share + '% under these weights; the ground glows where it has come out on top most often. ' +
          (T ? 'Target 1 has been on top in ' + Math.round(c) + ' of ' + t + ' calls (' + pct(c / t) + ').' : '');
        if (unsure.length) txt += ' ' + unsure.map(function (x) { return 'T' + x.rank + ' ' + Math.round(self.cnt[x.cell]) + '/' + t; }).join(', ') + ': these flip with the weights.';
        if (t === n) txt += ' After every call the counts are the engine’s own chance-of-a-target map, the same map the targets were ranked on.';
      }
    }
    ui.say(sub, txt);
  };

  Discover.prototype.doubt = function () {
    var T = this.s.targets, sure = T.filter(function (x) { return x.p_top >= 0.95; }), unsure = T.filter(function (x) { return x.p_top < 0.95; });
    if (!unsure.length) return 'Every target stays on top whatever the weights. ';
    return sure.length + ' of ' + T.length + ' targets stay on top whatever the weights; ' + unsure.map(function (x) { return 'T' + x.rank + ' (' + Math.round(x.p_top * 100) + '%)'; }).join(' and ') + ' depend' + (unsure.length === 1 ? 's' : '') + ' on how much you trust each layer. ';
  };

  Discover.prototype.drawChart = function () {
    var s = this.s, mode = this.ui.val('mode'), c = this.root.querySelector('.tchart'), W = c.clientWidth || 400, H = 130, h;
    h = '<svg viewBox="0 0 ' + W + ' ' + H + '" width="100%" height="' + H + '">';
    if (mode === 'stack') {
      var L = s.layers, mx = Math.max.apply(null, L.map(function (l) { return l.weight + l.sd; }).concat([0.1])), bh = (H - 18) / L.length;
      L.forEach(function (l, i) {
        var y = i * bh + 1, w = (W - 140) * l.weight / mx, e = (W - 140) * l.sd / mx;
        h += '<text x="0" y="' + (y + bh * 0.62) + '" class="tl">' + l.label + '</text><rect class="tb on" x="138" y="' + (y + 2) + '" rx="2" width="' + Math.max(w, 1) + '" height="' + (bh - 7) + '"/>' +
          '<line x1="' + (138 + w - e) + '" x2="' + (138 + w + e) + '" y1="' + (y + bh / 2 - 1) + '" y2="' + (y + bh / 2 - 1) + '" stroke="#e6e9ed" stroke-width="1.5"/>';
      });
      h += '<text x="138" y="' + (H - 2) + '" class="tl">weight, with the doubt the draws use</text>';
    } else {
      var T = s.targets, bw = (W - 4) / Math.max(T.length, 1);
      T.forEach(function (t, i) {
        var y = H - 18 - t.p_top * (H - 26);
        h += '<rect class="tb tg" data-i="' + i + '" x="' + (i * bw + 4) + '" y="' + (H - 18) + '" rx="2" width="' + (bw - 8) + '" height="0"/>' +
          '<line x1="' + (i * bw + 2) + '" x2="' + (i * bw + bw - 2) + '" y1="' + y + '" y2="' + y + '" stroke="#e6e9ed" stroke-dasharray="3 2"/>' +
          '<text x="' + (i * bw + bw / 2) + '" y="' + (H - 4) + '" class="tl" text-anchor="middle">T' + t.rank + '</text>';
      });
    }
    c.innerHTML = h + '</svg>';
  };

  Discover.prototype.markChart = function (mode, t) {
    if (mode !== 'draws') return;
    var s = this.s, H = 130, self = this;
    this.root.querySelectorAll('.tchart .tg').forEach(function (r) {
      var tg = s.targets[+r.dataset.i], p = t ? self.cnt[tg.cell] / t : 0, hh = p * (H - 26);
      r.setAttribute('y', H - 18 - hh); r.setAttribute('height', hh); r.setAttribute('class', 'tb tg on');
    });
  };

  Discover.prototype.onControl = function (e) {
    var n = e.target.name;
    if (!n || !this.s) return;
    if (WEIGHTS.indexOf(n) >= 0) { if (e.type === 'change') { this.load(); this.syncForm(n, e.target.value); } return; }
    if (e.type === 'change' && n !== 'mode') return;
    if (n === 'mode') { this.player.stop(); this.ui.t.value = 0; this.resetTime(); }
    this.update();
  };

  // Keep the detailed map further down on the same weights.
  Discover.prototype.syncForm = function (n, v) {
    var f = document.querySelector('form.live[action="/discovery"]'), el = f && f.querySelector('[name=' + n + ']');
    if (!el) return;
    el.value = v; var o = el.parentElement.querySelector('output'); if (o) o.value = v;
    el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true }));
  };

  // Hover: march the ray until it passes below the ground.
  Discover.prototype.hover = function (ray, x, y) {
    var s = this.s; if (!s) return;
    var g = s.grid, o = ray.o, d = ray.d, hit = null, ui = this.ui;
    for (var k = 0, step = 10; k < 4000; k++) {
      var p = [o[0] + d[0] * k * step, o[1] + d[1] * k * step, o[2] + d[2] * k * step];
      if (p[0] >= g.x0 && p[1] >= g.y0 && p[0] < g.x0 + g.nx * g.cell && p[1] < g.y0 + g.ny * g.cell && p[2] <= this.zAt(p[0], p[1])) { hit = p; break; }
      if (p[2] < -500) break;
    }
    if (!hit) { ui.hideTip(); return; }
    var i = Math.floor((hit[0] - g.x0) / g.cell), j = Math.floor((hit[1] - g.y0) / g.cell), c = j * g.nx + i, t = +ui.t.value;
    var tgt = s.targets.filter(function (q) { return q.cell === c; })[0];
    var rows = s.layers.map(function (l) { return '<span style="color:#aab1ba">' + l.label + '</span> ' + l.values[c].toFixed(2); }).join('<br>');
    ui.showTip((tgt ? '<b>Target ' + tgt.rank + (tgt.tested ? ' · drilled' : ' · not drilled') + '</b><br>' : '') + '<b>' + Math.round(s.map.p_top[c] * 100) + '% chance of a target</b><br>' + s.rocks[s.rock[c]] + ', ' + Math.round(hit[0]) + ' E ' + Math.round(hit[1]) + ' N<br>' + rows +
      '<br>score ' + s.map.mean[c].toFixed(2) + ' ± ' + s.map.sd[c].toFixed(2) + (ui.val('mode') === 'draws' && t ? '<br>on top in ' + Math.round(this.cnt[c]) + ' of ' + t + ' calls so far' : ''), x, y);
  };

  document.querySelectorAll('[data-view=discover]').forEach(function (el) { new Discover(el); });
})();
