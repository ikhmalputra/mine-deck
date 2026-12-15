// Mine Deck: the gold plant, running, on the shared stage. Ore is crushed
// and milled, gravity takes the free gold, and the carbon-in-leach tanks
// dissolve the rest and load it onto carbon that moves against the slurry.
// Each tank is well mixed; the same equations as the E17 CIL steady-state
// solver, stepped in time (semi-implicit, so any step is stable). All plant
// numbers come from /processing/gold.json. The plant's layout, and the size
// of the gold bars, are drawn for legibility, not to a design.
(function () {
  'use strict';
  var S = window.MineStage;
  if (!S) return;
  var PAL = S.PAL, M = S.m, T0 = S.T0, box = S.box, cyl = S.cylinder, beam = S.beam, along = S.along;
  var OZ = 31.1035, BAR_OZ = 400, TR = 8.5, TH = 15, GAP = 21;
  var SLURRY = [0.36, 0.31, 0.27];

  function Gold(root) {
    this.root = root;
    this.ui = new S.UI(root);
    this.st = new S.Stage(root.querySelector('.view'));
    if (!this.st.ok) { this.ui.say('', 'This browser has no WebGL, so the plant cannot draw.'); this.ui.ready(); return; }
    var self = this, ui = this.ui;
    ui.play.addEventListener('click', function () { self.running = !self.running; ui.playing(self.running); });
    root.querySelector('.restart').addEventListener('click', function () { self.reset(); });
    root.querySelectorAll('.ev').forEach(function (b) {
      b.addEventListener('click', function () {
        self.events[b.dataset.ev] = self.t + ({ spike: 12, cn: 8, carbon: 24 })[b.dataset.ev]; self.upset = true; self.upsetAt = self.t;
        ui.set('g_speed', 0.5); // slow down so the upset can be watched passing through
      });
    });
    ui.say('Loading the plant…');
    fetch('/processing/gold.json' + location.search).then(function (r) { return r.json(); }).then(function (d) {
      if (d.error || d.steady.error) { ui.say('', d.error || d.steady.error); ui.ready(); return; }
      self.d = d; self.build(); self.reset(); self.running = true; ui.playing(true); ui.ready();
      self.st.onframe = function (dt) { return self.frame(dt); };
    });
  }

  Gold.prototype.val = function (n) { return this.ui.val(n); };

  Gold.prototype.reset = function () {
    var n = this.d.train.tanks, b = this.d.train.barren_carbon;
    this.L = new Float64Array(n); this.R = new Float64Array(n); this.c = new Float64Array(n); this.q = new Float64Array(n).fill(b);
    this.t = 0; this.upset = false; this.hist = []; this.poured = 0; this.cash = 0; this.fed = 0; this.events = {}; this.phase = 0; this.bars = -1; this.acc = 0;
  };

  // The plant's state of the controls and events at this moment.
  Gold.prototype.now = function () {
    var d = this.d, tr = d.train, self = this, on = function (k) { return self.events[k] && self.t < self.events[k]; };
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
    if (need > kw) { var E = kw / F, inv = E / (10 * d.grind.wi) + 1 / Math.sqrt(d.grind.f80); p80 = 1 / (inv * inv); }
    return { F: F, head: head, Q: Q, tau: tau, Cm: Cm, G: G, k: k, s0: s0, Lf: s0 * tr.leachable, Rf: s0 * (1 - tr.leachable), SW: F / Q, power: need / kw, p80: p80, on: on };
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
    var d = this.d, tr = d.train, n = tr.tanks, s0 = m.s0, elu = m.G * Math.max(this.q[0] - tr.barren_carbon, 0);
    var leach = s0 > 0 ? elu / (m.F * s0) : 0, lost = m.F * (this.L[n - 1] + this.R[n - 1]) + m.Q * this.c[n - 1];
    return { leach: leach, plant: d.gravity + (1 - d.gravity) * leach, lost: s0 > 0 ? lost / (m.F * s0) : 0, soluble: this.c[n - 1] };
  };

  // ---------- the plant in 3-D ----------
  Gold.prototype.tx = function (j) { return 30 + j * GAP; };

  Gold.prototype.build = function () {
    var d = this.d, n = d.train.tanks, st = this.st, self = this, tx = function (j) { return self.tx(j); }, xe = tx(n - 1);
    // Ground: a cleared laterite platform cut into the forested hills.
    var X0 = -420, X1 = xe + 420, Y0 = -330, Y1 = 330, sx0 = -200, sx1 = xe + 210, sy0 = -95, sy1 = 90;
    var site = function (x, y) { return x > sx0 && x < sx1 && y > sy0 && y < sy1; };
    this.land = new S.Landscape(st, { cx: (sx0 + sx1) / 2, cy: (sy0 + sy1) / 2, hx: (sx1 - sx0) / 2 + 25, hy: (sy1 - sy0) / 2 + 25, z0: 0, margin: 1100, step: 8, feather: 420, trees: { R: 700, s: 9 },
      siteZ: function () { return -0.05; },
      siteCol: function (x, y) {
        if (site(x, y)) {
          var n0 = S.fbm(x / 40, y / 40), road = Math.abs(y + 70) < 4.5 || (Math.abs(x + 150) < 4.5 && y < -27) || (Math.abs(x - 210) < 4 && y > -70);
          if (road) return M.scl([0.4, 0.33, 0.27], 0.9 + 0.15 * S.fbm(x / 6, y / 6));
          if (Math.hypot(x + 150, y) < 40) return M.scl([0.5, 0.33, 0.23], 0.85 + 0.3 * n0);
          return M.scl([0.52, 0.4, 0.3], 0.82 + 0.3 * n0 + 0.08 * S.fbm(x / 7, y / 7));
        }
        var dx = Math.max(sx0 - x, x - sx1, 0), dy = Math.max(sy0 - y, y - sy1, 0);
        return Math.hypot(dx, dy) < 34 + 22 * S.fbm(x / 30, y / 30) ? M.scl(PAL.cleared, 0.85 + 0.3 * S.fbm(x / 25, y / 25)) : null;
      } });
    this.land.plant();
    // Materials: painted tanks, galvanised steel, safety-yellow rails and
    // machines, cladding, zincalume roofs, concrete, earth, water.
    var Tpaint = T0(), Tsteel = T0(), Tyel = T0(), Twall = T0(), Troof = T0(), Tconc = T0(), Tdark = T0(), Tore = T0(), Tearth = T0(), Twater = T0(), Tglass = T0();
    var PAINT = [0.78, 0.79, 0.76], RIB = [0.62, 0.64, 0.62], GALV = [0.6, 0.63, 0.65], YEL = [0.86, 0.66, 0.16], WALL = [0.66, 0.67, 0.62], ROOF = [0.55, 0.58, 0.6], BLUE = [0.22, 0.36, 0.5];
    // A building with a gable roof along x, and a few doors.
    var shed = function (x0, y0, x1, y1, ze, zr, wall, roof) {
      box(Twall, x0, y0, 0, x1, y1, ze, wall || WALL, 0, true);
      var ym = (y0 + y1) / 2, o = 0.7;
      S.quad(roof ? Tglass : Troof, [x0 - o, y0 - o, ze - 0.3], [x1 + o, y0 - o, ze - 0.3], [x1 + o, ym, zr], [x0 - o, ym, zr], roof || ROOF);
      S.quad(roof ? Tglass : Troof, [x1 + o, y1 + o, ze - 0.3], [x0 - o, y1 + o, ze - 0.3], [x0 - o, ym, zr], [x1 + o, ym, zr], roof || ROOF);
      S.tri(Twall, [x0, y0, ze], [x0, ym, zr], [x0, y1, ze], wall || WALL); S.tri(Twall, [x1, y1, ze], [x1, ym, zr], [x1, y0, ze], wall || WALL);
      for (var dx = x0 + 4; dx < x1 - 4; dx += 9) box(Tdark, dx, y0 - 0.15, 0, dx + 4, y0 + 0.1, Math.min(4.5, ze - 1), [0.32, 0.34, 0.36]);
    };
    // Handrail around a circle, at height z.
    var railRing = function (c, r, z) {
      var n = Math.max(12, Math.round(r * 3));
      for (var k = 0; k < n; k++) {
        var a0 = k / n * 2 * Math.PI, a1 = (k + 1) / n * 2 * Math.PI, p0 = [c[0] + Math.cos(a0) * r, c[1] + Math.sin(a0) * r], p1 = [c[0] + Math.cos(a1) * r, c[1] + Math.sin(a1) * r];
        beam(Tyel, [p0[0], p0[1], z + 1.1], [p1[0], p1[1], z + 1.1], 0.07, 0.07, YEL);
        beam(Tyel, [p0[0], p0[1], z], [p0[0], p0[1], z + 1.1], 0.07, 0.07, YEL);
      }
    };
    var railLine = function (a, b, z) {
      var L = Math.hypot(b[0] - a[0], b[1] - a[1]), n = Math.max(1, Math.round(L / 2));
      beam(Tyel, [a[0], a[1], z + 1.1], [b[0], b[1], z + 1.1], 0.07, 0.07, YEL);
      for (var k = 0; k <= n; k++) { var x = M.lerp(a[0], b[0], k / n), y = M.lerp(a[1], b[1], k / n); beam(Tyel, [x, y, z], [x, y, z + 1.1], 0.07, 0.07, YEL); }
    };
    // A rigid haul truck, a loader, a light vehicle.
    var truck = function (x, y, yaw, sc) {
      var c = Math.cos(yaw), sn = Math.sin(yaw), P = function (u, v, w) { return [x + (u * c - v * sn) * sc, y + (u * sn + v * c) * sc, w * sc]; };
      var bx = function (u0, v0, w0, u1, v1, w1, col, T) {
        var A = [P(u0, v0, w0), P(u1, v0, w0), P(u1, v1, w0), P(u0, v1, w0), P(u0, v0, w1), P(u1, v0, w1), P(u1, v1, w1), P(u0, v1, w1)];
        S.quad(T, A[4], A[5], A[6], A[7], col); S.quad(T, A[0], A[1], A[5], A[4], col); S.quad(T, A[1], A[2], A[6], A[5], col); S.quad(T, A[2], A[3], A[7], A[6], col); S.quad(T, A[3], A[0], A[4], A[7], col);
      };
      bx(-4.5, -2.6, 2.4, 3.2, 2.6, 4.6, YEL, Tyel); bx(-4.8, -2.8, 4.6, 2.6, 2.8, 5.4, [0.5, 0.38, 0.28], Tore);
      bx(3.2, -2.4, 2.2, 5.2, 2.4, 4.6, YEL, Tyel); bx(3.6, -1.6, 4.6, 5.0, 0.6, 6.0, [0.2, 0.24, 0.27], Tglass);
      [[-3, -2.6], [-3, 2.6], [3.6, -2.4], [3.6, 2.4]].forEach(function (w) { cyl(Tdark, P(w[0], w[1] - 0.9 * Math.sign(w[1]), 1.5), P(w[0], w[1] + 0.2 * Math.sign(w[1]), 1.5), 1.5 * sc, PAL.rubber, 12); });
    };
    // Ore stockpile on the ROM pad, a loader feeding the crusher bin.
    cyl(Tore, [-150, 0, 0], [-150, 0, 17], 27, PAL.laterite, 28, 0, true, 0.6);
    truck(-150, -48, 1.57, 1); truck(-118, -24, 2.5, 0.8); truck(-60, -70, 0, 1);
    // Crusher house and the ROM bin on top.
    shed(-114, -9, -96, 9, 12, 14, [0.72, 0.7, 0.62]);
    cyl(Tsteel, [-105, 0, 12], [-105, 0, 19], 2.5, GALV, 16, 0, true, 7.5);
    railLine([-112, -8], [-98, -8], 19); railLine([-112, 8], [-98, 8], 19);
    // A covered conveyor on a truss gantry, on A-frame legs.
    var c0 = [-98, 0, 11], c1 = [-44, 0, 21], cd = M.norm(M.sub(c1, c0));
    beam(Tdark, c0, c1, 2.2, 0.5, PAL.rubber);
    for (var k = 0; k <= 18; k++) {
      var cp = M.add(c0, M.scl(M.sub(c1, c0), k / 18));
      for (var q = 0; q < 6; q++) { var a0 = Math.PI * q / 6, a1 = Math.PI * (q + 1) / 6; if (k < 18) { var cn = M.add(c0, M.scl(M.sub(c1, c0), (k + 1) / 18)); S.quad(Troof, [cp[0], Math.cos(a0) * 1.8, cp[2] + 0.4 + Math.sin(a0) * 1.8], [cn[0], Math.cos(a0) * 1.8, cn[2] + 0.4 + Math.sin(a0) * 1.8], [cn[0], Math.cos(a1) * 1.8, cn[2] + 0.4 + Math.sin(a1) * 1.8], [cp[0], Math.cos(a1) * 1.8, cp[2] + 0.4 + Math.sin(a1) * 1.8], ROOF); } }
      [-1.9, 1.9].forEach(function (yy) { if (k < 18) { var cn2 = M.add(c0, M.scl(M.sub(c1, c0), (k + 1) / 18)); beam(Tsteel, [cp[0], yy, cp[2] - 1.6], [cn2[0], yy, cn2[2] - 1.6], 0.25, 0.25, GALV); beam(Tsteel, [cp[0], yy, cp[2] - 1.6], [cn2[0], yy, cn2[2] - 0.2], 0.15, 0.15, GALV); } });
      if (k % 4 === 2) { beam(Tsteel, [cp[0], -3.2, 0], [cp[0], -1.9, cp[2] - 1.6], 0.4, 0.4, GALV); beam(Tsteel, [cp[0], 3.2, 0], [cp[0], 1.9, cp[2] - 1.6], 0.4, 0.4, GALV); box(Tconc, cp[0] - 0.8, -4, 0, cp[0] + 0.8, 4, 0.5, PAL.concrete); }
    }
    void cd;
    // The mill: plinths, trunnion bearings, girth gear, gearbox and motor,
    // and the crane gantry over it.
    box(Tconc, -41, -7, 0, -35, 7, 3.6, PAL.concrete); box(Tconc, -21, -7, 0, -15, 7, 3.6, PAL.concrete);
    box(Tpaint, -40, -2.6, 3.6, -36, 2.6, 6.2, [0.3, 0.42, 0.5]); box(Tpaint, -20, -2.6, 3.6, -16, 2.6, 6.2, [0.3, 0.42, 0.5]);
    cyl(Tsteel, [-41, 0, 10], [-37, 0, 10], 3.0, GALV, 18); cyl(Tsteel, [-17, 0, 10], [-13, 0, 10], 3.0, GALV, 18);
    cyl(Tdark, [-24, 0, 10], [-22.8, 0, 10], 8.4, [0.24, 0.26, 0.28], 40);
    box(Tconc, -27, -16, 0, -9, -9, 1.2, PAL.concrete); box(Tpaint, -26, -15, 1.2, -19, -10, 5, [0.3, 0.42, 0.5]); cyl(Tpaint, [-18.5, -12.5, 3.4], [-10, -12.5, 3.4], 2.2, BLUE, 18);
    [[-46, -12], [-46, 12], [-8, -12], [-8, 12]].forEach(function (c) { beam(Tsteel, [c[0], c[1], 0], [c[0], c[1], 24], 0.8, 0.8, GALV); });
    beam(Tyel, [-46, -12, 24], [-8, -12, 24], 0.9, 1.2, YEL); beam(Tyel, [-46, 12, 24], [-8, 12, 24], 0.9, 1.2, YEL); beam(Tyel, [-30, -12, 25], [-30, 12, 25], 1.2, 1.4, YEL);
    // Cyclone tower: platform, handrails, the cluster; gravity concentrator below.
    box(Tsteel, -10, -5, 22, 2, 5, 22.6, GALV);
    railLine([-10, -5], [2, -5], 22.6); railLine([2, -5], [2, 5], 22.6); railLine([2, 5], [-10, 5], 22.6); railLine([-10, 5], [-10, -5], 22.6);
    [[-7, -2], [-7, 2], [-1, -2], [-1, 2]].forEach(function (c) { cyl(Tpaint, [c[0], c[1], 28], [c[0], c[1], 23], 1.3, PAINT, 14, 0, true, 0.35); });
    cyl(Tsteel, [-4, 0, 22.6], [-4, 0, 29], 0.9, GALV, 12);
    for (k = 0; k < 4; k++) { var lx = k < 2 ? -9.5 : 1.5, ly = k % 2 ? 4.5 : -4.5; beam(Tsteel, [lx, ly, 0], [lx, ly, 22], 0.6, 0.6, GALV); }
    beam(Tsteel, [-9.5, -4.5, 11], [1.5, -4.5, 11], 0.4, 0.4, GALV); beam(Tsteel, [-9.5, 4.5, 11], [1.5, 4.5, 11], 0.4, 0.4, GALV);
    cyl(Tpaint, [-4, 16, 0], [-4, 16, 4], 3, PAINT, 18); cyl(Tsteel, [-4, 16, 4], [-4, 16, 6], 3, GALV, 18, 0, true, 1.2);
    // Cyanide: a mixing tank inside a bunded, fenced area.
    box(Tconc, tx(0) - 23, 7, 0, tx(0) - 7, 22, 1.2, PAL.concrete);
    cyl(Tpaint, [tx(0) - 15, 14, 1.2], [tx(0) - 15, 14, 8], 3, [0.86, 0.87, 0.88], 20); railRing([tx(0) - 15, 14], 3, 8);
    // Leach tanks: ribbed shells, a bridge and agitator drive on each,
    // handrails round the top, launders between, a stair at the first.
    for (var j = 0; j < n; j++) {
      var X = tx(j);
      cyl(Tconc, [X, 0, 0], [X, 0, 0.8], TR + 1, PAL.concrete, 36);
      cyl(Tpaint, [X, 0, 0.8], [X, 0, TH], TR, PAINT, 40, 0, false);
      for (var r = 0; r < 20; r++) { var ra = r / 20 * 2 * Math.PI; beam(Tpaint, [X + Math.cos(ra) * (TR + 0.12), Math.sin(ra) * (TR + 0.12), 0.8], [X + Math.cos(ra) * (TR + 0.12), Math.sin(ra) * (TR + 0.12), TH], 0.3, 0.25, RIB); }
      cyl(Tpaint, [X, 0, TH - 0.4], [X, 0, TH], TR + 0.35, RIB, 40, 0, false);
      beam(Tsteel, [X - TR, 0, TH + 0.6], [X + TR, 0, TH + 0.6], 1.6, 1.2, GALV);
      box(Tpaint, X - 1.4, -1.2, TH + 1.2, X + 1.4, 1.2, TH + 3.2, BLUE); cyl(Tpaint, [X + 1.4, 0, TH + 2.2], [X + 4, 0, TH + 2.2], 0.9, BLUE, 12);
      railRing([X, 0], TR + 0.1, TH);
      if (j + 1 < n) { beam(Tdark, [X + TR, 3, TH - 1], [tx(j + 1) - TR, 3, TH - 1.4], 1.4, 1, GALV); beam(Tsteel, [X + TR, -1.5, TH + 0.4], [tx(j + 1) - TR, -1.5, TH + 0.4], 1.6, 0.2, GALV); railLine([X + TR, -2.3], [tx(j + 1) - TR, -2.3], TH + 0.5); }
    }
    for (k = 0; k < 6; k++) { var sz = k * 2.5; box(Tsteel, tx(0) - TR - 4, -6 - (k % 2) * 3, sz, tx(0) - TR - 1, -3 - (k % 2) * 3, sz + 0.3, GALV); }
    beam(Tsteel, [tx(0) - TR - 4, -9, 0], [tx(0) - TR - 4, -9, TH], 0.3, 0.3, GALV); beam(Tsteel, [tx(0) - TR - 1, -3, 0], [tx(0) - TR - 1, -3, TH], 0.3, 0.3, GALV);
    // Carbon line on a pipe rack; a pipe rack carrying water, air and reagents.
    beam(Tdark, [xe + 16, -11, TH + 3], [tx(0) - 6, -11, TH + 3], 0.9, 0.9, [0.2, 0.22, 0.25]);
    for (j = 0; j < n; j++) beam(Tdark, [tx(j), -11, TH + 3], [tx(j), -6, TH + 0.5], 0.6, 0.6, [0.2, 0.22, 0.25]);
    for (var px = tx(0) - 6; px <= xe + 16; px += 10.5) { beam(Tsteel, [px, -11, 0], [px, -11, TH + 2.5], 0.4, 0.4, GALV); }
    box(Tpaint, xe + 14, -14, 0, xe + 19, -8, 5, PAINT);
    for (px = -10; px <= xe; px += 12) { beam(Tsteel, [px, 22, 0], [px, 22, 6], 0.4, 0.4, GALV); beam(Tsteel, [px, 26, 0], [px, 26, 6], 0.4, 0.4, GALV); beam(Tsteel, [px, 22, 6], [px, 26, 6], 0.4, 0.4, GALV); }
    [[22.8, [0.25, 0.42, 0.6]], [24, [0.3, 0.55, 0.3]], [25.2, [0.85, 0.85, 0.85]]].forEach(function (pp) { cyl(Tpaint, [-10, pp[0], 6.6], [xe, pp[0], 6.6], 0.4, pp[1], 10); });
    // Elution, regeneration kiln and the gold room behind a security fence.
    var ex = tx(0) - 22;
    cyl(Tpaint, [ex, -30, 0], [ex, -30, 26], 2.4, PAINT, 20); cyl(Tsteel, [ex, -30, 26], [ex, -30, 28], 2.4, GALV, 20, 0, true, 0.6);
    for (k = 1; k < 5; k++) { box(Tsteel, ex - 4, -34, k * 6, ex + 4, -26, k * 6 + 0.3, GALV); }
    cyl(Tpaint, [ex + 7, -30, 0], [ex + 7, -30, 12], 2, PAINT, 16); cyl(Tpaint, [ex - 12, -26, 3], [ex - 2, -26, 5], 1.3, [0.4, 0.42, 0.44], 14);
    shed(ex + 14, -52, ex + 44, -38, 7, 9, [0.74, 0.73, 0.68]);
    box(Tconc, ex + 18, -64, 0, ex + 40, -55, 0.9, PAL.concrete);
    for (var fx = ex + 10; fx <= ex + 48; fx += 3) { beam(Tsteel, [fx, -67, 0], [fx, -67, 2.6], 0.1, 0.1, GALV); beam(Tsteel, [fx, -34, 0], [fx, -34, 2.6], 0.1, 0.1, GALV); }
    beam(Tglass, [ex + 10, -67, 1.3], [ex + 48, -67, 1.3], 0.05, 2.6, [0.5, 0.52, 0.5]); beam(Tglass, [ex + 10, -34, 1.3], [ex + 48, -34, 1.3], 0.05, 2.6, [0.5, 0.52, 0.5]);
    // Workshop, warehouse, offices, power station, reagents, water.
    shed(64, -93, 104, -76, 10, 13); shed(108, -93, 132, -80, 7, 9);
    shed(140, -92, 158, -82, 3.6, 5, [0.86, 0.84, 0.78], [0.3, 0.42, 0.56]); shed(162, -92, 180, -82, 3.6, 5, [0.86, 0.84, 0.78], [0.3, 0.42, 0.56]);
    for (k = 0; k < 5; k++) { var gy = -46 + k * 4.4; box(Tpaint, 176, gy, 0.4, 189, gy + 2.6, 3.3, [0.86, 0.86, 0.84]); cyl(Tsteel, [186, gy + 1.3, 3.3], [186, gy + 1.3, 7.5], 0.35, [0.3, 0.3, 0.3], 8); }
    box(Tconc, 172, -50, 0, 193, -22, 0.4, PAL.concrete);
    cyl(Tpaint, [202, -38, 0], [202, -38, 7], 4, PAINT, 22); cyl(Tpaint, [202, -27, 0], [202, -27, 7], 4, PAINT, 22);
    cyl(Tpaint, [70, 52, 0], [70, 52, 18], 3.2, [0.85, 0.85, 0.83], 20); cyl(Tpaint, [70, 52, 18], [70, 52, 21], 3.2, [0.85, 0.85, 0.83], 20, 0, true, 0.6);
    shed(78, 44, 100, 62, 7, 9);
    cyl(Tpaint, [118, 52, 0], [118, 52, 8], 6, [0.5, 0.58, 0.55], 28); cyl(Tpaint, [134, 52, 0], [134, 52, 8], 6, [0.5, 0.58, 0.55], 28);
    // Light towers around the plant.
    [[-80, -30], [20, -40], [160, 10], [-60, 40], [60, -60]].forEach(function (lp) { beam(Tsteel, [lp[0], lp[1], 0], [lp[0], lp[1], 18], 0.4, 0.4, GALV); box(Tyel, lp[0] - 1.2, lp[1] - 0.4, 17.5, lp[0] + 1.2, lp[1] + 0.4, 18.6, YEL); });
    // Tailings storage: an earth embankment (grassed outside, laterite crest),
    // a grey beach sloping from the spigots, a murky pond, a decant tower.
    var dam = [xe + 120, 30], DX = 60, DY = 42, crest = 9;
    var ring = function (ox, oy, ix, iy, z0, z1, col) {
      var A = [[-ox, -oy], [ox, -oy], [ox, oy], [-ox, oy]], B = [[-ix, -iy], [ix, -iy], [ix, iy], [-ix, iy]];
      for (var e = 0; e < 4; e++) { var f = (e + 1) % 4; S.quad(Tearth, [dam[0] + A[e][0], dam[1] + A[e][1], z0], [dam[0] + A[f][0], dam[1] + A[f][1], z0], [dam[0] + B[f][0], dam[1] + B[f][1], z1], [dam[0] + B[e][0], dam[1] + B[e][1], z1], col); }
    };
    ring(DX + 14, DY + 14, DX + 2, DY + 2, 0, crest, [0.34, 0.42, 0.22]);
    ring(DX + 2, DY + 2, DX - 2, DY - 2, crest, crest, [0.55, 0.36, 0.24]);
    ring(DX - 2, DY - 2, DX - 10, DY - 10, crest, 4, [0.5, 0.36, 0.26]);
    var bn = 24;
    for (var bi = 0; bi < bn; bi++) for (var bj = 0; bj < bn; bj++) {
      var bz = function (i, jj) { var x = dam[0] - DX + 10 + (2 * DX - 20) * i / bn; return 4 + 4.2 * Math.max(0, 1 - (x - dam[0] + DX - 10) / (1.3 * DX)) + 0.25 * S.fbm(i * 0.7, jj * 0.7); };
      var X0 = dam[0] - DX + 10 + (2 * DX - 20) * bi / bn, X1 = dam[0] - DX + 10 + (2 * DX - 20) * (bi + 1) / bn, Y0 = dam[1] - DY + 10 + (2 * DY - 20) * bj / bn, Y1 = dam[1] - DY + 10 + (2 * DY - 20) * (bj + 1) / bn;
      var wet = Math.min(1, Math.max(0, (X0 - dam[0]) / DX + 0.3));
      S.quad(Tearth, [X0, Y0, bz(bi, bj)], [X1, Y0, bz(bi + 1, bj)], [X1, Y1, bz(bi + 1, bj + 1)], [X0, Y1, bz(bi, bj + 1)], S.mix([0.62, 0.6, 0.56], [0.4, 0.39, 0.37], wet));
    }
    S.quad(Twater, [dam[0] - DX + 4, dam[1] - DY + 4, 5.1], [dam[0] + DX - 4, dam[1] - DY + 4, 5.1], [dam[0] + DX - 4, dam[1] + DY - 4, 5.1], [dam[0] - DX + 4, dam[1] + DY - 4, 5.1], [0.24, 0.29, 0.27]);
    cyl(Tconc, [dam[0] + 34, dam[1], 2], [dam[0] + 34, dam[1], 9], 2.2, PAL.concrete, 16);
    beam(Tsteel, [dam[0] + 34, dam[1], 9], [dam[0] + DX, dam[1], crest + 0.5], 1.2, 0.3, GALV);
    // Tailings pipe along the crest, spigots onto the beach.
    beam(Tdark, [xe + TR, 4, 2], [dam[0] - DX - 6, dam[1], crest + 0.6], 0.8, 0.8, [0.2, 0.22, 0.25]);
    beam(Tdark, [dam[0] - DX - 1, dam[1] - DY, crest + 0.6], [dam[0] - DX - 1, dam[1] + DY, crest + 0.6], 0.8, 0.8, [0.2, 0.22, 0.25]);
    st.mesh('paint', Tpaint, null, { metal: 0.15, rough: 0.5 });
    st.mesh('steel', Tsteel, null, { metal: 0.75, rough: 0.42 });
    st.mesh('yellow', Tyel, null, { metal: 0.2, rough: 0.45 });
    st.mesh('walls', Twall, null, { rough: 0.62, metal: 0.25, tex: 5 });
    st.mesh('roofs', Troof, null, { metal: 0.7, rough: 0.34, tex: 5 });
    st.mesh('glass', Tglass, null, { metal: 0.3, rough: 0.3 });
    st.mesh('dark', Tdark, null, { metal: 0.4, rough: 0.6 });
    st.mesh('conc', Tconc, null, { rough: 0.9 });
    st.mesh('ore', Tore, null, { rough: 1, tex: 2 });
    st.mesh('earth', Tearth, null, { rough: 0.95, tex: 2 });
    st.mesh('water', Twater, null, { rough: 0.12 });
    this.dam = dam; this.ex = ex;
    // Flow paths.
    var tz = TH - 1.2;
    this.paths = {
      ore: [[-150, 0, 17], [-105, 0, 19], [-105, 0, 12.5], c0, c1, [-40, 0, 13]],
      slurry: [[-16, 0, 8], [-4, 0, 26], [-4, 0, 22], [-4, 10, 8], [tx(0) - 15, 12, 7], [tx(0) - TR + 1, 3, tz]].concat(Array.apply(null, Array(n)).map(function (_, j) { return [tx(j) + TR - 1, 3, tz]; })).concat([[xe + TR, 4, 2], [dam[0] - 66, dam[1], 9.6], [dam[0] - 61, dam[1], 9.6], [dam[0] - 45, dam[1], 8]]),
      carbon: [[xe + 16, -11, TH + 3], [tx(0) - 6, -11, TH + 3], [ex, -30, 30], [ex, -30, 2]],
      gold: [[ex + 7, -30, 12], [ex + 14, -45, 4], [ex + 29, -58, 1.5]],
      grav: [[-4, 16, 6], [ex + 14, -45, 4], [ex + 29, -58, 1.5]]
    };
    // Fixed spots on each tank surface for the carbon glints.
    this.spots = []; for (k = 0; k < 18; k++) { var r = Math.sqrt((k * 0.618) % 1) * (TR - 1.2), a = k * 2.4; this.spots.push([Math.cos(a) * r, Math.sin(a) * r]); }
    st.clearLabels();
    [['Ore stockpile', [-150, 0, 22]], ['Mill', [-28, 0, 22]], ['Leach tanks', [tx(Math.floor(n / 2)), 0, TH + 6]], ['Gold room', [ex + 29, -45, 12]], ['Tailings', [dam[0], dam[1], 8]]].forEach(function (l) { st.label(l[0], l[1], 'dim'); });
    st.cutaway = 0.72; // hide trees between the low camera and the plant
    st.frameBox([-185, -60, 0], [dam[0] + 40, 75, 30], { yaw: -0.42, pitch: 0.46, zoom: 0.5 });
    st.bounds = [[X0, Y0, -10], [X1, Y1, 60]];
    st.fog = 0.00016; st.shOff = 0.4;
    // Hover: live numbers for each unit.
    var anchors = [
      { at: [-150, 0, 10], html: function () { return '<b>Ore stockpile</b><br>' + Math.round(self.m.F) + ' t/h at ' + self.m.head.toFixed(2) + ' g/t'; } },
      { at: [-28, 0, 10], html: function () { return '<b>Ball mill</b><br>' + Math.round(self.m.power * 100) + '% of installed power<br>grind P80 ' + Math.round(self.m.p80) + ' µm'; } },
      { at: [-4, 16, 4], html: function () { return '<b>Gravity concentrator</b><br>takes ' + Math.round(d.gravity * 100) + '% of the gold straight to the gold room'; } },
      { at: [ex + 29, -45, 4], html: function () { return '<b>Gold room</b><br>' + Math.round(self.poured).toLocaleString() + ' oz poured (' + Math.floor(self.poured / BAR_OZ) + ' bars of 400 oz)'; } },
      { at: [dam[0], dam[1], 3], html: function () { return '<b>Tailings</b><br>' + (self.o.lost * (1 - d.gravity) * 100).toFixed(1) + '% of the gold leaves here<br>' + self.o.soluble.toFixed(3) + ' mg/L still in solution'; } }
    ];
    for (j = 0; j < n; j++) (function (j) {
      anchors.push({ at: [tx(j), 0, TH], html: function () { return '<b>Leach tank ' + (j + 1) + '</b><br>' + self.c[j].toFixed(3) + ' mg/L gold in solution<br>' + Math.round(self.q[j]) + ' g/t on the carbon<br>' + (self.L[j] + self.R[j]).toFixed(2) + ' g/t left in the ore'; } });
    })(j);
    this.ui.anchors(st, anchors);
  };

  // Things that move or change colour: mill shell, tank surfaces, bars, flows.
  Gold.prototype.dynamic = function (m, o) {
    var d = this.d, tr = d.train, n = tr.tanks, st = this.st, self = this, ph = this.phase;
    // Mill shell turning: liner bolt rows go round with it.
    var Mi = T0(), seg = 28, rot = ph * 0.9 * m.F / d.tph;
    for (var s = 0; s < seg; s++) {
      var a0 = s / seg * 2 * Math.PI + rot, a1 = (s + 1) / seg * 2 * Math.PI + rot, col = s % 7 === 0 ? [0.3, 0.32, 0.34] : [0.5, 0.56, 0.55];
      var p = function (a, x) { return [x, Math.cos(a) * 7.5, 10 + Math.sin(a) * 7.5]; };
      S.quad(Mi, p(a0, -37), p(a1, -37), p(a1, -17), p(a0, -17), col);
    }
    cyl(Mi, [-37, 0, 10], [-36, 0, 10], 8.2, [0.3, 0.32, 0.35], 28);
    st.mesh('mill', Mi, null, { metal: 0.35, rough: 0.5, shadow: false });
    // Tank surfaces: slurry tinted by the gold dissolved in it.
    var Su = T0(), cmax = Math.max.apply(null, d.steady.solution.concat([0.05])) * 1.6;
    for (var j = 0; j < n; j++) cyl(Su, [this.tx(j), 0, TH - 1.3], [this.tx(j), 0, TH - 1.2], TR - 0.15, S.mix(SLURRY, PAL.gold(0.9), Math.min(1, this.c[j] / cmax) * 0.45), 36, 0, true);
    st.mesh('surf', Su, null, { rough: 0.25, shadow: false });
    // Gold bars on the pour floor (drawn large enough to see).
    var bars = Math.min(Math.floor(this.poured / BAR_OZ), 120);
    if (bars !== this.bars) {
      this.bars = bars; var B = T0(), ex = this.ex;
      for (var b = 0; b < bars; b++) {
        var layer = Math.floor(b / 24), i = b % 24, bx = ex + 20 + (i % 8) * 2.5 + (layer % 2) * 0.6, by = -62.5 + Math.floor(i / 8) * 1.6, bz = 0.9 + layer * 0.75;
        box(B, bx, by, bz, bx + 2, by + 1.1, bz + 0.7, [0.95, 0.72, 0.28]);
      }
      st.mesh('bars', B, null, { metal: 1, rough: 0.22, shadow: false });
    }
    // Flows as moving glows.
    var Gl = { p: [], c: [], s: [] }, P = this.paths, push = function (pt, c, sz) { Gl.p.push(pt[0], pt[1], pt[2]); Gl.c.push(c[0], c[1], c[2]); Gl.s.push(sz); };
    var rate = m.F / d.tph, oreC = m.on('spike') ? [1, 0.75, 0.3] : [0.55, 0.36, 0.22];
    for (var k = 0; k < 40; k++) push(along(P.ore, k / 40 + ph * 0.02 * rate), oreC, 3.5);
    for (k = 0; k < 120; k++) push(along(P.slurry, k / 120 + ph * 0.006 * rate), [0.32, 0.36, 0.4], 3.2);
    var gm = m.G / (tr.carbon_t_d / 24), load = Math.min(1, (this.q[0] - tr.barren_carbon) / (Math.max.apply(null, d.steady.carbon) || 1));
    for (k = 0; k < 40; k++) { var f = k / 40 + ph * 0.012 * gm; push(along(P.carbon, f), S.mix([0.3, 0.34, 0.4], [1, 0.78, 0.3], Math.min(1, (f % 1) * 1.6) * load), 2.6); }
    var goldFlow = Math.min(1, o.plant);
    for (k = 0; k < 10; k++) push(along(P.gold, k / 10 + ph * 0.03), M.scl([1, 0.78, 0.3], 0.4 + goldFlow), 3.4);
    for (k = 0; k < 8; k++) push(along(P.grav, k / 8 + ph * 0.025), [1, 0.78, 0.3], 2.8);
    // Gold glinting on the carbon in each tank, brighter as it loads.
    var qmax = Math.max.apply(null, d.steady.carbon) * 1.3, dots = Math.round(18 * Math.min(1.5, m.Cm / (tr.carbon_g_l * tr.tank_m3 / 1000)));
    for (j = 0; j < n; j++) for (k = 0; k < Math.min(dots, 18); k++) {
      var sp = this.spots[k], tw = 0.6 + 0.4 * Math.sin(ph * 3 + k * 1.7 + j);
      push([this.tx(j) + sp[0], sp[1], TH - 1.1], M.scl([1, 0.8, 0.35], Math.min(1, this.q[j] / qmax) * tw), 2.2);
    }
    // Alarms.
    if (m.on('cn')) push([this.tx(0) - 15, 14, 9], PAL.fail, 26);
    if (m.on('carbon')) push([this.tx(n - 1) + 16.5, -11, 7], PAL.fail, 26);
    if (m.power > 1.001) push([-10, -7, 7], PAL.fail, 22);
    st.glow('flow', Gl, { gain: 1 });
  };

  Gold.prototype.frame = function (dt) {
    if (!this.d) return false;
    if (this.running) {
      this.acc += dt;
      if (this.acc > 0.03 || !this.m) {
        this.acc = 0;
        var h = this.val('g_speed') / 6, sdt = 0.1, steps = Math.max(1, Math.round(h / sdt)), m;
        for (var i = 0; i < steps; i++) m = this.step(h / steps);
        var o = this.outputs(m);
        this.hist.push([this.t, o.leach, o.plant, m.head]);
        if (this.hist.length > 4000) this.hist = this.hist.filter(function (_, k) { return k % 2 === 0; });
        this.m = m; this.o = o;
        this.tell(m, o); this.trend(o);
      }
      this.phase += dt * 6;
    } else if (!this.m) { this.m = this.now(); this.o = this.outputs(this.m); }
    this.dynamic(this.m, this.o);
    return true;
  };

  Gold.prototype.trend = function (o) {
    var cv = this.root.querySelector('canvas.trend'), g = cv.getContext('2d'), dpr = window.devicePixelRatio || 1, W = cv.clientWidth, H = cv.clientHeight;
    if (cv.width !== W * dpr || cv.height !== H * dpr) { cv.width = W * dpr; cv.height = H * dpr; }
    g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, W, H);
    // A narrow chart (the plant's side panel) keeps its legend in a row below.
    var narrow = W < 600, d = this.d, L = 40, R = 8, T = 10, B = narrow ? 38 : 22, hs = this.hist;
    if (!hs.length) return;
    var t0 = this.upset ? Math.max(0, this.upsetAt - 48) : 0;
    hs = hs.filter(function (h) { return h[0] >= t0; });
    if (!hs.length) return;
    var t1 = Math.max(hs[hs.length - 1][0], t0 + 1);
    var X = function (t) { return L + (W - L - R) * (t - t0) / (t1 - t0); }, Y = function (v) { return T + (H - T - B) * (1 - Math.max(0, Math.min(1, v))); };
    g.font = '11px system-ui'; g.fillStyle = '#8d959e'; g.strokeStyle = 'rgba(255,255,255,.07)'; g.lineWidth = 1;
    [0, 0.25, 0.5, 0.75, 1].forEach(function (v) { g.beginPath(); g.moveTo(L, Y(v)); g.lineTo(W - R, Y(v)); g.stroke(); g.fillText(Math.round(v * 100) + '%', 4, Y(v) + 4); });
    g.fillText(t0 > 0 ? 'hours ' + Math.round(t0) + ' to ' + Math.round(t1) + ', from two days before the upset' : 'hours since start-up (' + (t1 / 24).toFixed(1) + ' days)', L, H - (narrow ? 20 : 5));
    var leachSteady = d.steady.recovery, plantSteady = d.gravity + (1 - d.gravity) * leachSteady;
    [[leachSteady, '#5ad1e6', [6, 4]], [plantSteady, '#e8b84a', [6, 4]], [d.recovery_assumed, '#c8ced5', [2, 4]]].forEach(function (s) {
      g.setLineDash(s[2]); g.strokeStyle = s[1]; g.globalAlpha = 0.55; g.beginPath(); g.moveTo(L, Y(s[0])); g.lineTo(W - R, Y(s[0])); g.stroke();
    });
    g.setLineDash([]); g.globalAlpha = 1;
    [[1, '#5ad1e6'], [2, '#e8b84a']].forEach(function (s) {
      g.strokeStyle = s[1]; g.lineWidth = 2; g.beginPath();
      hs.forEach(function (h, i) { var x = X(h[0]), y = Y(h[s[0]]); if (i) g.lineTo(x, y); else g.moveTo(x, y); }); g.stroke();
    });
    g.lineWidth = 1;
    var lg = [['#e8b84a', 'plant recovery (gravity + leach)'], ['#5ad1e6', 'tanks: share of the leach feed’s gold reaching the gold room'], ['#c8ced5', 'recovery the balance below assumes (dotted)']], ly = Y(0.42);
    if (narrow) {
      var x = L;
      [['#e8b84a', 'plant'], ['#5ad1e6', 'tanks'], ['#c8ced5', 'assumed ' + Math.round(d.recovery_assumed * 100) + '%']].forEach(function (l) {
        g.fillStyle = l[0]; g.fillRect(x, H - 7, 10, 3); g.fillStyle = '#8d959e'; g.fillText(l[1], x + 14, H - 3); x += 24 + g.measureText(l[1]).width;
      });
    } else lg.forEach(function (l, i) { g.fillStyle = l[0]; g.fillRect(W - 330, ly + i * 15, 10, 3); g.fillStyle = '#8d959e'; g.fillText(l[1], W - 315, ly + 5 + i * 15); });
  };

  Gold.prototype.tell = function (m, o) {
    var d = this.d, tr = d.train, n = tr.tanks, ui = this.ui, leachSteady = d.steady.recovery;
    var day = this.t / 24, txt = 'Hour ' + Math.round(this.t) + ' (day ' + day.toFixed(1) + '). ' + Math.round(m.F) + ' t/h of ore at ' + m.head.toFixed(2) + ' g/t. ';
    ui.clock.textContent = 'Hour ' + Math.round(this.t) + ' · day ' + day.toFixed(1) + ' · ' + Math.round(m.F) + ' t/h at ' + m.head.toFixed(2) + ' g/t';
    var alarm = m.on('cn') || m.on('carbon') || m.power > 1.001;
    ui.kpi([[(o.plant * 100).toFixed(1) + '%', 'recovery now', alarm ? 'bad' : 'gold'], [Math.round(this.poured).toLocaleString() + ' oz', 'gold poured', 'gold'], ['US$' + (this.cash / 1e6).toFixed(1) + 'm', 'cash after opex']]);
    this.root.querySelectorAll('.ev').forEach(function (b) { b.classList.toggle('on', !!m.on(b.dataset.ev)); });
    txt += 'Gravity sends ' + Math.round(d.gravity * 100) + '% of the gold straight to the gold room; the tanks are delivering ' + (o.leach * 100).toFixed(1) + '% of the rest to it as loaded carbon, so the plant recovers ' + (o.plant * 100).toFixed(1) + '% right now. ';
    txt += Math.round(this.poured).toLocaleString() + ' oz poured so far (' + Math.floor(this.poured / BAR_OZ) + ' bars), cash US$' + (this.cash / 1e6).toFixed(1) + 'm after operating cost. ';
    var settled = this.t > tr.residence_h * 6 && Math.abs(o.leach - leachSteady) < 0.005, sub;
    var design = ['g_tph', 'g_head', 'g_cn', 'g_carbon', 'g_adv'].every(function (k) { return Math.abs(ui.val(k) - 1) < 1e-9; }) && !m.on('spike') && !m.on('cn') && !m.on('carbon');
    if (design && settled) { sub = 'Settled on the CIL solver’s steady state.'; txt += 'The tanks have settled on the steady state the CIL solver predicts (' + (leachSteady * 100).toFixed(1) + '%, within 0.5%). The balance below assumes ' + Math.round(d.leach_assumed * 100) + '% leach recovery; with these kinetics the tanks give ' + (leachSteady * 100).toFixed(1) + '%.'; }
    else if (design && !this.upset) { sub = 'Starting up: the carbon is loading.'; txt += 'Starting up: slurry takes ' + tr.residence_h + ' h to pass all ' + n + ' tanks, and the carbon has to load before much gold reaches elution, so recovery climbs for days. Watch the carbon in the tanks begin to glint as it takes up gold.'; }
    else if (design) { sub = 'Recovering from the upset.'; txt += 'Recovering from the upset: ' + (o.leach * 100).toFixed(1) + '% against the ' + (leachSteady * 100).toFixed(1) + '% steady state. Gold that left on the solids during it is gone for good; carbon is working back to its normal loading.'; }
    else sub = 'Off design: watch the tanks respond.';
    if (m.on('cn')) { sub = 'Cyanide pump tripped: gold stops dissolving.'; txt += ' No cyanide: gold stops dissolving, so it leaves on the solids to tailings until the pump is back.'; }
    if (m.on('carbon')) { sub = 'Carbon transfer stopped.'; txt += ' Carbon is not moving: it fills up in every tank, holds less gold back, and the solution carries more to tailings.'; }
    if (m.on('spike')) { sub = 'A rich patch is passing through.'; txt += ' A rich patch is in the feed: watch it travel down the tanks and load the carbon.'; }
    if (m.power > 1.001) txt += ' The mill is short of power for this tonnage, so the grind coarsens to ' + Math.round(m.p80) + ' µm (Bond); coarser grinds usually leach less, which testwork would have to measure.';
    if (ui.val('g_carbon') < 0.5) txt += ' With little carbon, dissolved gold is not caught in time and is lost in the tailings solution (' + o.soluble.toFixed(3) + ' mg/L leaving).';
    ui.say(sub, txt);
  };

  document.querySelectorAll('[data-view=gold]').forEach(function (el) { new Gold(el); });
})();
