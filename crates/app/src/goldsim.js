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
    var Tsteel = T0(), Tconc = T0(), Tdark = T0(), Tore = T0(), Twater = T0(), Tgrate = T0(), Tbuild = T0();
    // Ground: cleared laterite site in the rainforest.
    var G = T0(), F = T0(), cell = 15, X0 = -420, X1 = xe + 420, Y0 = -330, Y1 = 330;
    var site = function (x, y) { return x > -200 && x < xe + 210 && y > -95 && y < 90; };
    var zg = function (x, y) { var dx = Math.max(-200 - x, x - (xe + 210), 0), dy = Math.max(-95 - y, y - 90, 0), o = Math.hypot(dx, dy); return (S.fbm(x / 260, y / 260) - 0.45) * 60 * Math.min(1, o / 150) - 0.05; };
    for (var y = Y0; y < Y1; y += cell) for (var x = X0; x < X1; x += cell) {
      var Q = [[x, y], [x + cell, y], [x + cell, y + cell], [x, y + cell]], inside = site(x + cell / 2, y + cell / 2);
      S.quad4(inside ? G : F, Q.map(function (q) { return [q[0], q[1], zg(q[0], q[1])]; }), Q.map(function () { return [0, 0, 1]; }),
        Q.map(function (q) { return inside ? M.scl([0.47, 0.36, 0.28], 0.85 + 0.3 * S.fbm(q[0] / 40, q[1] / 40)) : S.forest(q[0], q[1], 0); }));
    }
    st.mesh('forest', F, null, { rough: 0.9, tex: 1 });
    st.mesh('site', G, null, { rough: 1, tex: 2 });
    // Ore stockpile, feeder and crusher.
    cyl(Tore, [-150, 0, 0], [-150, 0, 17], 27, PAL.laterite, 28, 0, true, 0.6);
    box(Tconc, -116, -10, 0, -94, 10, 1.2, PAL.concrete);
    box(Tsteel, -112, -7, 1.2, -98, 7, 12, PAL.paint);
    cyl(Tdark, [-105, 0, 12], [-105, 0, 19], 2.5, PAL.steel, 16, 0, true, 7.5);
    // Conveyor up to the mill, on legs.
    var c0 = [-98, 0, 11], c1 = [-44, 0, 21];
    beam(Tdark, c0, c1, 2.6, 0.6, PAL.rubber);
    for (var k = 1; k < 5; k++) { var p = M.add(c0, M.scl(M.sub(c1, c0), k / 5)); beam(Tsteel, [p[0], 0, 0], [p[0], 0, p[2] - 0.4], 0.5, 0.5, PAL.steel); }
    // Mill on its plinths, motor beside it.
    box(Tconc, -40, -6, 0, -36, 6, 4, PAL.concrete); box(Tconc, -20, -6, 0, -16, 6, 4, PAL.concrete);
    box(Tsteel, -14, -11, 0, -6, -3, 5, PAL.paint);
    cyl(Tsteel, [-41, 0, 10], [-37, 0, 10], 3.2, PAL.steel, 18); cyl(Tsteel, [-17, 0, 10], [-13, 0, 10], 3.2, PAL.steel, 18);
    // Cyclones on a platform; gravity concentrator below.
    box(Tgrate, -10, -5, 22, 2, 5, 23, PAL.steel);
    [[-7, -2], [-7, 2], [-1, -2], [-1, 2]].forEach(function (c) { cyl(Tsteel, [c[0], c[1], 28], [c[0], c[1], 23], 1.3, PAL.paint, 12, 0, true, 0.35); });
    for (k = 0; k < 4; k++) beam(Tsteel, [k < 2 ? -9.5 : 1.5, k % 2 ? 4.5 : -4.5, 0], [k < 2 ? -9.5 : 1.5, k % 2 ? 4.5 : -4.5, 22], 0.5, 0.5, PAL.steel);
    cyl(Tsteel, [-4, 16, 0], [-4, 16, 4], 3, PAL.paint, 18); cyl(Tdark, [-4, 16, 4], [-4, 16, 6], 3, PAL.steel, 18, 0, true, 1.2);
    // Cyanide dosing tank.
    cyl(Tsteel, [tx(0) - 15, 14, 0], [tx(0) - 15, 14, 7], 3, [0.82, 0.84, 0.86], 18);
    // CIL tanks with a walkway over them, motors, launders.
    for (var j = 0; j < n; j++) {
      cyl(Tconc, [tx(j), 0, 0], [tx(j), 0, 0.8], TR + 1, PAL.concrete, 32);
      cyl(Tsteel, [tx(j), 0, 0.8], [tx(j), 0, TH], TR, PAL.paint, 40, 0, false);
      box(Tsteel, tx(j) - 1.2, -1.2, TH + 0.4, tx(j) + 1.2, 1.2, TH + 3, [0.28, 0.42, 0.55]);
      if (j + 1 < n) beam(Tdark, [tx(j) + TR, 3, TH - 1], [tx(j + 1) - TR, 3, TH - 1.4], 1.4, 1, PAL.steel);
    }
    beam(Tgrate, [tx(0) - TR - 2, 0, TH + 0.2], [xe + TR + 2, 0, TH + 0.2], 2.2, 0.3, PAL.steel);
    // Carbon line, right to left, with legs into each tank.
    beam(Tdark, [xe + 16, -11, TH + 3], [tx(0) - 6, -11, TH + 3], 0.9, 0.9, [0.2, 0.22, 0.25]);
    for (j = 0; j < n; j++) beam(Tdark, [tx(j), -11, TH + 3], [tx(j), -6, TH + 0.5], 0.6, 0.6, [0.2, 0.22, 0.25]);
    box(Tsteel, xe + 14, -14, 0, xe + 19, -8, 5, PAL.paint);
    // Elution column and the gold room.
    var ex = tx(0) - 22;
    cyl(Tsteel, [ex, -30, 0], [ex, -30, 30], 2.4, PAL.steel, 20); cyl(Tsteel, [ex + 7, -30, 0], [ex + 7, -30, 12], 2, PAL.paint, 16);
    box(Tbuild, ex + 14, -52, 0, ex + 44, -38, 8, [0.62, 0.6, 0.56]); box(Tdark, ex + 13.5, -52.5, 8, ex + 44.5, -37.5, 8.6, [0.33, 0.36, 0.4]);
    box(Tconc, ex + 18, -64, 0, ex + 40, -55, 0.9, PAL.concrete);
    // Tailings: a pipe out to a dam with water on it.
    var dam = [xe + 120, 30];
    beam(Tdark, [xe + TR, 4, 2], [dam[0] - 55, dam[1], 2], 0.8, 0.8, [0.2, 0.22, 0.25]);
    [[-60, -45, 60, -40], [-60, 40, 60, 45], [-65, -45, -60, 45], [60, -45, 65, 45]].forEach(function (w) { box(Tore, dam[0] + w[0], dam[1] + w[1], 0, dam[0] + w[2], dam[1] + w[3], 5, PAL.saprolite); });
    box(Twater, dam[0] - 60, dam[1] - 40, 0, dam[0] + 60, dam[1] + 40, 3.6, PAL.water);
    st.mesh('steel', Tsteel, null, { metal: 0.55, rough: 0.45 });
    st.mesh('dark', Tdark, null, { metal: 0.4, rough: 0.6 });
    st.mesh('grate', Tgrate, null, { metal: 0.7, rough: 0.5 });
    st.mesh('conc', Tconc, null, { rough: 0.9 });
    st.mesh('ore', Tore, null, { rough: 1, tex: 2 });
    st.mesh('building', Tbuild, null, { rough: 0.8 });
    st.mesh('water', Twater, null, { rough: 0.06, metal: 0 });
    this.dam = dam; this.ex = ex;
    // Flow paths.
    var tz = TH - 1.2;
    this.paths = {
      ore: [[-150, 0, 17], [-105, 0, 19], [-105, 0, 12.5], c0, c1, [-40, 0, 13]],
      slurry: [[-16, 0, 8], [-4, 0, 26], [-4, 0, 22], [-4, 10, 8], [tx(0) - 15, 12, 7], [tx(0) - TR + 1, 3, tz]].concat(Array.apply(null, Array(n)).map(function (_, j) { return [tx(j) + TR - 1, 3, tz]; })).concat([[xe + TR, 4, 2], [dam[0] - 55, dam[1], 2], [dam[0] - 30, dam[1], 3.8]]),
      carbon: [[xe + 16, -11, TH + 3], [tx(0) - 6, -11, TH + 3], [ex, -30, 30], [ex, -30, 2]],
      gold: [[ex + 7, -30, 12], [ex + 14, -45, 4], [ex + 29, -58, 1.5]],
      grav: [[-4, 16, 6], [ex + 14, -45, 4], [ex + 29, -58, 1.5]]
    };
    // Fixed spots on each tank surface for the carbon glints.
    this.spots = []; for (k = 0; k < 18; k++) { var r = Math.sqrt((k * 0.618) % 1) * (TR - 1.2), a = k * 2.4; this.spots.push([Math.cos(a) * r, Math.sin(a) * r]); }
    st.clearLabels();
    [['Ore stockpile', [-150, 0, 22]], ['Mill', [-28, 0, 22]], ['Leach tanks', [tx(Math.floor(n / 2)), 0, TH + 6]], ['Gold room', [ex + 29, -45, 12]], ['Tailings', [dam[0], dam[1], 8]]].forEach(function (l) { st.label(l[0], l[1], 'dim'); });
    st.frameBox([-185, -60, 0], [dam[0] + 40, 75, 30], { yaw: -0.38, pitch: 0.4, zoom: 0.5 });
    st.bounds = [[X0, Y0, -10], [X1, Y1, 60]];
    st.fog = 0.0007; st.shOff = 0.4;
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
    var d = this.d, L = 40, R = 8, T = 10, B = 22, hs = this.hist;
    if (!hs.length) return;
    var t0 = this.upset ? Math.max(0, this.upsetAt - 48) : 0;
    hs = hs.filter(function (h) { return h[0] >= t0; });
    if (!hs.length) return;
    var t1 = Math.max(hs[hs.length - 1][0], t0 + 1);
    var X = function (t) { return L + (W - L - R) * (t - t0) / (t1 - t0); }, Y = function (v) { return T + (H - T - B) * (1 - Math.max(0, Math.min(1, v))); };
    g.font = '11px system-ui'; g.fillStyle = '#8d959e'; g.strokeStyle = 'rgba(255,255,255,.07)'; g.lineWidth = 1;
    [0, 0.25, 0.5, 0.75, 1].forEach(function (v) { g.beginPath(); g.moveTo(L, Y(v)); g.lineTo(W - R, Y(v)); g.stroke(); g.fillText(Math.round(v * 100) + '%', 4, Y(v) + 4); });
    g.fillText(t0 > 0 ? 'hours ' + Math.round(t0) + ' to ' + Math.round(t1) + ', from two days before the upset' : 'hours since start-up (' + (t1 / 24).toFixed(1) + ' days)', L, H - 5);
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
    lg.forEach(function (l, i) { g.fillStyle = l[0]; g.fillRect(W - 330, ly + i * 15, 10, 3); g.fillStyle = '#8d959e'; g.fillText(l[1], W - 315, ly + 5 + i * 15); });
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
