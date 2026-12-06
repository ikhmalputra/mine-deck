// Mine Deck: the rare-earth SX battery, running, on the shared stage.
// Each stage is a mixer-settler holding aqueous and organic. Every time step
// moves the flows (implicit in time, a tridiagonal solve per element), then
// lets each stage settle to equilibrium with the loading law
// D = D0 · k · φ³, φ = 1 − loading / capacity. Run long enough it settles on
// the steady state the server's solver found. Each liquid is tinted by what
// it carries, in the colours rare-earth solutions really have (praseodymium
// green, neodymium lilac, erbium pink); the depth of tint is drawn for
// legibility. Numbers come from /processing/sx.json.
(function () {
  'use strict';
  var S = window.MineStage;
  if (!S) return;
  var PAL = S.PAL, M = S.m, T0 = S.T0, box = S.box, cyl = S.cylinder;
  var PITCH = 6, WID = 5.2, LEN = 13, AQ = 2.0, ORG = 3.4;
  var TINT = { La: [1, 1, 1], Ce: [1, 1, 0.95], Pr: [0.5, 0.86, 0.38], Nd: [0.72, 0.52, 0.93], Sm: [1, 0.95, 0.7], Eu: [1, 0.9, 0.93], Gd: [1, 1, 1], Tb: [1, 0.93, 0.96], Dy: [1, 0.96, 0.76], Ho: [1, 0.84, 0.7], Er: [1, 0.68, 0.8], Tm: [0.85, 1, 0.9], Yb: [1, 1, 1], Lu: [1, 1, 1], Y: [1, 1, 1] };
  var WATER = [0.42, 0.5, 0.52], STRAW = [0.62, 0.5, 0.24];
  var LIGHT_HEX = '#8fd16b', HEAVY_HEX = '#b98ce8';

  function Sim(root) {
    this.root = root;
    this.ui = new S.UI(root);
    this.st = new S.Stage(root.querySelector('.view'));
    if (!this.st.ok) { this.ui.say('', 'This browser has no WebGL, so the plant cannot draw.'); this.ui.ready(); return; }
    var self = this, ui = this.ui;
    root.addEventListener('input', function () { self.readControls(); });
    ui.play.addEventListener('click', function () { self.running = !self.running; ui.playing(self.running); });
    root.querySelector('.restart').addEventListener('click', function () { self.reset(); });
    root.querySelector('.upset').addEventListener('click', function () { self.swing = !self.swing; this.classList.toggle('on', self.swing); this.textContent = self.swing ? 'Swing on: click to end' : 'Feed swing: +30% heavy key'; self.readControls(); });
    ui.say('Loading the battery…');
    fetch('/processing/sx.json' + location.search).then(function (r) { return r.json(); }).then(function (d) {
      self.d = d; self.reset(); self.build(); self.running = true; ui.playing(true); ui.ready();
      self.st.onframe = function (dt) { return self.frame(dt); };
    });
  }

  Sim.prototype.val = function (n) { return this.ui.val(n); };

  Sim.prototype.readControls = function () {
    var d = this.d; if (!d) return;
    this.O = d.o_f * this.val('sx_o'); this.S = d.s_f * this.val('sx_s'); this.k = this.val('sx_acid'); this.H = this.val('sx_h'); this.cf = this.val('sx_feed'); this.speed = this.val('sx_speed');
    var self = this, nd = d.elements.indexOf(d.heavy);
    // Feed swing: 30% more of the heavy key in the feed liquor.
    this.feedNow = d.feed.map(function (c, i) { var v = c * self.cf; if (self.swing && i === nd) v *= 1.3; return v; });
  };

  Sim.prototype.reset = function () {
    var d = this.d, N = d.extract + d.scrub;
    this.N = N; this.f = d.extract - 1; this.x = []; this.m = [];
    for (var i = 0; i < 15; i++) { this.x.push(new Float64Array(N)); this.m.push(new Float64Array(N)); }
    this.phi = new Float64Array(N).fill(1);
    this.t = 0; this.hist = []; this.swing = false; this.phase = 0;
    var up = this.root.querySelector('.upset'); up.classList.remove('on'); up.textContent = 'Feed swing: +30% heavy key';
    this.readControls();
  };

  Sim.prototype.A = function (j) { return j < this.d.extract ? this.S + 1 : this.S; };

  // One implicit step of length dt hours (feed flow = 1 volume per hour).
  Sim.prototype.step = function (dt) {
    var d = this.d, N = this.N, H = this.H, O = this.O, ord = d.order;
    var sub = new Float64Array(N), dia = new Float64Array(N), sup = new Float64Array(N), rhs = new Float64Array(N), c = new Float64Array(N), e = new Float64Array(N);
    for (var i = 0; i < 15; i++) {
      var d0 = d.d0[i] * this.k, x = this.x[i], m = this.m[i];
      for (var j = 0; j < N; j++) {
        var Dj = d0 * Math.pow(this.phi[j], ord);
        dia[j] = H + H * Dj + dt * (this.A(j) + O * Dj);
        sub[j] = j > 0 ? -dt * O * d0 * Math.pow(this.phi[j - 1], ord) : 0;
        sup[j] = j < N - 1 ? -dt * this.A(j + 1) : 0;
        rhs[j] = m[j] + (j === this.f ? dt * this.feedNow[i] : 0);
      }
      c[0] = sup[0] / dia[0]; e[0] = rhs[0] / dia[0];
      for (j = 1; j < N; j++) { var w = dia[j] - sub[j] * c[j - 1]; c[j] = sup[j] / w; e[j] = (rhs[j] - sub[j] * e[j - 1]) / w; }
      x[N - 1] = e[N - 1];
      for (j = N - 2; j >= 0; j--) x[j] = e[j] - c[j] * x[j + 1];
      for (j = 0; j < N; j++) m[j] = (H + H * d0 * Math.pow(this.phi[j], ord)) * x[j];
    }
    // Each stage settles: find φ so the organic holds what its free
    // extractant allows, given each element's inventory in the stage.
    for (j = 0; j < N; j++) {
      var lo = 0, hi = 1;
      for (var it = 0; it < 40; it++) {
        var ph = 0.5 * (lo + hi), p3 = Math.pow(ph, ord), load = 0;
        for (i = 0; i < 15; i++) { var Di = d.d0[i] * this.k * p3; load += Di * this.m[i][j] / (H + H * Di); }
        if (load > d.capacity * (1 - ph)) hi = ph; else lo = ph;
      }
      this.phi[j] = Math.max(0.5 * (lo + hi), 1e-4);
      for (i = 0; i < 15; i++) { var D = d.d0[i] * this.k * Math.pow(this.phi[j], ord); this.x[i][j] = this.m[i][j] / (H + H * D); }
    }
    this.t += dt;
  };

  Sim.prototype.outputs = function () {
    var d = this.d, N = this.N, ord = d.order, cut = d.cut, rL = 0, rH = 0, eL = 0, eH = 0;
    for (var pos = 0; pos < 15; pos++) {
      var i = d.ladder[pos], raff = this.A(0) * this.x[i][0], ext = this.O * d.d0[i] * this.k * Math.pow(this.phi[N - 1], ord) * this.x[i][N - 1];
      if (pos > cut) { rH += raff; eH += ext; } else { rL += raff; eL += ext; }
    }
    var r = function (a, b) { return a + b > 1e-12 ? a / (a + b) : 0; };
    return { lightRec: r(rL, eL), heavyRec: r(eH, rH), extPur: r(eH, eL), rafPur: r(rL, rH) };
  };

  // ---------- colour of a liquid from what it carries ----------
  Sim.prototype.tint = function (base, conc) {
    // Mix toward the concentration-weighted colour of what is dissolved,
    // the more strongly the more there is, never past a pastel.
    // Coloured ions weigh more in the mix than the near-colourless ones, as
    // they do to the eye.
    var d = this.d, w = [0, 0, 0], tot = 0, sum = 0;
    for (var i = 0; i < 15; i++) {
      var c = Math.max(conc(i), 0), t = TINT[d.elements[i]], sat = Math.max(t[0], t[1], t[2]) - Math.min(t[0], t[1], t[2]), q = c * (0.15 + 4 * sat);
      sum += c; tot += q; w[0] += q * t[0]; w[1] += q * t[1]; w[2] += q * t[2];
    }
    if (tot < 1e-9) return base.slice();
    var k = Math.min(0.88, Math.pow(sum / 10, 0.5));
    return [M.lerp(base[0], w[0] / tot * 0.62, k), M.lerp(base[1], w[1] / tot * 0.62, k), M.lerp(base[2], w[2] / tot * 0.62, k)];
  };
  Sim.prototype.aqC = function (j) { var self = this; return this.tint(WATER, function (i) { return self.x[i][j]; }); };
  Sim.prototype.orgY = function (i, j) { return this.d.d0[i] * this.k * Math.pow(this.phi[j], this.d.order) * this.x[i][j]; };
  Sim.prototype.orgC = function (j) { var self = this; return this.tint(STRAW, function (i) { return self.orgY(i, j); }); };

  // ---------- the battery in 3-D ----------
  Sim.prototype.sx = function (j) { return j * PITCH; };

  Sim.prototype.build = function () {
    var d = this.d, N = this.N, st = this.st, self = this, xe = this.sx(N - 1) + PITCH;
    var Tc = T0(), Ts = T0(), Tp = T0();
    // Ground: a concrete apron in a cleared site, forest beyond.
    var G = T0(), F = T0(), cell = 12, X0 = -260, X1 = xe + 260, Y0 = -200, Y1 = 200;
    var site = function (x, y) { return x > -36 && x < xe + 36 && y > -26 && y < 34; };
    var zg = function (x, y) { var dx = Math.max(-36 - x, x - (xe + 36), 0), dy = Math.max(-26 - y, y - 34, 0), o = Math.hypot(dx, dy); return (S.fbm(x / 220, y / 220) - 0.45) * 50 * Math.min(1, o / 120) - 0.05; };
    for (var y = Y0; y < Y1; y += cell) for (var x = X0; x < X1; x += cell) {
      var Q = [[x, y], [x + cell, y], [x + cell, y + cell], [x, y + cell]], inside = site(x + cell / 2, y + cell / 2);
      S.quad4(inside ? G : F, Q.map(function (q) { return [q[0], q[1], zg(q[0], q[1])]; }), Q.map(function () { return [0, 0, 1]; }),
        Q.map(function (q) { return inside ? M.scl(PAL.concrete, 0.8 + 0.15 * S.fbm(q[0] / 25, q[1] / 25)) : S.forest(q[0], q[1], 0); }));
    }
    st.mesh('forest', F, null, { rough: 0.9, tex: 1 });
    st.mesh('apron', G, null, { rough: 0.95, tex: 2 });
    // Settler troughs (open at the front, so both phases show), mixers behind.
    box(Tc, -1, -LEN / 2 - 1, 0, xe + 1, LEN / 2 + 1, 0.4, PAL.concrete);
    box(Tc, -1, LEN / 2, 0.4, xe + 1, LEN / 2 + 0.6, ORG + 0.6, [0.4, 0.45, 0.47]);
    for (var j = 0; j <= N; j++) box(Tc, this.sx(j) - 0.3 - (j === N ? 0 : 0), -LEN / 2, 0.4, this.sx(j) + 0.3, LEN / 2, ORG + 0.6, [0.44, 0.49, 0.51]);
    for (j = 0; j < N; j++) {
      var cx = this.sx(j) + PITCH / 2;
      box(Ts, cx - 1.8, LEN / 2 + 1.5, 0.4, cx + 1.8, LEN / 2 + 5.1, 3.8, [0.78, 0.8, 0.82]);
      cyl(Ts, [cx, LEN / 2 + 3.3, 3.8], [cx, LEN / 2 + 3.3, 5.6], 0.7, [0.26, 0.42, 0.56], 12);
    }
    // Pipe rack behind the mixers: organic header and acid line.
    S.beam(Tp, [-8, LEN / 2 + 8, 6.5], [xe + 8, LEN / 2 + 8, 6.5], 0.6, 0.6, [0.62, 0.52, 0.26]);
    S.beam(Tp, [-8, LEN / 2 + 9.4, 6.5], [xe + 8, LEN / 2 + 9.4, 6.5], 0.5, 0.5, [0.55, 0.6, 0.66]);
    for (var k = 0; k <= 10; k++) { var px = -8 + (xe + 16) * k / 10; S.beam(Ts, [px, LEN / 2 + 8.7, 0], [px, LEN / 2 + 8.7, 6.2], 0.4, 0.4, PAL.steel); }
    // Feed pipe dropping into the feed stage.
    var fx = this.sx(this.f) + PITCH / 2;
    S.beam(Tp, [fx, -LEN / 2 - 8, 9], [fx, 0, 9], 0.6, 0.6, [0.8, 0.82, 0.84]); S.beam(Tp, [fx, 0, 9], [fx, 0, ORG + 0.2], 0.6, 0.6, [0.8, 0.82, 0.84]);
    st.mesh('conc', Tc, null, { rough: 0.85 });
    st.mesh('steel', Ts, null, { metal: 0.5, rough: 0.45 });
    st.mesh('pipes', Tp, null, { metal: 0.6, rough: 0.35 });
    this.prodL = [-16, -2]; this.prodR = [xe + 16, -2];
    st.clearLabels();
    st.label('Extraction · ' + d.extract + ' stages', [this.sx(Math.floor(d.extract / 2)), -LEN / 2, ORG + 4], 'dim');
    st.label('Scrub · ' + d.scrub + ' stages', [this.sx(d.extract + Math.floor(d.scrub / 2)), -LEN / 2, ORG + 4], 'dim');
    st.label('Feed', [fx, -LEN / 2 - 8, 11], 'dim');
    st.label('La–' + d.light + ' product', [this.prodL[0], this.prodL[1], 9], 'dim');
    st.label(d.heavy + '+ product', [this.prodR[0], this.prodR[1], 9], 'dim');
    st.frameBox([-24, -LEN / 2 - 10, 0], [xe + 24, LEN / 2 + 10, ORG + 2], { yaw: -0.42, pitch: 0.24, zoom: 0.22, target: [this.sx(this.f) - xe / 2 - 4, 0, -2] });
    st.bounds = [[X0, Y0, -5], [X1, Y1, 30]];
    st.fog = 0.0009; st.shOff = 0.3;
    var anchors = [];
    for (j = 0; j < N; j++) (function (j) {
      anchors.push({ at: [self.sx(j) + PITCH / 2, -LEN / 2, AQ], html: function () {
        var aq = 0, org = 0, hv = 0, d0 = self.d, cut = d0.cut;
        for (var pos = 0; pos < 15; pos++) { var i = d0.ladder[pos], a = self.x[i][j], o = self.orgY(i, j); aq += a; org += o; if (pos > cut) hv += a; }
        return '<b>Stage ' + (j + 1) + '</b> · ' + (j < d0.extract ? 'extraction' : 'scrub') + (j === self.f ? ' · feed enters here' : '') + '<br>aqueous ' + aq.toFixed(1) + ' g/L, ' + (aq > 0 ? Math.round(hv / aq * 100) : 0) + '% ' + d0.heavy + ' and heavier<br>organic ' + org.toFixed(1) + ' g/L<br>free extractant ' + Math.round(self.phi[j] * 100) + '%';
      } });
    })(j);
    this.ui.anchors(st, anchors);
  };

  Sim.prototype.dynamic = function (o) {
    var d = this.d, N = this.N, st = this.st, self = this, ph = this.phase;
    var L = T0(), E = T0(), y0 = -LEN / 2 + 0.2, y1 = LEN / 2 - 0.2;
    for (var j = 0; j < N; j++) {
      var x0 = this.sx(j) + 0.3, x1 = this.sx(j + 1) - 0.3, ac = this.aqC(j), oc = this.orgC(j);
      box(L, x0, y0, 0.4, x1, y1, AQ, ac, 0, true);
      box(L, x0, y0, AQ, x1, y1, ORG, oc, 0, true);
      // Free extractant: a light strip along the front edge.
      var f = this.phi[j], sc = f < 0.3 ? PAL.fail : f < 0.5 ? PAL.warn : PAL.action;
      box(E, x0 + 0.2, -LEN / 2 - 0.35, ORG + 0.35, x0 + 0.2 + (x1 - x0 - 0.4) * Math.max(f, 0.05), -LEN / 2 - 0.1, ORG + 0.55, sc, 1, true);
    }
    // Product tanks at each end, filled with what leaves.
    var raff = this.tint(WATER, function (i) { return self.x[i][0] * 0.6; });
    var prod = this.tint(WATER, function (i) { return self.orgY(i, N - 1) * 0.6; });
    cyl(L, [this.prodL[0], this.prodL[1], 0], [this.prodL[0], this.prodL[1], 6], 5, raff, 32);
    cyl(L, [this.prodR[0], this.prodR[1], 0], [this.prodR[0], this.prodR[1], 6], 5, prod, 32);
    st.mesh('liquids', L, null, { rough: 0.32, shadow: false });
    st.mesh('strips', E, null, { lit: false, emis: 1.4, shadow: false });
    // Flows: organic to the right on top, aqueous to the left below.
    var Gl = { p: [], c: [], s: [] }, xe = this.sx(N);
    var oS = this.running ? this.O : 0, aS = this.running ? this.A(0) : 0;
    for (var k = 0; k < 90; k++) {
      var u = (k / 90 + ph * 0.004 * oS) % 1, yy = -LEN / 2 + 1 + ((k * 0.37) % 1) * (LEN - 2);
      Gl.p.push(u * xe, yy, ORG + 0.1); Gl.c.push(0.22, 0.2, 0.12); Gl.s.push(0.9);
      var v = 1 - (k / 90 + ph * 0.004 * aS) % 1;
      Gl.p.push(v * xe, -LEN / 2 + 0.15, 0.9 + ((k * 0.61) % 1) * 0.8); Gl.c.push(0.12, 0.17, 0.2); Gl.s.push(0.8);
    }
    var fx = this.sx(this.f) + PITCH / 2;
    for (k = 0; k < 6; k++) { var z = 9 - ((k / 6 + ph * 0.05) % 1) * (9 - ORG); Gl.p.push(fx, 0, z); Gl.c.push(0.7, 0.62, 0.85); Gl.s.push(2.4); }
    st.glow('flow', Gl, { gain: 1 });
  };

  Sim.prototype.frame = function (dt) {
    if (!this.d) return false;
    if (this.running && document.visibilityState === 'visible') {
      for (var k = 0; k < this.speed; k++) this.step(0.25);
      var o = this.outputs();
      this.hist.push([this.t, o.lightRec, o.heavyRec, o.extPur]);
      if (this.hist.length > 1200) this.hist = this.hist.filter(function (_, i) { return i % 2 === 0; });
      this.phase += dt * 60;
      this.o = o; this.tell(o); this.trend();
    }
    this.dynamic(this.o || this.outputs());
    return true;
  };

  Sim.prototype.trend = function () {
    var cv = this.root.querySelector('canvas.trend'), g = cv.getContext('2d'), dpr = window.devicePixelRatio || 1, W = cv.clientWidth, H = cv.clientHeight;
    if (cv.width !== W * dpr || cv.height !== H * dpr) { cv.width = W * dpr; cv.height = H * dpr; }
    g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, W, H);
    var l = 40, r = 8, t = 10, b = 22, h = this.hist, T = Math.max(this.t, 24);
    g.fillStyle = '#8d959e'; g.font = '11px system-ui'; g.strokeStyle = 'rgba(255,255,255,.07)';
    [0, 0.5, 1].forEach(function (v) { var y = t + (1 - v) * (H - t - b); g.beginPath(); g.moveTo(l, y); g.lineTo(W - r, y); g.stroke(); g.fillText(Math.round(v * 100) + '%', 4, y + 4); });
    g.fillText('hours since start-up (' + (T / 24).toFixed(0) + ' days)', l, H - 5);
    var ss = this.d.steady;
    var line = function (k, col, steady) {
      var y = t + (1 - steady) * (H - t - b);
      g.setLineDash([5, 4]); g.strokeStyle = col; g.globalAlpha = 0.55; g.beginPath(); g.moveTo(l, y); g.lineTo(W - r, y); g.stroke(); g.setLineDash([]); g.globalAlpha = 1;
      g.beginPath(); h.forEach(function (p, i) { var x = l + p[0] / T * (W - l - r), yy = t + (1 - p[k]) * (H - t - b); if (i) g.lineTo(x, yy); else g.moveTo(x, yy); });
      g.lineWidth = 2; g.stroke(); g.lineWidth = 1;
    };
    line(1, LIGHT_HEX, ss.light_recovery);
    line(2, HEAVY_HEX, ss.heavy_recovery);
    var d = this.d;
    [[LIGHT_HEX, 'La–' + d.light + ' recovered to the raffinate'], [HEAVY_HEX, d.heavy + ' and heavier recovered to the organic'], ['#8d959e', 'dashed: the solver’s steady state']].forEach(function (x, i) {
      g.fillStyle = x[0]; g.fillRect(W - 300, t + (H - t - b) * 0.55 + i * 15, 10, 3); g.fillStyle = '#8d959e'; g.fillText(x[1], W - 285, t + (H - t - b) * 0.55 + 5 + i * 15);
    });
  };

  Sim.prototype.tell = function (o) {
    var d = this.d, days = this.t / 24, ss = d.steady, N = this.N, ui = this.ui;
    var dev = 0, tot = 0;
    for (var i = 0; i < 15; i++) for (var j = 0; j < N; j++) { dev += Math.abs(this.x[i][j] - ss.x[j][i]); tot += ss.x[j][i]; }
    var off = tot > 0 ? dev / tot : 1, minPhi = Math.min.apply(null, Array.prototype.slice.call(this.phi)), m3 = this.t * d.feed_m3h, txt, sub;
    ui.clock.textContent = 'Hour ' + this.t.toFixed(0) + ' · day ' + days.toFixed(1) + ' · ' + m3.toFixed(0) + ' m³ of feed in';
    ui.kpi([[(o.lightRec * 100).toFixed(1) + '%', 'La–' + d.light + ' recovered', ''], [(o.heavyRec * 100).toFixed(1) + '%', d.heavy + '+ recovered', ''], [(o.extPur * 100).toFixed(1) + '%', d.heavy + '+ product purity', 'gold']]);
    var k = this.root.querySelectorAll('.kpi b'); if (k.length === 3) { k[0].style.color = LIGHT_HEX; k[1].style.color = HEAVY_HEX; }
    if (this.t === 0) { sub = 'Full of scrub acid and barren organic.'; txt = 'The battery is full of scrub acid and barren organic. Press play to start the feed.'; }
    else {
      sub = off < 0.01 ? 'Settled on the solver’s steady state.' : 'Filling: the separation front is still moving.';
      txt = 'Hour ' + this.t.toFixed(0) + ' (day ' + days.toFixed(1) + '), ' + m3.toFixed(0) + ' m³ of feed in. ' + d.light + ' and lighter leave in the aqueous raffinate on the left at ' + (o.lightRec * 100).toFixed(1) + '% recovery, the liquor faintly green with praseodymium; ' + d.heavy + ' and heavier leave on the organic to the right at ' + (o.heavyRec * 100).toFixed(1) + '%, which neodymium turns lilac. ' +
        (off < 0.01 ? 'The battery has settled on the steady state the solver predicts (within 1%).' : 'The profile is still ' + (off * 100).toFixed(0) + '% away from steady state: the dashed lines are where it is heading.') +
        (minPhi < 0.3 ? ' Some stages are nearly out of free extractant (red strips): the organic is overloaded, so separation suffers.' : '');
      if (this.k !== 1 || this.val('sx_o') !== 1 || this.val('sx_s') !== 1 || this.cf !== 1 || this.swing) { sub = 'Off design: watch the colour front move.'; txt += ' You have moved the plant off its design: watch the lilac front travel through the stages.'; }
    }
    ui.say(sub, txt);
    ui.legendSw('What each liquid carries', [[[0.62, 0.86, 0.5], 'praseodymium (light group)'], [[0.75, 0.58, 0.93], 'neodymium (heavy group)'], [STRAW, 'barren organic']]);
  };

  document.querySelectorAll('[data-view=sx]').forEach(function (el) { new Sim(el); });
})();
