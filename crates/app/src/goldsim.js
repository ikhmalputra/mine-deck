// Mine Deck: the gold plant, running. Ore is milled, gravity takes the free
// gold, and the carbon-in-leach tanks dissolve the rest and load it onto
// carbon that moves against the slurry. Each tank is well mixed; the same
// equations as the E17 CIL steady-state solver, stepped in time
// (semi-implicit, so any step is stable). All plant numbers come from
// /processing/gold.json.
(function () {
  'use strict';
  var OZ = 31.1035, BAR_OZ = 400;

  function Gold(root) {
    this.root = root;
    this.cv = root.querySelector('canvas.plant');
    this.ch = root.querySelector('canvas.trend');
    this.story = root.querySelector('.story');
    var self = this;
    root.querySelector('.play').addEventListener('click', function () {
      self.running = !self.running; this.textContent = self.running ? '❚❚ Pause' : '▶ Run';
    });
    root.querySelector('.restart').addEventListener('click', function () { self.reset(); });
    root.querySelectorAll('.ev').forEach(function (b) {
      b.addEventListener('click', function () {
        self.events[b.dataset.ev] = self.t + ({ spike: 12, cn: 8, carbon: 24 })[b.dataset.ev]; self.upset = true; self.upsetAt = self.t;
        // Slow down so the upset can be watched as it passes through.
        var sp = root.querySelector('[name=g_speed]'); sp.value = 0.5; sp.nextElementSibling.value = 0.5;
      });
    });
    root.querySelectorAll('input[type=range]').forEach(function (el) {
      el.addEventListener('input', function () { var o = el.nextElementSibling; if (o) o.value = el.value; });
    });
    this.story.textContent = 'Loading the plant…';
    fetch('/processing/gold.json' + location.search).then(function (r) { return r.json(); }).then(function (d) {
      if (d.error || d.steady.error) { self.story.textContent = d.error || d.steady.error; return; }
      self.d = d; self.reset(); self.running = true; self.loop();
    });
  }

  Gold.prototype.val = function (n) { return parseFloat(this.root.querySelector('[name=' + n + ']').value); };

  Gold.prototype.reset = function () {
    var n = this.d.train.tanks, b = this.d.train.barren_carbon;
    this.L = new Float64Array(n); this.R = new Float64Array(n); this.c = new Float64Array(n); this.q = new Float64Array(n).fill(b);
    this.t = 0; this.upset = false; this.hist = []; this.poured = 0; this.cash = 0; this.fed = 0; this.events = {}; this.phase = 0;
  };

  // The plant's state of the controls and events at this moment.
  Gold.prototype.now = function () {
    var d = this.d, tr = d.train, on = function (k) { return this.events[k] && this.t < this.events[k]; }.bind(this);
    var F = d.tph * this.val('g_tph');
    var head = d.head * this.val('g_head') * (on('spike') ? 2 : 1);
    var x = tr.solids_share, Q = F * (1 - x) / x;
    var V = tr.tank_m3, slurry = F / tr.solids_density + Q, tau = V / slurry;
    var Cm = tr.carbon_g_l * this.val('g_carbon') * V / 1000;
    var G = tr.carbon_t_d / 24 * this.val('g_adv') * (on('carbon') ? 0 : 1);
    var k = tr.k_leach * this.val('g_cn') * (on('cn') ? 0.03 : 1);
    var s0 = head * (1 - d.gravity);
    // Mill power: the grind coarsens if more tonnes go through than it was sized for.
    var kw = d.grind.kw * 1.1, need = d.grind.kwh_t * F, p80 = d.grind.p80;
    if (need > kw) {
      var E = kw / F, wi = d.grind.wi, f = d.grind.f80;
      var inv = E / (10 * wi) + 1 / Math.sqrt(f); p80 = 1 / (inv * inv);
    }
    return { F: F, head: head, Q: Q, tau: tau, Cm: Cm, G: G, k: k, s0: s0, Lf: s0 * tr.leachable, Rf: s0 * (1 - tr.leachable),
      SW: F / Q, power: need / (d.grind.kw * 1.1), p80: p80, on: on };
  };

  Gold.prototype.step = function (dt) {
    var d = this.d, tr = d.train, n = tr.tanks, m = this.now(), L = this.L, R = this.R, c = this.c, q = this.q;
    var ka = tr.k_ads, K = tr.k_eq, W = m.Q * m.tau, a = ka * m.Cm / W;
    for (var j = 0; j < n; j++) {
      var Lu = j ? L[j - 1] : m.Lf, Ru = j ? R[j - 1] : m.Rf, cu = j ? c[j - 1] : 0;
      L[j] = (L[j] + dt * Lu / m.tau) / (1 + dt * (1 / m.tau + m.k));
      R[j] = (R[j] + dt * Ru / m.tau) / (1 + dt / m.tau);
      c[j] = (c[j] + dt * (cu / m.tau + m.k * L[j] * m.SW + a * q[j])) / (1 + dt * (1 / m.tau + a * K));
    }
    for (j = n - 1; j >= 0; j--) {
      var qd = j + 1 < n ? q[j + 1] : tr.barren_carbon, g = m.Cm > 0 ? m.G / m.Cm : 0;
      q[j] = (q[j] + dt * (g * qd + ka * K * c[j])) / (1 + dt * (g + ka));
    }
    var grav = m.F * m.head * d.gravity, elu = m.G * Math.max(q[0] - tr.barren_carbon, 0);
    this.poured += (grav + elu) * dt / OZ;
    this.fed += m.F * m.head * dt / OZ;
    this.cash += ((grav + elu) / OZ * d.price * d.payable - m.F * d.opex_t) * dt;
    this.t += dt;
    return m;
  };

  // Recovery as gold reaching the gold room, against gold fed at this moment:
  // it starts at gravity alone and climbs as the carbon loads.
  Gold.prototype.outputs = function (m) {
    var d = this.d, tr = d.train, n = tr.tanks, s0 = m.s0;
    var elu = m.G * Math.max(this.q[0] - tr.barren_carbon, 0);
    var leach = s0 > 0 ? elu / (m.F * s0) : 0;
    var lost = m.F * (this.L[n - 1] + this.R[n - 1]) + m.Q * this.c[n - 1];
    return { leach: leach, plant: d.gravity + (1 - d.gravity) * leach, lost: s0 > 0 ? lost / (m.F * s0) : 0, soluble: this.c[n - 1] };
  };

  Gold.prototype.loop = function () {
    var self = this, last = 0;
    function frame(ts) {
      if (self.running && ts - last > 30) {
        last = ts;
        var h = self.val('g_speed') / 6, dt = 0.1, steps = Math.max(1, Math.round(h / dt)), m;
        for (var i = 0; i < steps; i++) m = self.step(h / steps);
        var o = self.outputs(m);
        self.hist.push([self.t, o.leach, o.plant, m.head]);
        if (self.hist.length > 4000) self.hist = self.hist.filter(function (_, k) { return k % 2 === 0; });
        self.m = m; self.o = o;
        self.tell(m, o);
      }
      if (self.m) { self.phase += self.running ? 0.06 : 0; self.draw(self.m, self.o); }
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
  };

  // ---------- drawing ----------
  function cyl(g, x, y, w, h, body, top) {
    g.fillStyle = body; g.fillRect(x, y, w, h);
    g.beginPath(); g.ellipse(x + w / 2, y + h, w / 2, w / 7, 0, 0, Math.PI); g.fill();
    g.fillStyle = top; g.beginPath(); g.ellipse(x + w / 2, y, w / 2, w / 7, 0, 0, 2 * Math.PI); g.fill();
    g.strokeStyle = 'rgba(255,255,255,.18)'; g.lineWidth = 1; g.strokeRect(x, y, w, h);
  }
  function mixc(a, b, t) { t = Math.max(0, Math.min(1, t)); return 'rgb(' + Math.round(a[0] + (b[0] - a[0]) * t) + ',' + Math.round(a[1] + (b[1] - a[1]) * t) + ',' + Math.round(a[2] + (b[2] - a[2]) * t) + ')'; }
  var SLURRY = [58, 66, 78], GOLD = [226, 180, 74], CARBON = [20, 22, 26];

  Gold.prototype.draw = function (m, o) {
    var cv = this.cv, g = cv.getContext('2d'), dpr = window.devicePixelRatio || 1;
    var W = cv.clientWidth, H = cv.clientHeight;
    if (cv.width !== W * dpr || cv.height !== H * dpr) { cv.width = W * dpr; cv.height = H * dpr; }
    g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, W, H);
    g.font = '11px system-ui'; g.textBaseline = 'alphabetic';
    var d = this.d, tr = d.train, n = tr.tanks, ph = this.phase, self = this;
    var lbl = function (t, x, y, col, al) { g.fillStyle = col || '#93a0b5'; g.textAlign = al || 'center'; g.fillText(t, x, y); g.textAlign = 'left'; };
    var flow = function (pts, col, speed, r, count) {
      // Dots moving along a polyline.
      var segs = [], tot = 0;
      for (var i = 1; i < pts.length; i++) { var l = Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]); segs.push(l); tot += l; }
      g.strokeStyle = 'rgba(147,160,181,.35)'; g.lineWidth = 2; g.beginPath(); g.moveTo(pts[0][0], pts[0][1]);
      for (i = 1; i < pts.length; i++) g.lineTo(pts[i][0], pts[i][1]); g.stroke();
      if (!speed) return;
      g.fillStyle = col;
      for (var k = 0; k < count; k++) {
        var s = ((k / count + ph * speed / tot * 8) % 1) * tot, a = 0;
        for (i = 0; i < segs.length && s > a + segs[i]; i++) a += segs[i];
        if (i >= segs.length) continue;
        var f = (s - a) / segs[i], x = pts[i][0] + (pts[i + 1][0] - pts[i][0]) * f, y = pts[i][1] + (pts[i + 1][1] - pts[i][1]) * f;
        g.beginPath(); g.arc(x, y, r, 0, 2 * Math.PI); g.fill();
      }
    };
    var ore = mixc(SLURRY, GOLD, m.head / (d.head * 3));
    // ROM pad, crusher, conveyor, mill, cyclone, gravity.
    var yA = 120, rate = m.F / d.tph;
    g.fillStyle = '#6b5a48'; g.beginPath(); g.moveTo(14, yA + 40); g.lineTo(52, yA - 6); g.lineTo(92, yA + 40); g.fill();
    lbl('ore stockpile', 52, yA + 56); lbl(Math.round(m.F) + ' t/h', 52, yA + 70, '#e6ebf3');
    flow([[92, yA + 30], [120, yA + 30]], ore, rate, 2.5, 3);
    g.fillStyle = '#4a5568'; g.fillRect(120, yA + 8, 36, 36); lbl('crusher', 138, yA + 56);
    flow([[156, yA + 26], [214, yA - 4]], ore, rate, 2.5, 6);
    // Mill: a drum turning, lifters inside.
    var mx = 250, my = yA - 6, mr = 34;
    g.fillStyle = '#39424f'; g.beginPath(); g.ellipse(mx, my, mr + 22, mr, 0, 0, 2 * Math.PI); g.fill();
    g.strokeStyle = '#8c97a8'; g.lineWidth = 2;
    for (var i = 0; i < 8; i++) { var an = ph * 1.4 * rate + i * Math.PI / 4; g.beginPath(); g.moveTo(mx + Math.cos(an) * (mr - 12) * 1.5, my + Math.sin(an) * (mr - 12)); g.lineTo(mx + Math.cos(an) * (mr + 18), my + Math.sin(an) * mr * 0.95); g.stroke(); }
    g.fillStyle = 'rgba(160,140,110,.55)'; g.beginPath(); g.ellipse(mx + 6, my + mr * 0.45, mr + 8, mr * 0.45, 0.25, 0, Math.PI); g.fill();
    lbl('ball mill', mx, my + mr + 16);
    var pcol = m.power > 1.001 ? '#e0604f' : '#e6ebf3';
    lbl(Math.round(m.power * 100) + '% power · P80 ' + Math.round(m.p80) + ' µm', mx, my + mr + 30, pcol);
    flow([[mx + 56, my], [330, my - 30], [360, my - 30]], ore, rate, 2.2, 5);
    // Cyclone.
    g.fillStyle = '#4a5568'; g.beginPath(); g.moveTo(360, my - 44); g.lineTo(392, my - 44); g.lineTo(380, my - 6); g.lineTo(372, my - 6); g.fill(); lbl('cyclone', 376, my - 50);
    // Gravity concentrator.
    flow([[376, my - 6], [376, my + 30], [400, my + 40]], ore, rate, 2.2, 3);
    g.fillStyle = '#4a5568'; g.beginPath(); g.ellipse(412, my + 46, 14, 9, 0, 0, 2 * Math.PI); g.fill();
    g.strokeStyle = '#e2b44a'; g.beginPath(); g.arc(412, my + 46, 7, ph * 4, ph * 4 + 4); g.stroke();
    lbl('gravity', 412, my + 68); lbl(Math.round(d.gravity * 100) + '% of the gold', 412, my + 81, '#e2b44a');

    // CIL tanks.
    var x0 = 460, x1 = W - 120, tw = Math.min(64, (x1 - x0) / n - 18), gap = ((x1 - x0) - n * tw) / Math.max(n - 1, 1);
    var ty = 200, th = 92, cmax = Math.max.apply(null, d.steady.solution.concat([0.05])) * 1.6, qmax = Math.max.apply(null, d.steady.carbon) * 1.4;
    flow([[426, my + 46], [440, my + 46], [440, ty + 20], [x0, ty + 20]], ore, rate, 2.2, 6);
    var tx = function (j) { return x0 + j * (tw + gap); };
    for (var j = 0; j < n; j++) {
      var X = tx(j), body = mixc(SLURRY, GOLD, this.c[j] / cmax);
      cyl(g, X, ty, tw, th, body, mixc(SLURRY, GOLD, this.c[j] / cmax * 1.15));
      // Carbon granules: denser with more carbon, gold-tinted as they load.
      var cc = mixc(CARBON, GOLD, this.q[j] / qmax * 0.8), dots = Math.round(14 * m.Cm / (tr.carbon_g_l * tr.tank_m3 / 1000));
      g.fillStyle = cc;
      for (var k = 0; k < dots; k++) {
        var u = (k * 0.618 + ph * 0.05 * (1 + (k % 3))) % 1, v = (k * 0.37 + Math.sin(ph + k) * 0.08 + 1) % 1;
        g.beginPath(); g.arc(X + 6 + u * (tw - 12), ty + 14 + v * (th - 22), 2.1, 0, 2 * Math.PI); g.fill();
      }
      // Agitator.
      g.strokeStyle = '#c9d2df'; g.lineWidth = 2; g.beginPath(); g.moveTo(X + tw / 2, ty - 18); g.lineTo(X + tw / 2, ty + th * 0.7); g.stroke();
      var sp = m.k > 0 ? 1 : 0.3, bl = Math.cos(ph * 3 * sp + j) * (tw / 2 - 6);
      g.beginPath(); g.moveTo(X + tw / 2 - bl, ty + th * 0.7); g.lineTo(X + tw / 2 + bl, ty + th * 0.7); g.stroke();
      g.fillStyle = '#4a5568'; g.fillRect(X + tw / 2 - 7, ty - 26, 14, 9);
      lbl('tank ' + (j + 1), X + tw / 2, ty + th + 24, '#c9d2df');
      lbl(this.c[j].toFixed(3) + ' mg/L', X + tw / 2, ty + th + 37, mixc([147, 160, 181], GOLD, this.c[j] / cmax));
      lbl(Math.round(this.q[j]) + ' g/t C', X + tw / 2, ty + th + 50);
      lbl((this.L[j] + this.R[j]).toFixed(2) + ' g/t ore', X + tw / 2, ty + th + 63);
      if (j + 1 < n) flow([[X + tw, ty + 30], [tx(j + 1), ty + 30]], ore, rate, 2, 2);
    }
    // Carbon pumped upstream, tank to tank, above the tanks.
    var cy = ty - 40, gm = m.G / (tr.carbon_t_d / 24);
    flow([[x1 + 70, cy], [tx(0) + tw / 2, cy]], '#1b1d22', gm, 3, 18);
    g.fillStyle = '#c9d2df'; g.fillRect(x1 + 40, cy - 6, 12, 12);
    lbl('← carbon moves against the slurry (' + (m.G * 24).toFixed(1) + ' t/day)', (x0 + x1) / 2 + 30, cy - 9, gm > 0 ? '#c9d2df' : '#e0604f');
    lbl('fresh carbon', x1 + 46, cy + 22);
    // Loaded carbon to elution and the gold room.
    var ex = 560, eyTop = 22;
    flow([[tx(0) + tw / 2, cy], [tx(0) + tw / 2, eyTop + 60], [ex, eyTop + 60]], '#1b1d22', gm, 3, 6);
    cyl(g, ex, eyTop + 8, 22, 70, '#3a4352', '#5b6578'); lbl('elution', ex + 11, eyTop + 2);
    flow([[ex + 22, eyTop + 40], [650, eyTop + 40]], 'rgba(226,180,74,.9)', gm, 2, 4);
    g.fillStyle = '#3a4352'; g.fillRect(650, eyTop + 22, 60, 36); lbl('electrowinning', 680, eyTop + 14);
    flow([[710, eyTop + 40], [770, eyTop + 40]], 'rgba(226,180,74,.9)', gm, 2, 3);
    // Gravity concentrate goes to the gold room too.
    g.setLineDash([4, 4]); g.strokeStyle = 'rgba(226,180,74,.5)'; g.lineWidth = 1.5; g.beginPath(); g.moveTo(426, my + 40); g.lineTo(426, eyTop + 92); g.lineTo(790, eyTop + 92); g.lineTo(790, eyTop + 62); g.stroke(); g.setLineDash([]);
    lbl('gravity gold', 600, eyTop + 104, 'rgba(226,180,74,.9)');
    // Gold room: bars stack up.
    var bars = Math.floor(this.poured / BAR_OZ), gx = 780;
    g.fillStyle = '#2a2f38'; g.fillRect(gx - 8, eyTop + 4, 150, 78); lbl('gold room', gx + 67, eyTop - 2, '#e2b44a');
    for (var b = 0; b < Math.min(bars, 40); b++) {
      var bx = gx + (b % 10) * 13, by = eyTop + 66 - Math.floor(b / 10) * 9;
      g.fillStyle = '#e2b44a'; g.beginPath(); g.moveTo(bx, by + 7); g.lineTo(bx + 11, by + 7); g.lineTo(bx + 9, by); g.lineTo(bx + 2, by); g.fill();
    }
    lbl(Math.round(this.poured).toLocaleString() + ' oz', gx + 67, eyTop + 98, '#e6ebf3');
    if (bars > 40) lbl('(' + bars + ' bars; 40 shown)', gx + 67, eyTop + 110);
    // Tailings.
    var tX = tx(n - 1) + tw;
    flow([[tX, ty + 60], [W - 70, ty + 60], [W - 70, ty + th + 10]], ore, rate, 2, 4);
    g.fillStyle = '#3d4a3a'; g.beginPath(); g.ellipse(W - 60, ty + th + 26, 50, 14, 0, 0, 2 * Math.PI); g.fill();
    lbl('detox → tailings', W - 60, ty + th + 52);
    lbl('loses ' + (o.lost * (1 - d.gravity) * 100).toFixed(1) + '% of gold', W - 60, ty + th + 65, '#e0a05f');
    // Events.
    var evs = [['spike', 'Rich patch in the feed'], ['cn', 'Cyanide pump tripped'], ['carbon', 'Carbon transfer stopped']].filter(function (e) { return m.on(e[0]); });
    evs.forEach(function (e, i) { g.fillStyle = 'rgba(224,96,79,.9)'; g.fillRect(14, 12 + i * 20, 200, 17); lbl(e[1] + ' · ' + (self.events[e[0]] - self.t).toFixed(0) + ' h left', 20, 25 + i * 20, '#fff', 'left'); });
    this.trend(o);
  };

  Gold.prototype.trend = function (o) {
    var cv = this.ch, g = cv.getContext('2d'), dpr = window.devicePixelRatio || 1, W = cv.clientWidth, H = cv.clientHeight;
    if (cv.width !== W * dpr || cv.height !== H * dpr) { cv.width = W * dpr; cv.height = H * dpr; }
    g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, W, H);
    var d = this.d, L = 48, R = 12, T = 14, B = 24, hs = this.hist;
    if (!hs.length) return;
    // After an upset, zoom to it: from two days before to now.
    var t0 = this.upset ? Math.max(0, this.upsetAt - 48) : 0;
    hs = hs.filter(function (h) { return h[0] >= t0; });
    if (!hs.length) return;
    var t1 = Math.max(hs[hs.length - 1][0], t0 + 1), lo = 0, hi = 1.0;
    var X = function (t) { return L + (W - L - R) * (t - t0) / (t1 - t0); }, Y = function (v) { return T + (H - T - B) * (1 - (Math.max(lo, Math.min(hi, v)) - lo) / (hi - lo)); };
    g.font = '11px system-ui'; g.fillStyle = '#93a0b5'; g.strokeStyle = 'rgba(147,160,181,.25)'; g.lineWidth = 1;
    [0, 0.25, 0.5, 0.75, 1].forEach(function (v) { g.beginPath(); g.moveTo(L, Y(v)); g.lineTo(W - R, Y(v)); g.stroke(); g.fillText(Math.round(v * 100) + '%', 6, Y(v) + 4); });
    g.fillText(t0 > 0 ? 'hours ' + Math.round(t0) + ' to ' + Math.round(t1) + ', from two days before the upset' : 'hours since start-up (' + (t1 / 24).toFixed(1) + ' days shown)', L, H - 6);
    var leachSteady = d.steady.recovery;
    var plantSteady = d.gravity + (1 - d.gravity) * leachSteady;
    [[leachSteady, '#4fb3a9'], [plantSteady, '#e2b44a'], [d.recovery_assumed, '#c9d2df']].forEach(function (s, i) {
      g.setLineDash(i === 2 ? [2, 4] : [6, 4]); g.strokeStyle = s[1]; g.globalAlpha = 0.7; g.beginPath(); g.moveTo(L, Y(s[0])); g.lineTo(W - R, Y(s[0])); g.stroke();
    });
    g.setLineDash([]); g.globalAlpha = 1;
    [[1, '#4fb3a9'], [2, '#e2b44a']].forEach(function (s) {
      g.strokeStyle = s[1]; g.lineWidth = 2; g.beginPath();
      hs.forEach(function (h, i) { var x = X(h[0]), y = Y(h[s[0]]); if (i) g.lineTo(x, y); else g.moveTo(x, y); }); g.stroke();
    });
    g.lineWidth = 1;
    var lg = [['#e2b44a', 'plant recovery (gravity + leach)'], ['#4fb3a9', 'tanks: share of the gravity tail\u2019s gold reaching the gold room'], ['#c9d2df', 'recovery the balance below assumes (dotted)']];
    var ly = T + (H - T - B) * 0.62;
    lg.forEach(function (l, i) { g.fillStyle = l[0]; g.fillRect(W - 350, ly + i * 15, 10, 8); g.fillStyle = '#93a0b5'; g.fillText(l[1], W - 335, ly + 8 + i * 15); });
  };

  Gold.prototype.tell = function (m, o) {
    var d = this.d, tr = d.train, n = tr.tanks;
    var leachSteady = d.steady.recovery;
    var day = this.t / 24, txt = 'Hour ' + Math.round(this.t) + ' (day ' + day.toFixed(1) + '). ' + Math.round(m.F) + ' t/h of ore at ' + m.head.toFixed(2) + ' g/t. ';
    txt += 'Gravity sends ' + Math.round(d.gravity * 100) + '% of the gold straight to the gold room; the tanks are delivering ' + (o.leach * 100).toFixed(1) + '% of the rest to it as loaded carbon, so the plant recovers ' + (o.plant * 100).toFixed(1) + '% right now. ';
    txt += Math.round(this.poured).toLocaleString() + ' oz poured so far (' + Math.floor(this.poured / BAR_OZ) + ' bars), cash US$' + (this.cash / 1e6).toFixed(1) + 'm after operating cost. ';
    var settled = this.t > tr.residence_h * 6 && Math.abs(o.leach - leachSteady) < 0.005;
    var design = Math.abs(this.val('g_tph') - 1) < 1e-9 && Math.abs(this.val('g_head') - 1) < 1e-9 && Math.abs(this.val('g_cn') - 1) < 1e-9 && Math.abs(this.val('g_carbon') - 1) < 1e-9 && Math.abs(this.val('g_adv') - 1) < 1e-9 && !m.on('spike') && !m.on('cn') && !m.on('carbon');
    if (design && settled) txt += 'The tanks have settled on the steady state the CIL solver predicts (' + (leachSteady * 100).toFixed(1) + '%, within 0.5%). The balance below assumes ' + Math.round(d.leach_assumed * 100) + '% leach recovery; with these kinetics the tanks give ' + (leachSteady * 100).toFixed(1) + '%.';
    else if (design && !this.upset) txt += 'Starting up: slurry takes ' + tr.residence_h + ' h to pass all ' + n + ' tanks, and the carbon has to load before much gold reaches elution, so recovery climbs for days.';
    else if (design) txt += 'Recovering from the upset: ' + (o.leach * 100).toFixed(1) + '% against the ' + (leachSteady * 100).toFixed(1) + '% steady state. Gold that left on the solids during it is gone for good; carbon is working back to its normal loading.';
    if (m.on('cn')) txt += ' No cyanide: gold stops dissolving, so it leaves on the solids to tailings until the pump is back.';
    if (m.on('carbon')) txt += ' Carbon is not moving: it fills up in every tank, holds less gold back, and the solution carries more to tailings.';
    if (m.on('spike')) txt += ' A rich patch is in the feed: watch it travel down the tanks and load the carbon.';
    if (m.power > 1.001) txt += ' The mill is short of power for this tonnage, so the grind coarsens to ' + Math.round(m.p80) + ' µm (Bond); coarser grinds usually leach less, which testwork would have to measure.';
    if (this.val('g_carbon') < 0.5) txt += ' With little carbon, dissolved gold is not caught in time and is lost in the tailings solution (' + o.soluble.toFixed(3) + ' mg/L leaving).';
    this.story.textContent = txt;
  };

  document.querySelectorAll('[data-sim=gold]').forEach(function (el) { new Gold(el); });
})();
