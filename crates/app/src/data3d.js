// Mine Deck: the Data centre in 3-D. Every assay in its place down its hole,
// replayed batch by batch in the order the lab reported them, with each
// batch's standards and blanks plotted as they come in. A batch whose
// controls fail lights up the samples it touches. Numbers and verdicts come
// from /data/scene.json (E3 QA/QC).
(function () {
  'use strict';
  var D3 = window.MineDeck3D;
  if (!D3) return;
  var T0 = D3.T0, prism = D3.prism, gradeColour = D3.gradeColour, M = D3.m;
  var QA = { pass: [0.35, 0.68, 0.46], warn: [0.89, 0.63, 0.25], fail: [0.88, 0.3, 0.25] };
  var HEX = { pass: '#58b87a', warn: '#e2a03f', fail: '#e0604f' };

  function DataScene(root) {
    this.root = root;
    this.v = new D3.Viewer(root.querySelector('canvas'), root.querySelector('.hud'));
    this.ctl = root.querySelector('.ctl3d');
    this.story = root.querySelector('.story');
    this.chart = root.querySelector('.qchart');
    this.tip = root.querySelector('.tip');
    if (!this.v.ok) { this.story.textContent = 'This browser has no WebGL, so the 3-D view cannot draw.'; return; }
    var self = this;
    this.ctl.addEventListener('input', function (e) { self.onControl(e); });
    this.ctl.addEventListener('change', function (e) { self.onControl(e); });
    root.querySelector('.play').addEventListener('click', function () { self.togglePlay(); });
    this.v.onpick = function (ray) { self.pick(ray); };
    this.story.textContent = 'Reading the tables…';
    fetch('/data/scene.json' + location.search).then(function (r) { return r.json(); }).then(function (s) { self.s = s; self.build(); self.update(); self.v.spin(); });
  }

  DataScene.prototype.val = function (n) {
    var el = this.ctl.querySelector('[name=' + n + ']');
    if (!el) return null;
    if (el.type === 'checkbox') return el.checked;
    if (el.type === 'radio') return this.ctl.querySelector('[name=' + n + ']:checked').value;
    return parseFloat(el.value);
  };

  DataScene.prototype.build = function () {
    var s = this.s, v = this.v, self = this;
    this.bi = {}; s.batches.forEach(function (b, k) { self.bi[b.name] = k; b.holes = {}; b.gm = 0; });
    var xs = [], ys = [], zs = [];
    s.holes.forEach(function (h) { h.trace.forEach(function (p) { xs.push(p[0]); ys.push(p[1]); zs.push(p[2]); }); });
    this.totalGm = 0;
    s.assays.forEach(function (a) {
      var b = s.batches[self.bi[a[2]]], gm = (a[7] || 0) * (a[4] - a[3]);
      if (b) { b.holes[s.holes[a[0]].id] = 1; b.gm += gm; }
      self.totalGm += gm;
    });
    var lo = function (a) { return Math.min.apply(null, a); }, hi = function (a) { return Math.max.apply(null, a); };
    v.origin = [(lo(xs) + hi(xs)) / 2, (lo(ys) + hi(ys)) / 2, (lo(zs) + hi(zs)) / 2];
    v.target = [0, 0, 0]; v.dist = Math.max(hi(xs) - lo(xs), hi(ys) - lo(ys)) * 0.85 + 120; v.pitch = 0.42;
    // Hole traces, a ground grid at the collars, hole names.
    var L = { p: [], c: [] }, G = { p: [], c: [] };
    s.holes.forEach(function (h) {
      for (var i = 1; i < h.trace.length; i++) { var a = h.trace[i - 1], b = h.trace[i]; L.p.push(a[0], a[1], a[2], b[0], b[1], b[2]); L.c.push(0.55, 0.6, 0.66, 0.55, 0.6, 0.66); }
    });
    var zc = s.holes.reduce(function (a, h) { return a + h.trace[0][2]; }, 0) / Math.max(s.holes.length, 1);
    var x0 = lo(xs) - 80, x1 = hi(xs) + 80, y0 = lo(ys) - 80, y1 = hi(ys) + 80, st = 40;
    for (var x = Math.ceil(x0 / st) * st; x <= x1; x += st) { G.p.push(x, y0, zc, x, y1, zc); G.c.push(0.2, 0.28, 0.24, 0.2, 0.28, 0.24); }
    for (var y = Math.ceil(y0 / st) * st; y <= y1; y += st) { G.p.push(x0, y, zc, x1, y, zc); G.c.push(0.2, 0.28, 0.24, 0.2, 0.28, 0.24); }
    v.mesh('traces', null, L, {}); v.mesh('grid', null, G, {});
    v.labels.forEach(function (l) { l.el.remove(); }); v.labels = [];
    this.hl = s.holes.map(function (h) { return v.label(h.id, h.trace[0]); });
    var t = this.ctl.querySelector('[name=t]'); t.max = s.batches.length; t.value = 0; t.nextElementSibling.value = 0;
  };

  DataScene.prototype.update = function () {
    var s = this.s; if (!s) return;
    var v = this.v, t = this.val('t'), mode = this.val('colour'), hold = this.val('hold'), self = this;
    v.ex = this.val('ex');
    var A = T0(), H = T0();
    this.shown = [];
    var n = 0, inFail = 0, gm = 0, gmFail = 0;
    s.assays.forEach(function (a) {
      var k = self.bi[a[2]];
      if (k === undefined || k >= t) return;
      var b = s.batches[k], verdict = b.verdict, g = a[7] === null ? 0 : a[7];
      n++; gm += g * (a[4] - a[3]);
      if (verdict === 'fail') { inFail++; gmFail += g * (a[4] - a[3]); }
      if (hold && verdict === 'fail') return;
      var latest = k === t - 1, col = mode === 'grade' ? gradeColour(g) : QA[verdict];
      var r = latest ? 6 : verdict === 'pass' && mode === 'qa' ? 2.6 : 3.8;
      prism(latest ? H : A, a[5], a[6], r, latest && mode === 'qa' ? M.scl(col, 1.25) : col);
      self.shown.push([a, r + 1.5]);
    });
    v.mesh('assays', A, null, {}); v.mesh('latest', H, null, {});
    this.hl.forEach(function (l) { l.visible = self.val('labels'); });
    v.draw();
    this.counts = { n: n, inFail: inFail, gm: gm, gmFail: gmFail };
    this.tell(t);
    this.drawChart(t);
  };

  DataScene.prototype.tell = function (t) {
    var s = this.s, c = this.counts, N = s.batches.length, txt;
    var bad = s.batches.slice(0, t).filter(function (b) { return b.verdict === 'fail'; }).length;
    var warn = s.batches.slice(0, t).filter(function (b) { return b.verdict === 'warn'; }).length;
    if (t === 0) txt = s.assays.length.toLocaleString() + ' gold assays from ' + s.holes.length + ' holes went to the lab in ' + N + ' batches, each with standards (samples of known grade) and blanks (samples with no gold) slipped in. Press play to watch the results come back in the order the lab reported them.';
    else {
      var b = s.batches[t - 1], holes = Object.keys(b.holes);
      txt = 'Batch ' + b.name + ' (' + b.assays + ' assays' + (holes.length ? ' from ' + holes.join(', ') : '') + '): ';
      txt += b.verdict === 'pass' ? 'every control within limits. ' : b.reasons.join('; ') + '. ' + (b.verdict === 'fail' ? 'Hold these numbers back and have the batch re-assayed. ' : 'Usable, but watch the next batches. ');
      txt += 'So far ' + t + ' of ' + N + ' batches, ' + c.n.toLocaleString() + ' assays: ' + bad + ' failed, ' + warn + ' warned. ' +
        (c.gm > 0 ? Math.round(c.gmFail / c.gm * 1000) / 10 + '% of the gold (gram-metres) reported so far sits in failed batches.' : '');
    }
    this.story.textContent = txt;
  };

  // Standards as z-scores and blanks as multiples of detection, in lab order.
  DataScene.prototype.drawChart = function (t) {
    var s = this.s, c = this.chart, W = c.clientWidth || 300, lim = s.limits, H1 = 96, H2 = 50, P = 26;
    var crm = [], bl = [];
    s.batches.forEach(function (b, k) {
      b.crm.forEach(function (x) { crm.push([k, x[1], x[2], x[0]]); });
      b.blanks.forEach(function (x) { bl.push([k, x[0], x[1]]); });
    });
    var X = function (i, n) { return P + (W - P - 4) * i / Math.max(n - 1, 1); };
    var zmax = lim.fail + 1.5, Yz = function (z) { return 14 + (H1 - 20) * (1 - (Math.max(-zmax, Math.min(zmax, z)) + zmax) / (2 * zmax)); };
    var h = '<svg viewBox="0 0 ' + W + ' ' + (H1 + H2 + 14) + '" width="100%" height="' + (H1 + H2 + 14) + '">';
    [[0, '#8fa3bf', '0'], [lim.warn, '#e2a03f', '5 4'], [-lim.warn, '#e2a03f', '5 4'], [lim.fail, '#e0604f', '5 4'], [-lim.fail, '#e0604f', '5 4']].forEach(function (l) {
      h += '<line x1="' + P + '" x2="' + (W - 4) + '" y1="' + Yz(l[0]) + '" y2="' + Yz(l[0]) + '" stroke="' + l[1] + '" stroke-dasharray="' + l[2] + '" stroke-opacity=".7"/>';
    });
    h += '<text x="0" y="' + (Yz(lim.fail) + 4) + '" class="tl">+' + lim.fail + '</text><text x="0" y="' + (Yz(-lim.fail) + 4) + '" class="tl">−' + lim.fail + '</text>';
    crm.forEach(function (p, i) {
      if (p[0] >= t) return;
      var r = p[0] === t - 1 ? 4 : 2.3;
      h += '<circle cx="' + X(i, crm.length) + '" cy="' + Yz(p[1]) + '" r="' + r + '" fill="' + HEX[p[2]] + '"><title>' + p[3] + ' in ' + s.batches[p[0]].name + ': ' + p[1] + ' SD</title></circle>';
    });
    h += '<text x="' + P + '" y="8" class="tl">standards: SD from the certified value, in lab order</text>';
    var bmax = Math.max(lim.blank * 2, 4), Yb = function (x) { return H1 + 6 + (H2 - 12) * (1 - Math.min(x, bmax) / bmax); };
    h += '<line x1="' + P + '" x2="' + (W - 4) + '" y1="' + Yb(lim.blank) + '" y2="' + Yb(lim.blank) + '" stroke="#e0604f" stroke-dasharray="5 4" stroke-opacity=".7"/>';
    bl.forEach(function (p, i) {
      if (p[0] >= t) return;
      h += '<circle cx="' + X(i, bl.length) + '" cy="' + Yb(p[1]) + '" r="' + (p[0] === t - 1 ? 4 : 2.3) + '" fill="' + HEX[p[2]] + '"><title>blank in ' + s.batches[p[0]].name + ': ' + p[1] + '× detection</title></circle>';
    });
    h += '<text x="' + P + '" y="' + (H1 + H2 + 12) + '" class="tl">blanks, × detection limit (line: contamination)</text></svg>';
    c.innerHTML = h;
  };

  DataScene.prototype.onControl = function (e) {
    var out = e.target.nextElementSibling;
    if (out && out.tagName === 'OUTPUT') out.value = e.target.value;
    this.update();
  };

  DataScene.prototype.togglePlay = function () {
    var self = this, t = this.ctl.querySelector('[name=t]'), btn = this.root.querySelector('.play');
    if (this.timer) { clearTimeout(this.timer); this.timer = 0; btn.textContent = '▶ Play'; return; }
    if (+t.value >= +t.max) t.value = 0;
    btn.textContent = '❚❚ Pause';
    var tick = function () {
      if (+t.value >= +t.max) { self.timer = 1; self.togglePlay(); return; }
      t.value = +t.value + 1; t.nextElementSibling.value = t.value; self.update();
      // Linger on a batch that failed or warned, so it can be read.
      var b = self.s.batches[+t.value - 1];
      self.timer = setTimeout(tick, b.verdict === 'fail' ? 3200 : b.verdict === 'warn' ? 1200 : 350);
    };
    this.timer = setTimeout(tick, 100);
  };

  // Click a sample: the closest assay segment the ray passes within reach of.
  DataScene.prototype.pick = function (ray) {
    var best = null, bd = Infinity, o = ray.o, d = ray.d, ex = this.v.ex;
    (this.shown || []).forEach(function (x) {
      var a = x[0], p = a[5], q = a[6];
      for (var k = 0; k <= 4; k++) {
        var f = k / 4, pt = [p[0] + (q[0] - p[0]) * f, p[1] + (q[1] - p[1]) * f, p[2] + (q[2] - p[2]) * f];
        var w = M.sub(pt, o), along = M.dot(w, d);
        if (along < 0) continue;
        var perp = M.sub(w, M.scl(d, along)), dist = Math.hypot(perp[0], perp[1], perp[2] * ex);
        if (dist < x[1] * 1.6 && along < bd) { bd = along; best = a; }
      }
    });
    if (!best) { this.tip.style.display = 'none'; return; }
    var s = this.s, b = s.batches[this.bi[best[2]]];
    this.tip.style.display = '';
    this.tip.innerHTML = '<b>' + best[1] + ' · ' + s.holes[best[0]].id + ' ' + best[3] + '–' + best[4] + ' m</b><br>' +
      (best[7] === null ? 'no assay' : best[7].toFixed(3) + ' g/t') + '<br>batch ' + best[2] + ': <span style="color:' + HEX[b.verdict] + '">' + b.verdict + '</span>' +
      (b.reasons.length ? '<br><span class="small">' + b.reasons.join('<br>') + '</span>' : '');
  };

  document.querySelectorAll('[data-scene=data]').forEach(function (el) { new DataScene(el); });
})();
