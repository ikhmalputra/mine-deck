// Mine Deck: the Discovery centre in 3-D. The tenement's ground, the five
// evidence layers floating above it and merging into one prospectivity map,
// and the weight draws behind the map played one by one. Every number comes
// from /discovery/scene.json (E5); the draws are the engine's own, so after
// the last one the running counts are the engine's chance-of-a-target map.
(function () {
  'use strict';
  var D3 = window.MineDeck3D;
  if (!D3) return;
  var T0 = D3.T0, M = D3.m, box = D3.box;

  // A perceptually even ramp, dark violet → teal → yellow.
  var RAMP = [[0.20, 0.10, 0.33], [0.23, 0.32, 0.55], [0.13, 0.55, 0.55], [0.35, 0.76, 0.38], [0.96, 0.88, 0.25]];
  function ramp(t) {
    t = Math.max(0, Math.min(1, t)) * (RAMP.length - 1);
    var i = Math.min(Math.floor(t), RAMP.length - 2), f = t - i, a = RAMP[i], b = RAMP[i + 1];
    return [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f, a[2] + (b[2] - a[2]) * f];
  }
  function mix(a, b, t) { return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]; }
  var GROUND = [0.36, 0.40, 0.36];

  function Discover(root) {
    this.root = root;
    this.v = new D3.Viewer(root.querySelector('canvas'), root.querySelector('.hud'));
    this.ctl = root.querySelector('.ctl3d');
    this.story = root.querySelector('.story');
    this.chart = root.querySelector('.tchart');
    this.tip = root.querySelector('.tip');
    if (!this.v.ok) { this.story.textContent = 'This browser has no WebGL, so the 3-D view cannot draw.'; return; }
    var self = this;
    this.ctl.addEventListener('input', function (e) { self.onControl(e); });
    this.ctl.addEventListener('change', function (e) { self.onControl(e); });
    root.querySelector('.play').addEventListener('click', function () { self.togglePlay(); });
    this.v.onpick = function (ray) { self.pick(ray); };
    this.v.pitch = 0.62; this.v.yaw = -0.35;
    this.load();
  }

  Discover.prototype.val = function (n) {
    var el = this.ctl.querySelector('[name=' + n + ']');
    if (!el) return null;
    if (el.type === 'checkbox') return el.checked;
    if (el.type === 'radio') return this.ctl.querySelector('[name=' + n + ']:checked').value;
    return parseFloat(el.value);
  };

  var WEIGHTS = ['w_soil', 'w_arsenic', 'w_structure', 'w_rock', 'w_magnetics', 'sd', 'top'];

  Discover.prototype.load = function () {
    var self = this, q = new URLSearchParams(location.search);
    WEIGHTS.forEach(function (k) { q.set(k, self.val(k)); });
    this.story.textContent = 'Combining the evidence…';
    fetch('/discovery/scene.json?' + q.toString()).then(function (r) { return r.json(); }).then(function (s) {
      if (s.error) { self.story.textContent = s.error; return; }
      var first = !self.s;
      self.s = s; self.build(); self.update();
      if (first) self.v.spin();
    });
  };

  // Cell helpers.
  Discover.prototype.xy = function (c) {
    var g = this.s.grid, i = c % g.nx, j = Math.floor(c / g.nx);
    return [g.x0 + (i + 0.5) * g.cell, g.y0 + (j + 0.5) * g.cell];
  };
  Discover.prototype.zAt = function (x, y) {
    var g = this.s.grid, i = Math.max(0, Math.min(g.nx - 1, Math.floor((x - g.x0) / g.cell))), j = Math.max(0, Math.min(g.ny - 1, Math.floor((y - g.y0) / g.cell)));
    return this.s.terrain[j * g.nx + i];
  };

  Discover.prototype.build = function () {
    var s = this.s, g = s.grid, v = this.v, n = g.nx * g.ny, self = this;
    if (!this.framed) {
      var zs = s.terrain.reduce(function (a, z) { return a + z; }, 0) / n;
      v.origin = [g.x0 + g.nx * g.cell / 2, g.y0 + g.ny * g.cell / 2, zs];
      v.target = [0, 0, 0]; v.dist = g.nx * g.cell * 1.15;
      this.framed = true;
    }
    // Each draw's top cells, as the engine ranks them.
    var L = s.layers, k = Math.max(1, Math.ceil(n * s.top_share)), score = new Float64Array(n), idx = new Array(n);
    this.tops = []; this.drawW = [];
    s.draws.forEach(function (w) {
      var tot = w.reduce(function (a, b) { return a + b; }, 0);
      if (tot <= 0) return;
      for (var c = 0; c < n; c++) { var sum = 0; for (var l = 0; l < L.length; l++) sum += L[l].values[c] * w[l]; score[c] = sum / tot; idx[c] = c; }
      idx.sort(function (a, b) { return score[b] - score[a] || a - b; });
      self.tops.push(Int32Array.from(idx.slice(0, k))); self.drawW.push(w);
    });
    this.k = k;
    // Labels: targets, next samples, layer names.
    v.labels.forEach(function (l) { l.el.remove(); }); v.labels = [];
    this.tLabels = s.targets.map(function (t) {
      return { t: t, l: v.label('T' + t.rank, [t.x, t.y, self.zAt(t.x, t.y) + 220], 'tgt') };
    });
    this.nLabels = s.next.map(function (p) { return v.label('S' + p.rank, [p.x, p.y, self.zAt(p.x, p.y) + 130], 'nxt'); });
    this.sheetLabels = L.map(function (l) { return v.label(l.label + ' × ' + l.weight.toFixed(1), [g.x0, g.y0 + g.ny * g.cell, 0], 'sheet'); });
    this.overlays();
    var t = this.ctl.querySelector('[name=t]'), mode = this.val('mode');
    t.max = mode === 'draws' ? this.tops.length : 100;
    if (+t.value > +t.max) t.value = t.max;
    t.nextElementSibling.value = t.value;
    this.drawChart();
  };

  // Shears, forest reserve, collars, soil, target and sample poles.
  Discover.prototype.overlays = function () {
    var s = this.s, v = this.v, self = this, Ls = { p: [], c: [] }, Lr = { p: [], c: [] }, Lc = { p: [], c: [] }, Lo = { p: [], c: [] }, Lt = { p: [], c: [] }, Ln = { p: [], c: [] };
    var seg = function (L, a, b, lift, col, steps) {
      for (var i = 0; i < steps; i++) {
        var f0 = i / steps, f1 = (i + 1) / steps;
        var p0 = [a[0] + (b[0] - a[0]) * f0, a[1] + (b[1] - a[1]) * f0], p1 = [a[0] + (b[0] - a[0]) * f1, a[1] + (b[1] - a[1]) * f1];
        L.p.push(p0[0], p0[1], self.zAt(p0[0], p0[1]) + lift, p1[0], p1[1], self.zAt(p1[0], p1[1]) + lift);
        L.c.push(col[0], col[1], col[2], col[0], col[1], col[2]);
      }
    };
    s.shears.forEach(function (sh) { seg(Ls, sh.a, sh.b, 6, [0.95, 0.95, 0.95], 80); });
    for (var i = 0; i < s.nogo.length; i++) seg(Lr, s.nogo[i], s.nogo[(i + 1) % s.nogo.length], 6, [0.88, 0.38, 0.31], 30);
    var pole = function (L, x, y, h, col) { var z = self.zAt(x, y); L.p.push(x, y, z, x, y, z + h); L.c.push(col[0], col[1], col[2], col[0], col[1], col[2]); };
    s.collars.forEach(function (c) { pole(Lc, c[0], c[1], 35, [1, 1, 1]); });
    s.soil.forEach(function (c) { pole(Lo, c[0], c[1], 8, [0.8, 0.85, 0.9]); });
    s.targets.forEach(function (t) { pole(Lt, t.x, t.y, 210, [0.89, 0.7, 0.29]); pole(Lt, t.x + 6, t.y, 210, [0.89, 0.7, 0.29]); });
    s.next.forEach(function (p) { pole(Ln, p.x, p.y, 120, [0.31, 0.7, 0.66]); pole(Ln, p.x + 6, p.y, 120, [0.31, 0.7, 0.66]); });
    v.mesh('shears', null, Ls, {}); v.mesh('nogo', null, Lr, {}); v.mesh('collars', null, Lc, {});
    v.mesh('soil', null, Lo, {}); v.mesh('targets', null, Lt, {}); v.mesh('next', null, Ln, {});
  };

  // A height field over the cell centres, coloured per cell, lifted by `lift`.
  Discover.prototype.field = function (colour, lift) {
    var s = this.s, g = s.grid, T = T0(), z = s.terrain;
    for (var j = 0; j < g.ny - 1; j++) for (var i = 0; i < g.nx - 1; i++) {
      var cs = [j * g.nx + i, j * g.nx + i + 1, (j + 1) * g.nx + i + 1, (j + 1) * g.nx + i];
      var P = cs.map(function (c) { var x = g.x0 + (c % g.nx + 0.5) * g.cell, y = g.y0 + (Math.floor(c / g.nx) + 0.5) * g.cell; return [x, y, z[c] + lift]; });
      var nr = M.norm(M.cross(M.sub(P[1], P[0]), M.sub(P[3], P[0])));
      [0, 1, 2, 0, 2, 3].forEach(function (k) {
        var col = colour(cs[k]);
        T.p.push(P[k][0], P[k][1], P[k][2]); T.n.push(nr[0], nr[1], nr[2]); T.c.push(col[0], col[1], col[2]);
      });
    }
    return T;
  };

  Discover.prototype.surfaceValue = function () {
    var s = this.s, what = this.val('colour');
    if (what === 'mean') return function (c) { return s.map.mean[c]; };
    if (what === 'sd') { var mx = Math.max.apply(null, s.map.sd) || 1; return function (c) { return s.map.sd[c] / mx; }; }
    return function (c) { return s.map.p_top[c]; };
  };

  Discover.prototype.update = function () {
    var s = this.s; if (!s) return;
    var v = this.v, mode = this.val('mode'), t = this.val('t'), self = this, g = s.grid;
    v.ex = this.val('ex');
    var L = s.layers;
    if (mode === 'stack') {
      var u = t / 100, sv = this.surfaceValue();
      v.mesh('ground', this.field(function (c) { return mix(GROUND, ramp(sv(c)), u); }, 0), null, {});
      var wmax = Math.max.apply(null, L.map(function (l) { return l.weight; }).concat([0.01]));
      L.forEach(function (l, k) {
        var name = 'sheet' + k, lift = (L.length - k) * 70 * (1 - u) + 4;
        if (u >= 0.97) { v.show(name, false); self.sheetLabels[k].visible = false; return; }
        var a = (0.18 + 0.72 * l.weight / wmax) * (1 - u * 0.85);
        v.mesh(name, self.field(function (c) { return ramp(l.values[c]); }, lift), null, { alpha: Math.max(a, 0.06) });
        v.show(name, true);
        var lb = self.sheetLabels[k]; lb.visible = true; lb.at = [g.x0, g.y0 + g.ny * g.cell, s.terrain[(g.ny - 1) * g.nx] + lift];
        lb.el.textContent = l.label + ' · weight ' + l.weight.toFixed(1);
      });
      v.show('tops', false);
    } else {
      L.forEach(function (_, k) { v.show('sheet' + k, false); self.sheetLabels[k].visible = false; });
      var cnt = new Float64Array(g.nx * g.ny);
      for (var r = 0; r < t; r++) { var tp = this.tops[r]; for (var i = 0; i < tp.length; i++) cnt[tp[i]]++; }
      this.cnt = cnt;
      v.mesh('ground', this.field(function (c) { return t ? ramp(cnt[c] / t) : GROUND; }, 0), null, {});
      // This draw's top cells as raised columns.
      var B = T0();
      if (t > 0) {
        var tp2 = this.tops[t - 1];
        for (i = 0; i < tp2.length; i++) {
          var c = tp2[i], p = this.xy(c), z = s.terrain[c], h = g.cell / 2 - 2;
          box(B, p[0] - h, p[1] - h, z, p[0] + h, p[1] + h, z + 30, [0.98, 0.78, 0.3]);
        }
      }
      v.mesh('tops', B, null, {}); v.show('tops', true);
    }
    v.show('shears', this.val('l_shears')); v.show('nogo', this.val('l_nogo')); v.show('collars', this.val('l_collars'));
    v.show('soil', this.val('l_soil')); v.show('targets', this.val('l_targets')); v.show('next', this.val('l_next'));
    var inTop = function (cell, r) { var tp = self.tops[r]; for (var i = 0; i < tp.length; i++) if (tp[i] === cell) return true; return false; };
    this.tLabels.forEach(function (x) {
      x.l.visible = self.val('l_targets');
      if (mode === 'draws' && t > 0) {
        var n = self.cnt[x.t.cell];
        x.l.el.textContent = 'T' + x.t.rank + ' · ' + n + '/' + t;
        x.l.el.classList.toggle('hot', inTop(x.t.cell, t - 1));
      } else x.l.el.textContent = 'T' + x.t.rank + ' · ' + Math.round(x.t.p_top * 100) + '%' + (x.t.tested ? ' drilled' : '');
    });
    this.nLabels.forEach(function (l) { l.visible = self.val('l_next'); });
    v.draw();
    this.tell(mode, t);
    this.markChart(mode, t);
  };

  Discover.prototype.tell = function (mode, t) {
    var s = this.s, L = s.layers, T = s.targets[0], pct = function (v) { return Math.round(v * 100) + '%'; }, txt;
    var share = Math.round(s.top_share * 100);
    if (mode === 'stack') {
      if (t < 5) txt = 'Five kinds of evidence over the 4 × 3 km tenement, each scored from 0 (unfavourable, dark) to 1 (favourable, yellow): ' +
        L.map(function (l) { return l.label.toLowerCase() + ' (weight ' + l.weight.toFixed(1) + ')'; }).join(', ') + '. The brighter and more solid a sheet, the more it counts. Press play to merge them.';
      else if (t < 97) txt = 'Merging: every spot on the ground gets the weighted average of the sheets above it, so a place bright in heavily weighted layers ends up bright on the map.';
      else txt = 'The combined map. ' + (T ? 'Target 1 (gold pole, ' + T.rock.toLowerCase() + ', ' + (T.tested ? 'already drilled' : 'not yet drilled') + ') has a ' + pct(T.p_top) + ' chance of being in the top ' + share + '% of the ground. ' : '') +
        this.doubt() + 'The ' + s.next.length + ' teal poles are where one more soil sample would settle the most doubt. White ticks are drill collars; red lines the forest reserve, which scores nothing.';
    } else {
      var n = this.tops.length;
      if (t === 0) txt = 'Nobody knows the right weights. The engine draws them ' + n + ' times, each within the doubt you set on every weight, and asks each time which ' + share + '% of the ground comes out on top. Press play to watch.';
      else {
        var w = this.drawW[t - 1], c = T ? this.cnt[T.cell] : 0;
        txt = 'Judgement call ' + t + ' of ' + n + ': ' + L.map(function (l, i) { return l.label.toLowerCase() + ' ' + w[i].toFixed(1); }).join(', ') + '. The yellow columns are the top ' + share + '% under these weights. ' +
          (T ? 'Target 1 has come out on top in ' + c + ' of ' + t + ' calls (' + pct(c / t) + ').' : '');
        var self = this, unsure = s.targets.filter(function (x) { return x.p_top > 0.05 && x.p_top < 0.95; });
        if (unsure.length) txt += ' ' + unsure.map(function (x) { return 'T' + x.rank + ' ' + self.cnt[x.cell] + '/' + t; }).join(', ') + ': these flip with the weights.';
        if (t === n) txt += ' After every call the counts are the engine’s own chance-of-a-target map; the ground now shows the same map the targets were ranked on.';
      }
    }
    this.story.textContent = txt;
  };

  // Which targets the weights decide, and which are safe either way.
  Discover.prototype.doubt = function () {
    var T = this.s.targets, sure = T.filter(function (x) { return x.p_top >= 0.95; }), unsure = T.filter(function (x) { return x.p_top < 0.95; });
    if (!unsure.length) return 'Every target stays on top whatever the weights. ';
    return sure.length + ' of ' + T.length + ' targets stay on top whatever the weights; ' + unsure.map(function (x) { return 'T' + x.rank + ' (' + Math.round(x.p_top * 100) + '%)'; }).join(' and ') +
      ' depend' + (unsure.length === 1 ? 's' : '') + ' on how much you trust each layer. ';
  };

  Discover.prototype.drawChart = function () {
    var s = this.s, mode = this.val('mode'), c = this.chart, W = c.clientWidth || 300, H = 74, h;
    h = '<svg viewBox="0 0 ' + W + ' ' + H + '" width="100%" height="' + H + '">';
    if (mode === 'stack') {
      var L = s.layers, mx = Math.max.apply(null, L.map(function (l) { return l.weight + l.sd; }).concat([0.1])), bh = (H - 16) / L.length;
      L.forEach(function (l, i) {
        var y = i * bh + 1, w = (W - 120) * l.weight / mx, e = (W - 120) * l.sd / mx;
        h += '<text x="0" y="' + (y + bh * 0.7) + '" class="tl">' + l.label + '</text><rect class="tb on" x="118" y="' + y + '" width="' + Math.max(w, 1) + '" height="' + (bh - 3) + '"/>' +
          '<line x1="' + (118 + w - e) + '" x2="' + (118 + w + e) + '" y1="' + (y + bh / 2 - 1) + '" y2="' + (y + bh / 2 - 1) + '" stroke="#e6ebf3"/>';
      });
      h += '<text x="118" y="' + (H - 2) + '" class="tl">weight, with the doubt the draws use</text>';
    } else {
      var T = s.targets, bw = (W - 4) / Math.max(T.length, 1);
      T.forEach(function (t, i) {
        h += '<rect class="tb tg" data-i="' + i + '" x="' + (i * bw + 2) + '" y="' + (H - 16) + '" width="' + (bw - 6) + '" height="0"/>' +
          '<line x1="' + (i * bw + 2) + '" x2="' + (i * bw + bw - 4) + '" y1="' + (H - 16 - t.p_top * (H - 22)) + '" y2="' + (H - 16 - t.p_top * (H - 22)) + '" stroke="#e6ebf3" stroke-dasharray="3 2"/>' +
          '<text x="' + (i * bw + bw / 2) + '" y="' + (H - 4) + '" class="tl" text-anchor="middle">T' + t.rank + '</text>';
      });
    }
    h += '</svg>'; c.innerHTML = h;
  };

  Discover.prototype.markChart = function (mode, t) {
    if (mode !== 'draws') return;
    var s = this.s, H = 74, self = this;
    this.chart.querySelectorAll('.tg').forEach(function (r) {
      var tg = s.targets[+r.dataset.i], p = t ? self.cnt[tg.cell] / t : 0, hh = p * (H - 22);
      r.setAttribute('y', H - 16 - hh); r.setAttribute('height', hh); r.setAttribute('class', 'tb tg on');
    });
  };

  Discover.prototype.onControl = function (e) {
    var n = e.target.name, out = e.target.nextElementSibling;
    if (out && out.tagName === 'OUTPUT') out.value = e.target.value;
    if (WEIGHTS.indexOf(n) >= 0) {
      if (e.type === 'change') { this.load(); this.syncForm(n, e.target.value); }
      return;
    }
    if (n === 'mode') {
      var t = this.ctl.querySelector('[name=t]');
      t.max = e.target.value === 'draws' ? this.tops.length : 100; t.value = 0; t.nextElementSibling.value = 0;
      this.drawChart();
    }
    this.update();
  };

  // Keep the detailed map below on the same weights.
  Discover.prototype.syncForm = function (n, v) {
    var f = document.querySelector('form.live[action="/discovery"]'), el = f && f.querySelector('[name=' + n + ']');
    if (!el) return;
    el.value = v; var o = el.parentElement.querySelector('output'); if (o) o.value = v;
    el.dispatchEvent(new Event('input', { bubbles: true })); el.dispatchEvent(new Event('change', { bubbles: true }));
  };

  Discover.prototype.togglePlay = function () {
    var self = this, t = this.ctl.querySelector('[name=t]'), btn = this.root.querySelector('.play');
    if (this.timer) { clearInterval(this.timer); this.timer = 0; btn.textContent = '▶ Play'; return; }
    if (+t.value >= +t.max) t.value = 0;
    btn.textContent = '❚❚ Pause';
    var stack = this.val('mode') === 'stack';
    this.timer = setInterval(function () {
      if (+t.value >= +t.max) { self.togglePlay(); return; }
      t.value = Math.min(+t.max, +t.value + (stack ? 2 : 1)); t.nextElementSibling.value = t.value; self.update();
    }, stack ? 60 : 160);
  };

  // Click the ground: march the ray until it passes below the surface.
  Discover.prototype.pick = function (ray) {
    var s = this.s, g = s.grid, o = ray.o, d = ray.d, hit = null;
    for (var k = 0, step = 8; k < 3000; k++) {
      var p = [o[0] + d[0] * k * step, o[1] + d[1] * k * step, o[2] + d[2] * k * step];
      if (p[0] < g.x0 - 500 || p[0] > g.x0 + g.nx * g.cell + 500 || p[1] < g.y0 - 500 || p[1] > g.y0 + g.ny * g.cell + 500) { if (k * step > this.v.dist * 3) break; continue; }
      if (p[0] >= g.x0 && p[1] >= g.y0 && p[0] < g.x0 + g.nx * g.cell && p[1] < g.y0 + g.ny * g.cell && p[2] <= this.zAt(p[0], p[1])) { hit = p; break; }
    }
    if (!hit) { this.tip.style.display = 'none'; return; }
    var i = Math.floor((hit[0] - g.x0) / g.cell), j = Math.floor((hit[1] - g.y0) / g.cell), c = j * g.nx + i, mode = this.val('mode'), t = this.val('t');
    var rows = s.layers.map(function (l) { return l.label + ': ' + l.values[c].toFixed(2); }).join('<br>');
    this.tip.style.display = '';
    this.tip.innerHTML = '<b>' + Math.round(hit[0]) + ' E, ' + Math.round(hit[1]) + ' N · ' + s.rocks[s.rock[c]] + '</b><br>' + rows +
      '<br>score ' + s.map.mean[c].toFixed(2) + ' ± ' + s.map.sd[c].toFixed(2) + ', chance of a target ' + Math.round(s.map.p_top[c] * 100) + '%' +
      (mode === 'draws' && t ? '<br>on top in ' + this.cnt[c] + ' of ' + t + ' calls so far' : '');
  };

  document.querySelectorAll('[data-scene=discover]').forEach(function (el) { new Discover(el); });
})();
