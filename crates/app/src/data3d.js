// Mine Deck: the Data centre on the shared stage. Every assay in its place
// down its hole, under a cleared drill pad seen through like glass, replayed
// batch by batch in the order the lab reported them, with each batch's
// standards and blanks plotted as they come in. A batch whose controls fail
// lights up red in the ground. Numbers and verdicts come from
// /data/scene.json (E3 QA/QC); the land around the drilled area is drawn for
// context only.
(function () {
  'use strict';
  var S = window.MineStage;
  if (!S) return;
  var PAL = S.PAL, M = S.m, T0 = S.T0, cylinder = S.cylinder;
  var QA = { pass: [0.55, 0.6, 0.66], warn: PAL.warn, fail: PAL.fail };
  var HEX = { pass: '#c8ced5', warn: '#f0a83a', fail: '#ff5a4e' };
  var CELL = 20, RING = 30;

  function DataScene(root) {
    this.root = root;
    this.ui = new S.UI(root);
    this.st = new S.Stage(root.querySelector('.view'));
    if (!this.st.ok) { this.ui.say('', 'This browser has no WebGL, so the 3-D view cannot draw.'); this.ui.ready(); return; }
    var self = this, ui = this.ui;
    root.addEventListener('input', function (e) { if (e.target.name && self.s) self.update(); });
    root.addEventListener('change', function (e) { if (e.target.name === 'colour' && self.s) self.update(); });
    this.player = ui.player(function () { self.update(); }, function (t) {
      var b = self.s.batches[t - 1];
      return b.verdict === 'fail' ? 3200 : b.verdict === 'warn' ? 1300 : 320;
    });
    this.st.onhover = function (ray, x, y) { self.hover(ray, x, y); };
    this.st.spinOn = true;
    ui.say('Reading the tables…');
    fetch('/data/scene.json' + location.search).then(function (r) { return r.json(); }).then(function (s) {
      self.s = s; self.build(); self.update(); ui.ready();
      setTimeout(function () { if (!self.st.touched) self.player.start(); }, 2800);
    });
  }

  DataScene.prototype.build = function () {
    var s = this.s, st = this.st, self = this;
    this.bi = {}; s.batches.forEach(function (b, k) { self.bi[b.name] = k; b.holes = {}; b.gm = 0; });
    var xs = [], ys = [], zs = [];
    s.holes.forEach(function (h) { h.trace.forEach(function (p) { xs.push(p[0]); ys.push(p[1]); zs.push(p[2]); }); });
    s.assays.forEach(function (a) { var b = s.batches[self.bi[a[2]]]; if (b) { b.holes[s.holes[a[0]].id] = 1; b.gm += (a[7] || 0) * (a[4] - a[3]); } });
    var lo = function (a) { return Math.min.apply(null, a); }, hi = function (a) { return Math.max.apply(null, a); };
    var box = [[lo(xs) - 60, lo(ys) - 60, lo(zs)], [hi(xs) + 60, hi(ys) + 60, hi(zs)]];
    this.pad = box;
    st.ex = this.ui.val('ex');
    st.frameBox(box[0], box[1], { yaw: -0.5, pitch: 0.36, zoom: 0.86 });
    st.bounds = [[box[0][0] - RING * CELL, box[0][1] - RING * CELL, box[0][2]], [box[1][0] + RING * CELL, box[1][1] + RING * CELL, box[1][2] + 80]];
    st.fog = 0.0003;
    // Ground from the collars (inverse distance), carried out into hills.
    var col = s.holes.map(function (h) { return h.trace[0]; });
    var zg = function (x, y) {
      var w = 0, z = 0;
      col.forEach(function (c) { var d = Math.max(Math.hypot(c[0] - x, c[1] - y), 5), k = 1 / (d * d); w += k; z += k * c[2]; });
      var cx = M.clamp(x, box[0][0], box[1][0]), cy = M.clamp(y, box[0][1], box[1][1]), out = Math.hypot(x - cx, y - cy);
      return z / w + (S.fbm(x / 400, y / 400) - 0.45) * 80 * Math.min(1, out / 250);
    };
    this.zg = zg;
    var nx = Math.ceil((box[1][0] - box[0][0]) / CELL) + 2 * RING, ny = Math.ceil((box[1][1] - box[0][1]) / CELL) + 2 * RING;
    var X = function (i) { return box[0][0] + (i - RING) * CELL; }, Y = function (j) { return box[0][1] + (j - RING) * CELL; };
    var Z = [], N = [];
    for (var j = 0; j <= ny; j++) for (var i = 0; i <= nx; i++) Z.push(zg(X(i), Y(j)));
    var z = function (i, j) { return Z[Math.max(0, Math.min(ny, j)) * (nx + 1) + Math.max(0, Math.min(nx, i))]; };
    for (j = 0; j <= ny; j++) for (i = 0; i <= nx; i++) N.push(M.norm([-(z(i + 1, j) - z(i - 1, j)) / (2 * CELL), -(z(i, j + 1) - z(i, j - 1)) / (2 * CELL), 1]));
    var F = T0(), P = T0();
    for (j = 0; j < ny; j++) for (i = 0; i < nx; i++) {
      var Q = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]], inPad = i >= RING && j >= RING && i < nx - RING && j < ny - RING;
      S.quad4(inPad ? P : F, Q.map(function (q) { return [X(q[0]), Y(q[1]), z(q[0], q[1])]; }), Q.map(function (q) { return N[q[1] * (nx + 1) + q[0]]; }),
        Q.map(function (q) { return inPad ? M.scl([0.36, 0.25, 0.18], 0.9 + 0.2 * S.fbm(X(q[0]) / 30, Y(q[1]) / 30)) : S.forest(X(q[0]), Y(q[1]), 0); }));
    }
    st.mesh('forest', F, null, { rough: 0.9, tex: 1 });
    // The ground under the pad, cut open like a block diagram: the far walls
    // show the weathering profile (laterite, saprolite, fresh rock).
    var W = T0(), floor = box[0][2] - 25, x0 = X(RING), x1 = X(nx - RING), y0 = Y(RING), y1 = Y(ny - RING);
    var strat = function (d) { return d < 12 ? PAL.laterite : d < 20 ? S.mix(PAL.laterite, PAL.saprolite, (d - 12) / 8) : d < 40 ? PAL.saprolite : d < 55 ? S.mix(PAL.saprolite, PAL.rock, (d - 40) / 15) : PAL.freshRock; };
    var wq = function (a, b, c, d, col, inward) {
      var n = M.cross(M.sub(b, a), M.sub(c, a));
      if (M.dot(n, inward) < 0) S.quad(W, a, d, c, b, col); else S.quad(W, a, b, c, d, col);
    };
    [[[x0, y0], [x1, y0], [0, 1, 0]], [[x1, y0], [x1, y1], [-1, 0, 0]], [[x1, y1], [x0, y1], [0, -1, 0]], [[x0, y1], [x0, y0], [1, 0, 0]]].forEach(function (e) {
      for (var k = 0; k < 24; k++) {
        var pa = [M.lerp(e[0][0], e[1][0], k / 24), M.lerp(e[0][1], e[1][1], k / 24)], pb = [M.lerp(e[0][0], e[1][0], (k + 1) / 24), M.lerp(e[0][1], e[1][1], (k + 1) / 24)];
        var za = zg(pa[0], pa[1]), zb = zg(pb[0], pb[1]);
        for (var b = 0; b < 12; b++) {
          var f0 = b / 12, f1 = (b + 1) / 12, a0 = M.lerp(za, floor, f0), a1 = M.lerp(za, floor, f1), b0 = M.lerp(zb, floor, f0), b1 = M.lerp(zb, floor, f1);
          wq([pa[0], pa[1], a0], [pb[0], pb[1], b0], [pb[0], pb[1], b1], [pa[0], pa[1], a1], M.scl(strat((za + zb) / 2 - (a0 + a1 + b0 + b1) / 4 + 0), 0.8), e[2]);
        }
      }
    });
    wq([x0, y0, floor], [x1, y0, floor], [x1, y1, floor], [x0, y1, floor], M.scl(PAL.freshRock, 0.7), [0, 0, 1]);
    st.mesh('earth', W, null, { rough: 0.95, tex: 2, cull: true, shadow: false });
    st.mesh('pad', P, null, { rough: 0.95, alpha: 0.2, shadow: false, order: 5 });
    // Hole traces and collar pads.
    var L = { p: [], c: [] }, C = T0();
    s.holes.forEach(function (h) {
      for (var i = 1; i < h.trace.length; i++) { var a = h.trace[i - 1], b = h.trace[i]; L.p.push(a[0], a[1], a[2], b[0], b[1], b[2]); L.c.push(0.62, 0.66, 0.7, 0.62, 0.66, 0.7); }
      var c = h.trace[0]; S.box(C, c[0] - 3, c[1] - 3, c[2] - 0.3, c[0] + 3, c[1] + 3, c[2] + 0.6, PAL.concrete); cylinder(C, [c[0], c[1], c[2]], [c[0], c[1], c[2] + 3], 0.6, PAL.steel, 6);
    });
    st.mesh('traces', null, L, {}); st.mesh('collars', C, null, { rough: 0.8 });
    st.clearLabels();
    this.hl = s.holes.map(function (h) { return st.label(h.id, [h.trace[0][0], h.trace[0][1], h.trace[0][2] + 8], 'dim'); });
    var t = this.ui.t; t.max = s.batches.length; t.value = 0;
    this.ui.sparkBars(s.batches.map(function (b) { return b.assays; }), s.batches.map(function (b) { return b.verdict === 'fail' ? 'bad' : b.verdict === 'warn' ? 'warn' : ''; }));
  };

  DataScene.prototype.update = function () {
    var s = this.s; if (!s) return;
    var st = this.st, ui = this.ui, t = +ui.t.value, mode = ui.val('colour'), hold = ui.val('hold'), self = this;
    if (st.ex !== ui.val('ex')) { st.ex = ui.val('ex'); st.shDirty = true; }
    var A = T0(), H = T0(), G = { p: [], c: [], s: [] };
    this.shown = [];
    var n = 0, inFail = 0, gm = 0, gmFail = 0;
    s.assays.forEach(function (a) {
      var k = self.bi[a[2]];
      if (k === undefined || k >= t) return;
      var b = s.batches[k], v = b.verdict, g = a[7] === null ? 0 : a[7], len = a[4] - a[3];
      n++; gm += g * len;
      if (v === 'fail') { inFail++; gmFail += g * len; }
      if (hold && v === 'fail') return;
      var latest = k === t - 1, col = mode === 'grade' ? PAL.grade(g) : QA[v];
      var r = latest ? 6 : v === 'pass' && mode === 'qa' ? 2.6 : 4;
      var e = latest ? 0.7 : mode === 'grade' ? Math.min(1, Math.max(0, (g - 2) / 4)) : v === 'fail' ? 0.8 : v === 'warn' ? 0.3 : 0;
      cylinder(latest ? H : A, a[5], a[6], r, col, 8, e, false);
      if (latest && (mode === 'qa' ? v !== 'pass' : g > 1)) { var m = M.scl(M.add(a[5], a[6]), 0.5); G.p.push(m[0], m[1], m[2]); var gc = mode === 'qa' ? QA[v] : PAL.grade(g); G.c.push(gc[0], gc[1], gc[2]); G.s.push(40); }
      self.shown.push([a, r + 2]);
    });
    st.mesh('assays', A, null, { rough: 0.55, emis: 1, receive: false });
    st.mesh('latest', H, null, { rough: 0.4, emis: 1.2, receive: false });
    st.glow('flare', G, { gain: 0.8 });
    this.hl.forEach(function (l) { l.visible = ui.val('labels'); });
    st.dirty = true; st.shDirty = true;
    if (mode === 'grade') ui.legendRamp('Gold grade, g/t', PAL.gold, '0.1', '10');
    else ui.legendSw('Lab check of the batch', [[QA.pass, 'passed'], [QA.warn, 'warned'], [QA.fail, 'failed']]);
    ui.sparkMark(t);
    this.counts = { n: n, inFail: inFail, gm: gm, gmFail: gmFail };
    this.tell(t);
    this.drawChart(t);
  };

  DataScene.prototype.tell = function (t) {
    var s = this.s, c = this.counts, N = s.batches.length, ui = this.ui, txt, sub;
    var bad = s.batches.slice(0, t).filter(function (b) { return b.verdict === 'fail'; }).length;
    var warn = s.batches.slice(0, t).filter(function (b) { return b.verdict === 'warn'; }).length;
    var share = c.gm > 0 ? c.gmFail / c.gm : 0;
    ui.tl.textContent = t ? 'batch ' + t + ' / ' + N : 'nothing back yet';
    ui.kpi([[c.n.toLocaleString(), 'assays back'], [bad, 'batches failed', bad ? 'bad' : ''], [(Math.round(share * 1000) / 10) + '%', 'of the gold in them', share > 0 ? 'bad' : '']]);
    if (t === 0) { sub = 'Samples go to the lab; nothing has come back.'; txt = s.assays.length.toLocaleString() + ' gold assays from ' + s.holes.length + ' holes went to the lab in ' + N + ' batches, each with standards (samples of known grade) and blanks (samples with no gold) slipped in. Press play to watch the results come back in the order the lab reported them.'; }
    else {
      var b = s.batches[t - 1], holes = Object.keys(b.holes);
      sub = 'Batch ' + b.name + (b.verdict === 'pass' ? ': every control within limits.' : b.verdict === 'fail' ? ': failed. Hold these numbers back.' : ': a warning. Usable, but watch the next ones.');
      txt = 'Batch ' + b.name + ' (' + b.assays + ' assays' + (holes.length ? ' from ' + holes.join(', ') : '') + '): ';
      txt += b.verdict === 'pass' ? 'every control within limits. ' : b.reasons.join('; ') + '. ' + (b.verdict === 'fail' ? 'Hold these numbers back and have the batch re-assayed. ' : 'Usable, but watch the next batches. ');
      txt += 'So far ' + t + ' of ' + N + ' batches, ' + c.n.toLocaleString() + ' assays: ' + bad + ' failed, ' + warn + ' warned. ' + (c.gm > 0 ? Math.round(share * 1000) / 10 + '% of the gold (gram-metres) reported so far sits in failed batches.' : '');
    }
    ui.say(sub, txt);
  };

  // Standards as z-scores and blanks as multiples of detection, in lab order.
  DataScene.prototype.drawChart = function (t) {
    var s = this.s, c = this.root.querySelector('.qchart'), W = c.clientWidth || 400, lim = s.limits, H1 = 110, H2 = 56, P = 28;
    var crm = [], bl = [];
    s.batches.forEach(function (b, k) {
      b.crm.forEach(function (x) { crm.push([k, x[1], x[2], x[0]]); });
      b.blanks.forEach(function (x) { bl.push([k, x[0], x[1]]); });
    });
    var X = function (i, n) { return P + (W - P - 4) * i / Math.max(n - 1, 1); };
    var zmax = lim.fail + 1.5, Yz = function (z) { return 14 + (H1 - 20) * (1 - (Math.max(-zmax, Math.min(zmax, z)) + zmax) / (2 * zmax)); };
    var h = '<svg viewBox="0 0 ' + W + ' ' + (H1 + H2 + 14) + '" width="100%" height="' + (H1 + H2 + 14) + '">';
    [[0, '#5d6670', '0'], [lim.warn, HEX.warn, '4 4'], [-lim.warn, HEX.warn, '4 4'], [lim.fail, HEX.fail, '4 4'], [-lim.fail, HEX.fail, '4 4']].forEach(function (l) {
      h += '<line x1="' + P + '" x2="' + (W - 4) + '" y1="' + Yz(l[0]) + '" y2="' + Yz(l[0]) + '" stroke="' + l[1] + '" stroke-dasharray="' + l[2] + '" stroke-opacity=".6"/>';
    });
    h += '<text x="0" y="' + (Yz(lim.fail) + 4) + '" class="tl">+' + lim.fail + '</text><text x="0" y="' + (Yz(-lim.fail) + 4) + '" class="tl">−' + lim.fail + '</text>';
    crm.forEach(function (p, i) {
      if (p[0] >= t) return;
      h += '<circle cx="' + X(i, crm.length) + '" cy="' + Yz(p[1]) + '" r="' + (p[0] === t - 1 ? 4 : 2.3) + '" fill="' + HEX[p[2]] + '"><title>' + p[3] + ' in ' + s.batches[p[0]].name + ': ' + p[1] + ' SD</title></circle>';
    });
    h += '<text x="' + P + '" y="8" class="tl">standards: SD from the certified value, in lab order</text>';
    var bmax = Math.max(lim.blank * 2, 4), Yb = function (x) { return H1 + 6 + (H2 - 12) * (1 - Math.min(x, bmax) / bmax); };
    h += '<line x1="' + P + '" x2="' + (W - 4) + '" y1="' + Yb(lim.blank) + '" y2="' + Yb(lim.blank) + '" stroke="' + HEX.fail + '" stroke-dasharray="4 4" stroke-opacity=".6"/>';
    bl.forEach(function (p, i) {
      if (p[0] >= t) return;
      h += '<circle cx="' + X(i, bl.length) + '" cy="' + Yb(p[1]) + '" r="' + (p[0] === t - 1 ? 4 : 2.3) + '" fill="' + HEX[p[2]] + '"><title>blank in ' + s.batches[p[0]].name + ': ' + p[1] + '× detection</title></circle>';
    });
    h += '<text x="' + P + '" y="' + (H1 + H2 + 12) + '" class="tl">blanks, × detection limit (line: contamination)</text></svg>';
    c.innerHTML = h;
  };

  // Hover a sample: the closest assay the ray passes within reach of.
  DataScene.prototype.hover = function (ray, x, y) {
    var best = null, bd = Infinity, o = ray.o, d = ray.d, ex = this.st.ex;
    (this.shown || []).forEach(function (q) {
      var a = q[0], p = a[5], r = a[6];
      for (var k = 0; k <= 4; k++) {
        var f = k / 4, pt = [p[0] + (r[0] - p[0]) * f, p[1] + (r[1] - p[1]) * f, p[2] + (r[2] - p[2]) * f];
        var w = M.sub(pt, o), along = M.dot(w, d);
        if (along < 0) continue;
        var perp = M.sub(w, M.scl(d, along)), dist = Math.hypot(perp[0], perp[1], perp[2] * ex);
        if (dist < q[1] * 1.8 && along < bd) { bd = along; best = a; }
      }
    });
    if (!best) { this.ui.hideTip(); return; }
    var s = this.s, b = s.batches[this.bi[best[2]]];
    this.ui.showTip('<b>' + (best[7] === null ? 'no assay' : best[7].toFixed(3) + ' g/t') + '</b> · ' + best[1] + '<br>' + s.holes[best[0]].id + ', ' + best[3] + '–' + best[4] + ' m<br>batch ' + best[2] + ': <span style="color:' + HEX[b.verdict] + '">' + (b.verdict === 'pass' ? 'passed' : b.verdict === 'warn' ? 'warned' : 'failed') + '</span>' +
      (b.reasons.length ? '<br><span style="color:#aab1ba">' + b.reasons.join('<br>') + '</span>' : ''), x, y);
  };

  document.querySelectorAll('[data-view=data]').forEach(function (el) { new DataScene(el); });
})();
