// Mine Deck: a live, dynamic simulation of the rare-earth SX battery.
// Each stage is a mixer-settler holding aqueous and organic. Every time step
// moves the flows (implicit in time, a tridiagonal solve per element), then
// lets each stage settle to equilibrium with the loading law
// D = D0 · k · φ³, φ = 1 − loading / capacity. Run long enough it settles on
// the steady state the server's solver found, drawn dashed for comparison.
(function () {
  'use strict';
  var LIGHT = [79, 179, 169], HEAVY = [226, 180, 74];

  function Sim(root) {
    this.root = root;
    this.cv = root.querySelector('canvas.plant');
    this.ch = root.querySelector('canvas.trend');
    this.story = root.querySelector('.story');
    this.ctl = root.querySelector('.ctlsx');
    var self = this;
    this.ctl.addEventListener('input', function (e) {
      var o = e.target.nextElementSibling; if (o && o.tagName === 'OUTPUT') o.value = e.target.value;
      self.readControls();
    });
    root.querySelector('.play').addEventListener('click', function () { self.running = !self.running; this.textContent = self.running ? '❚❚ Pause' : '▶ Run'; });
    root.querySelector('.restart').addEventListener('click', function () { self.reset(); });
    root.querySelector('.upset').addEventListener('click', function () { self.swing = !self.swing; this.classList.toggle('on', self.swing); this.textContent = self.swing ? 'Swing on: click to end it' : 'Feed swing: +30% heavy key'; self.readControls(); });
    window.addEventListener('resize', function () { self.draw(); });
    fetch('/processing/sx.json' + location.search).then(function (r) { return r.json(); }).then(function (d) {
      self.d = d; self.reset(); self.running = true; self.loop();
    });
  }

  Sim.prototype.val = function (n) { return parseFloat(this.ctl.querySelector('[name=' + n + ']').value); };

  Sim.prototype.readControls = function () {
    var d = this.d; if (!d) return;
    this.O = d.o_f * this.val('sx_o');
    this.S = d.s_f * this.val('sx_s');
    this.k = this.val('sx_acid');
    this.H = this.val('sx_h');
    this.cf = this.val('sx_feed');
    this.speed = this.val('sx_speed');
    var self = this, nd = d.elements.indexOf(d.heavy);
    this.feedNow = d.feed.map(function (c, i) {
      var v = c * self.cf;
      // Feed swing: 30% more of the heavy key in the feed liquor.
      if (self.swing && i === nd) v *= 1.3;
      return v;
    });
  };

  Sim.prototype.reset = function () {
    var d = this.d, N = d.extract + d.scrub;
    this.N = N; this.f = d.extract - 1;
    this.x = []; this.m = [];
    for (var i = 0; i < 15; i++) { this.x.push(new Float64Array(N)); this.m.push(new Float64Array(N)); }
    this.phi = new Float64Array(N).fill(1);
    this.t = 0; this.hist = []; this.swing = false;
    this.root.querySelector('.upset').classList.remove('on'); this.root.querySelector('.upset').textContent = 'Feed swing: +30% heavy key';
    this.particles = [];
    for (var p = 0; p < 160; p++) this.particles.push({ s: Math.random(), org: p % 2 === 0 });
    this.readControls();
    this.draw();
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
      // Thomas algorithm.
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
    return { lightRec: r(rL, eL), heavyRec: r(eH, rH), extPur: r(eH, eL), rafPur: r(rL, rH), out: rL + rH + eL + eH };
  };

  Sim.prototype.loop = function () {
    var self = this;
    function frame() {
      if (self.running && document.visibilityState === 'visible') {
        for (var k = 0; k < self.speed; k++) self.step(0.25);
        var o = self.outputs();
        self.hist.push([self.t, o.lightRec, o.heavyRec, o.extPur]);
        if (self.hist.length > 1200) self.hist = self.hist.filter(function (_, i) { return i % 2 === 0; });
      }
      self.draw();
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);
  };

  function mix(a, b, t, k) {
    return 'rgb(' + [0, 1, 2].map(function (q) { return Math.round((a[q] * (1 - t) + b[q] * t) * k + 18 * (1 - k)); }).join(',') + ')';
  }

  Sim.prototype.draw = function () {
    if (!this.d) return;
    var cv = this.cv, g = cv.getContext('2d'), dpr = window.devicePixelRatio || 1;
    var W = cv.clientWidth, Hh = cv.clientHeight;
    if (cv.width !== W * dpr) { cv.width = W * dpr; cv.height = Hh * dpr; }
    g.setTransform(dpr, 0, 0, dpr, 0, 0);
    g.clearRect(0, 0, W, Hh);
    var d = this.d, N = this.N, cut = d.cut, ord = d.order;
    var left = 70, right = 90, top = 64, bw = (W - left - right) / N, bh = 120, depth = 18;
    var feedTot = this.feedNow.reduce(function (a, b) { return a + b; }, 0) || 1;
    var self = this;
    var heavyShare = function (arr) {
      var h = 0, t = 0;
      for (var pos = 0; pos < 15; pos++) { var v = arr(d.ladder[pos]); t += v; if (pos > cut) h += v; }
      return [t > 0 ? h / t : 0, t];
    };
    // Section brackets.
    g.font = '12px system-ui'; g.fillStyle = '#93a0b5';
    var fx = left + d.extract * bw;
    g.fillText('Extraction · ' + d.extract + ' stages', left, top - 30);
    g.fillText('Scrub · ' + d.scrub + ' stages', fx + 6, top - 30);
    g.strokeStyle = '#3a4a66'; g.beginPath(); g.moveTo(left, top - 24); g.lineTo(fx - 4, top - 24); g.moveTo(fx + 4, top - 24); g.lineTo(left + N * bw, top - 24); g.stroke();
    // Stages, each with a little depth so the battery reads as a row of tanks.
    for (var j = 0; j < N; j++) {
      var x0 = left + j * bw;
      var aq = heavyShare(function (i) { return self.x[i][j]; });
      var org = heavyShare(function (i) { return d.d0[i] * self.k * Math.pow(self.phi[j], ord) * self.x[i][j]; });
      var ka = Math.min(1, 0.25 + aq[1] / feedTot * 1.2), ko = Math.min(1, 0.2 + org[1] / d.capacity * 1.1);
      // top face
      g.fillStyle = '#243049';
      g.beginPath(); g.moveTo(x0, top); g.lineTo(x0 + depth * 0.6, top - depth * 0.5); g.lineTo(x0 + bw + depth * 0.6, top - depth * 0.5); g.lineTo(x0 + bw, top); g.closePath(); g.fill();
      // organic (upper 45%)
      g.fillStyle = mix(LIGHT, HEAVY, org[0], ko); g.fillRect(x0, top, bw - 1, bh * 0.45);
      // aqueous (lower)
      g.fillStyle = mix(LIGHT, HEAVY, aq[0], ka); g.fillRect(x0, top + bh * 0.45, bw - 1, bh * 0.55);
      // free extractant gauge
      g.fillStyle = '#0b0f17'; g.fillRect(x0 + 2, top + bh + 6, bw - 5, 6);
      g.fillStyle = this.phi[j] < 0.3 ? '#e0604f' : '#58b87a'; g.fillRect(x0 + 2, top + bh + 6, (bw - 5) * this.phi[j], 6);
    }
    g.strokeStyle = '#0e1420'; g.lineWidth = 1;
    g.beginPath(); g.moveTo(left, top + bh * 0.45); g.lineTo(left + N * bw, top + bh * 0.45); g.stroke();
    // Flowing particles: organic to the right, aqueous to the left.
    var dtv = this.running ? 0.004 * Math.min(this.speed, 40) / 10 : 0;
    this.particles.forEach(function (p) {
      p.s = (p.s + dtv * (p.org ? self.O : self.A(0)) * 0.2) % 1;
      var px = p.org ? left + p.s * N * bw : left + (1 - p.s) * N * bw;
      var py = p.org ? top + bh * 0.22 + Math.sin(p.s * 60) * 6 : top + bh * 0.72 + Math.sin(p.s * 50) * 8;
      g.fillStyle = p.org ? 'rgba(255,255,255,0.55)' : 'rgba(200,220,255,0.4)';
      g.beginPath(); g.arc(px, py, 1.6, 0, 6.3); g.fill();
    });
    // Streams in and out.
    var arrow = function (x1, y1, x2, y2, col, text, align) {
      g.strokeStyle = col; g.fillStyle = col; g.lineWidth = 2;
      g.beginPath(); g.moveTo(x1, y1); g.lineTo(x2, y2); g.stroke();
      var a = Math.atan2(y2 - y1, x2 - x1);
      g.beginPath(); g.moveTo(x2, y2); g.lineTo(x2 - 8 * Math.cos(a - 0.4), y2 - 8 * Math.sin(a - 0.4)); g.lineTo(x2 - 8 * Math.cos(a + 0.4), y2 - 8 * Math.sin(a + 0.4)); g.fill();
      g.font = '12px system-ui'; g.textAlign = align || 'left'; g.fillText(text, align === 'right' ? x1 - 4 : x2 + 4, y2 + 4); g.textAlign = 'left';
      g.lineWidth = 1;
    };
    var o = this.outputs();
    arrow(fx - bw / 2, top - 50, fx - bw / 2, top - 4, '#e6ebf3', 'Feed: MREC liquor' + (this.swing ? ' (swing: +30% ' + d.heavy + ')' : ''));
    arrow(left - 50, top + bh * 0.22, left - 4, top + bh * 0.22, '#93a0b5', '', 'right');
    g.fillStyle = '#93a0b5'; g.fillText('barren', 6, top + bh * 0.22 - 8); g.fillText('organic', 6, top + bh * 0.22 + 18);
    arrow(left + N * bw + 60, top + bh * 0.72, left + N * bw + 4, top + bh * 0.72, '#93a0b5', '');
    g.fillStyle = '#93a0b5'; g.fillText('scrub acid', left + N * bw + 12, top + bh * 0.72 - 10);
    arrow(left + N * bw, top + bh * 0.22, left + N * bw + 50, top + bh * 0.22, mix(LIGHT, HEAVY, 1, 1), '');
    g.fillStyle = '#e2b44a'; g.fillText(d.heavy + '+ product', left + N * bw + 8, top + bh * 0.22 - 24); g.fillText((o.extPur * 100).toFixed(1) + '% pure', left + N * bw + 8, top + bh * 0.22 - 9);
    arrow(left, top + bh * 0.72, left - 50, top + bh * 0.72, mix(LIGHT, HEAVY, 0, 1), '');
    g.fillStyle = '#4fb3a9'; g.font = '11px system-ui'; g.fillText('La–' + d.light + ' product', 2, top + bh * 0.72 + 18); g.fillText((o.rafPur * 100).toFixed(1) + '% pure', 2, top + bh * 0.72 + 32); g.font = '12px system-ui';
    g.fillStyle = '#93a0b5'; g.font = '11px system-ui';
    var tag = function (t, x, y) { var w = g.measureText(t).width + 6; g.fillStyle = 'rgba(15,20,30,.75)'; g.fillRect(x - 3, y - 11, w, 15); g.fillStyle = '#c9d2df'; g.fillText(t, x, y); };
    tag('organic (upper phase)', left + 4, top + 14); tag('aqueous (lower phase)', left + 40, top + bh - 6); g.fillStyle = '#93a0b5';
    g.fillText('free extractant', left, top + bh + 26);
    // Legend.
    g.fillStyle = mix(LIGHT, HEAVY, 0, 1); g.fillRect(W - 220, Hh - 18, 12, 10); g.fillStyle = '#93a0b5'; g.fillText('light group (La–' + d.light + ')', W - 204, Hh - 9);
    g.fillStyle = mix(LIGHT, HEAVY, 1, 1); g.fillRect(W - 220, Hh - 34, 12, 10); g.fillStyle = '#93a0b5'; g.fillText('heavy group (' + d.heavy + '–Lu, Y)', W - 204, Hh - 25);
    this.trend(o);
    this.tell(o);
  };

  Sim.prototype.trend = function (o) {
    var cv = this.ch, g = cv.getContext('2d'), dpr = window.devicePixelRatio || 1, W = cv.clientWidth, H = cv.clientHeight;
    if (cv.width !== W * dpr) { cv.width = W * dpr; cv.height = H * dpr; }
    g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, W, H);
    var l = 44, r = 10, t = 10, b = 26, h = this.hist, T = Math.max(this.t, 24);
    g.strokeStyle = '#28344a'; g.strokeRect(l, t, W - l - r, H - t - b);
    g.fillStyle = '#93a0b5'; g.font = '11px system-ui';
    [0, 50, 100].forEach(function (v) { var y = t + (1 - v / 100) * (H - t - b); g.fillText(v + '%', 6, y + 4); });
    g.fillText('hours since start-up (' + (T / 24).toFixed(0) + ' days shown)', l + 4, H - 8);
    var ss = this.d.steady, self = this;
    var line = function (k, col, steady) {
      var y = t + (1 - steady) * (H - t - b);
      g.setLineDash([4, 4]); g.strokeStyle = col; g.globalAlpha = 0.6; g.beginPath(); g.moveTo(l, y); g.lineTo(W - r, y); g.stroke(); g.setLineDash([]); g.globalAlpha = 1;
      g.beginPath();
      h.forEach(function (p, i) { var x = l + p[0] / T * (W - l - r), yy = t + (1 - p[k]) * (H - t - b); if (i) g.lineTo(x, yy); else g.moveTo(x, yy); });
      g.lineWidth = 2; g.stroke(); g.lineWidth = 1;
    };
    line(1, '#4fb3a9', ss.light_recovery);
    line(2, '#e2b44a', ss.heavy_recovery);
  };

  Sim.prototype.tell = function (o) {
    var d = this.d, days = this.t / 24, ss = d.steady, N = this.N;
    // How far the profile is from the solver's steady state.
    var dev = 0, tot = 0;
    for (var i = 0; i < 15; i++) for (var j = 0; j < N; j++) { dev += Math.abs(this.x[i][j] - ss.x[j][i]); tot += ss.x[j][i]; }
    var off = tot > 0 ? dev / tot : 1;
    var minPhi = Math.min.apply(null, Array.prototype.slice.call(this.phi));
    var m3 = this.t * d.feed_m3h;
    var txt;
    if (this.t === 0) txt = 'The battery is full of scrub acid and barren organic. Press run to start the feed.';
    else {
      txt = 'Hour ' + this.t.toFixed(0) + ' (day ' + days.toFixed(1) + '), ' + m3.toFixed(0) + ' m³ of feed in. ' +
        d.light + ' and lighter leave in the raffinate at ' + (o.lightRec * 100).toFixed(1) + '% recovery; ' + d.heavy + ' and heavier leave on the organic at ' + (o.heavyRec * 100).toFixed(1) + '%. ' +
        (off < 0.01 ? 'The battery has settled on the steady state the solver predicts (within 1%).' : 'The profile is still ' + (off * 100).toFixed(0) + '% away from steady state: the dashed lines are where it is heading.') +
        (minPhi < 0.3 ? ' Some stages are nearly out of free extractant (red gauges): the organic is overloaded, so separation suffers.' : '');
      if (this.k !== 1 || this.val('sx_o') !== 1 || this.val('sx_s') !== 1 || this.cf !== 1 || this.swing) txt += ' You have moved the plant off its design: watch the front travel through the stages.';
    }
    this.story.textContent = txt;
  };

  document.querySelectorAll('[data-sim=sx]').forEach(function (el) { new Sim(el); });
})();
