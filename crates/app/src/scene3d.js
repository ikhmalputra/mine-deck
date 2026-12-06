// Mine Deck 3-D / 4-D viewer. Plain WebGL, no libraries.
// Draws drill holes, assays, the block model, the kriging ellipsoid, the
// ground and the pit, with a time slider for the drilling campaign and the
// mining schedule. All numbers come from /exploration/scene.json.
(function () {
  'use strict';

  // ---------- small maths ----------
  function persp(fov, asp, n, f) {
    var t = 1 / Math.tan(fov / 2), nf = 1 / (n - f);
    return [t / asp, 0, 0, 0, 0, t, 0, 0, 0, 0, (f + n) * nf, -1, 0, 0, 2 * f * n * nf, 0];
  }
  function lookAt(e, c, u) {
    var z = norm(sub(e, c)), x = norm(cross(u, z)), y = cross(z, x);
    return [x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0,
      -dot(x, e), -dot(y, e), -dot(z, e), 1];
  }
  function mul(a, b) {
    var o = new Array(16);
    for (var i = 0; i < 4; i++) for (var j = 0; j < 4; j++) {
      var s = 0; for (var k = 0; k < 4; k++) s += a[k * 4 + j] * b[i * 4 + k]; o[i * 4 + j] = s;
    }
    return o;
  }
  function inv(m) {
    var a = m, o = new Array(16);
    var b00 = a[0] * a[5] - a[1] * a[4], b01 = a[0] * a[6] - a[2] * a[4], b02 = a[0] * a[7] - a[3] * a[4],
      b03 = a[1] * a[6] - a[2] * a[5], b04 = a[1] * a[7] - a[3] * a[5], b05 = a[2] * a[7] - a[3] * a[6],
      b06 = a[8] * a[13] - a[9] * a[12], b07 = a[8] * a[14] - a[10] * a[12], b08 = a[8] * a[15] - a[11] * a[12],
      b09 = a[9] * a[14] - a[10] * a[13], b10 = a[9] * a[15] - a[11] * a[13], b11 = a[10] * a[15] - a[11] * a[14];
    var d = 1 / (b00 * b11 - b01 * b10 + b02 * b09 + b03 * b08 - b04 * b07 + b05 * b06);
    o[0] = (a[5] * b11 - a[6] * b10 + a[7] * b09) * d; o[1] = (a[2] * b10 - a[1] * b11 - a[3] * b09) * d;
    o[2] = (a[13] * b05 - a[14] * b04 + a[15] * b03) * d; o[3] = (a[10] * b04 - a[9] * b05 - a[11] * b03) * d;
    o[4] = (a[6] * b08 - a[4] * b11 - a[7] * b07) * d; o[5] = (a[0] * b11 - a[2] * b08 + a[3] * b07) * d;
    o[6] = (a[14] * b02 - a[12] * b05 - a[15] * b01) * d; o[7] = (a[8] * b05 - a[10] * b02 + a[11] * b01) * d;
    o[8] = (a[4] * b10 - a[5] * b08 + a[7] * b06) * d; o[9] = (a[1] * b08 - a[0] * b10 - a[3] * b06) * d;
    o[10] = (a[12] * b04 - a[13] * b02 + a[15] * b00) * d; o[11] = (a[9] * b02 - a[8] * b04 - a[11] * b00) * d;
    o[12] = (a[5] * b07 - a[4] * b09 - a[6] * b06) * d; o[13] = (a[0] * b09 - a[1] * b07 + a[2] * b06) * d;
    o[14] = (a[13] * b01 - a[12] * b03 - a[14] * b00) * d; o[15] = (a[8] * b03 - a[9] * b01 + a[10] * b00) * d;
    return o;
  }
  function xf(m, v) {
    var w = m[3] * v[0] + m[7] * v[1] + m[11] * v[2] + m[15];
    return [(m[0] * v[0] + m[4] * v[1] + m[8] * v[2] + m[12]) / w,
      (m[1] * v[0] + m[5] * v[1] + m[9] * v[2] + m[13]) / w,
      (m[2] * v[0] + m[6] * v[1] + m[10] * v[2] + m[14]) / w];
  }
  function sub(a, b) { return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]; }
  function add(a, b) { return [a[0] + b[0], a[1] + b[1], a[2] + b[2]]; }
  function scl(a, s) { return [a[0] * s, a[1] * s, a[2] * s]; }
  function dot(a, b) { return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]; }
  function cross(a, b) { return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]; }
  function norm(a) { var l = Math.hypot(a[0], a[1], a[2]) || 1; return [a[0] / l, a[1] / l, a[2] / l]; }

  // ---------- colours ----------
  var RAMP = [[0.25, 0.35, 0.45], [0.23, 0.48, 0.78], [0.18, 0.7, 0.62], [0.9, 0.75, 0.25], [0.93, 0.55, 0.2], [0.88, 0.25, 0.22]];
  var STEPS = [0.1, 0.3, 0.5, 1, 3];
  function gradeColour(g) {
    var i = 0; while (i < STEPS.length && g >= STEPS[i]) i++;
    return RAMP[i];
  }

  // ---------- GL ----------
  var VS = 'attribute vec3 p;attribute vec3 n;attribute vec3 c;uniform mat4 mvp;uniform float ex;uniform vec3 o;' +
    'varying vec3 vc;varying vec3 vn;varying vec3 vw;' +
    'void main(){vec3 q=p-o;q.z*=ex;vw=p;vc=c;vn=n;gl_Position=mvp*vec4(q,1.0);}';
  var FS = 'precision mediump float;varying vec3 vc;varying vec3 vn;varying vec3 vw;uniform vec4 clip;uniform float lit;uniform float alpha;' +
    'void main(){if(clip.w>0.5&&abs(dot(vw.xy,clip.xy)-clip.z)>clip.w)discard;' +
    'float l=1.0;if(lit>0.5){vec3 L=normalize(vec3(0.4,0.3,0.85));l=0.42+0.58*max(dot(normalize(vn),L),0.0)+0.1*max(dot(normalize(vn),-L),0.0);}' +
    'gl_FragColor=vec4(vc*l,alpha);}';

  function Viewer(canvas, hud) {
    var gl = canvas.getContext('webgl', { antialias: true }) || canvas.getContext('experimental-webgl');
    this.ok = !!gl;
    if (!gl) return;
    gl.getExtension('OES_element_index_uint');
    this.gl = gl; this.canvas = canvas; this.hud = hud;
    var sh = function (t, s) { var o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o); return o; };
    var pr = gl.createProgram();
    gl.attachShader(pr, sh(gl.VERTEX_SHADER, VS)); gl.attachShader(pr, sh(gl.FRAGMENT_SHADER, FS)); gl.linkProgram(pr);
    this.pr = pr;
    this.loc = {
      p: gl.getAttribLocation(pr, 'p'), n: gl.getAttribLocation(pr, 'n'), c: gl.getAttribLocation(pr, 'c'),
      mvp: gl.getUniformLocation(pr, 'mvp'), ex: gl.getUniformLocation(pr, 'ex'), o: gl.getUniformLocation(pr, 'o'),
      clip: gl.getUniformLocation(pr, 'clip'), lit: gl.getUniformLocation(pr, 'lit'), alpha: gl.getUniformLocation(pr, 'alpha')
    };
    this.meshes = {};
    this.yaw = -0.6; this.pitch = 0.55; this.dist = 1500; this.target = [0, 0, 0]; this.origin = [0, 0, 0];
    this.ex = 1; this.clip = [0, 1, 0, 0];
    this.labels = [];
    this.bind();
  }

  Viewer.prototype.mesh = function (name, tri, lines, opts) {
    var gl = this.gl, m = this.meshes[name] || {};
    function buf(a) { var b = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(a), gl.STATIC_DRAW); return b; }
    if (m.bufs) m.bufs.forEach(function (b) { gl.deleteBuffer(b); });
    m.bufs = [];
    m.count = 0;
    if (tri && tri.p.length) {
      m.p = buf(tri.p); m.n = buf(tri.n); m.c = buf(tri.c); m.count = tri.p.length / 3; m.bufs.push(m.p, m.n, m.c);
    }
    m.lcount = 0;
    if (lines && lines.p.length) {
      m.lp = buf(lines.p); m.lc = buf(lines.c); m.lcount = lines.p.length / 3; m.bufs.push(m.lp, m.lc);
      m.ln = buf(new Array(lines.p.length).fill(0)); m.bufs.push(m.ln);
    }
    m.opts = opts || {};
    if (m.visible === undefined) m.visible = true;
    this.meshes[name] = m;
    this.draw();
  };

  Viewer.prototype.show = function (name, on) { if (this.meshes[name]) { this.meshes[name].visible = on; this.draw(); } };

  Viewer.prototype.matrix = function () {
    var w = this.canvas.clientWidth, h = this.canvas.clientHeight;
    var cp = Math.cos(this.pitch), e = [
      this.target[0] + this.dist * cp * Math.sin(this.yaw),
      this.target[1] - this.dist * cp * Math.cos(this.yaw),
      this.target[2] + this.dist * Math.sin(this.pitch)];
    this.eye = e;
    var P = persp(0.8, w / Math.max(h, 1), Math.max(this.dist / 200, 1), this.dist * 20);
    var V = lookAt(e, this.target, [0, 0, 1]);
    return mul(P, V);
  };

  Viewer.prototype.draw = function () {
    if (this._raf) return;
    var self = this;
    this._raf = requestAnimationFrame(function () { self._raf = 0; self.render(); });
  };

  Viewer.prototype.render = function () {
    var gl = this.gl, c = this.canvas, L = this.loc;
    var dpr = window.devicePixelRatio || 1, w = c.clientWidth * dpr | 0, h = c.clientHeight * dpr | 0;
    if (c.width !== w || c.height !== h) { c.width = w; c.height = h; }
    gl.viewport(0, 0, w, h);
    gl.clearColor(0.043, 0.06, 0.09, 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.enable(gl.DEPTH_TEST);
    gl.useProgram(this.pr);
    var M = this.matrix();
    this.M = M;
    gl.uniformMatrix4fv(L.mvp, false, new Float32Array(M));
    gl.uniform1f(L.ex, this.ex);
    gl.uniform3fv(L.o, new Float32Array(this.origin));
    gl.uniform4fv(L.clip, new Float32Array(this.clip));
    var order = Object.keys(this.meshes).sort(function (a, b) {
      return (this.meshes[a].opts.alpha || 1) < (this.meshes[b].opts.alpha || 1) ? 1 : -1;
    }.bind(this));
    for (var i = 0; i < order.length; i++) {
      var m = this.meshes[order[i]];
      if (!m.visible) continue;
      var a = m.opts.alpha || 1;
      gl.uniform1f(L.alpha, a);
      if (a < 1) { gl.enable(gl.BLEND); gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA); gl.depthMask(false); }
      else { gl.disable(gl.BLEND); gl.depthMask(true); }
      if (m.count) {
        gl.uniform1f(L.lit, 1);
        this.attr(m.p, L.p); this.attr(m.n, L.n); this.attr(m.c, L.c);
        gl.drawArrays(gl.TRIANGLES, 0, m.count);
      }
      if (m.lcount) {
        gl.uniform1f(L.lit, 0);
        this.attr(m.lp, L.p); this.attr(m.ln, L.n); this.attr(m.lc, L.c);
        gl.drawArrays(gl.LINES, 0, m.lcount);
      }
    }
    gl.depthMask(true);
    this.placeLabels();
  };

  Viewer.prototype.attr = function (b, loc) {
    var gl = this.gl;
    gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.enableVertexAttribArray(loc); gl.vertexAttribPointer(loc, 3, gl.FLOAT, false, 0, 0);
  };

  Viewer.prototype.project = function (p) {
    var q = [p[0] - this.origin[0], p[1] - this.origin[1], (p[2] - this.origin[2]) * this.ex];
    var s = xf(this.M, q);
    if (s[2] > 1 || s[2] < -1) return null;
    return [(s[0] + 1) / 2 * this.canvas.clientWidth, (1 - s[1]) / 2 * this.canvas.clientHeight];
  };

  Viewer.prototype.placeLabels = function () {
    for (var i = 0; i < this.labels.length; i++) {
      var l = this.labels[i], s = l.visible ? this.project(l.at) : null;
      if (!s) { l.el.style.display = 'none'; continue; }
      l.el.style.display = ''; l.el.style.transform = 'translate(' + (s[0] + 4) + 'px,' + (s[1] - 14) + 'px)';
    }
  };

  Viewer.prototype.label = function (text, at, cls) {
    var el = document.createElement('div'); el.className = 'lbl ' + (cls || ''); el.textContent = text;
    this.hud.appendChild(el);
    var l = { el: el, at: at, visible: true }; this.labels.push(l); return l;
  };

  // A ray from a screen point, in world coordinates (z unexaggerated).
  Viewer.prototype.ray = function (sx, sy) {
    var w = this.canvas.clientWidth, h = this.canvas.clientHeight;
    var I = inv(this.M), x = sx / w * 2 - 1, y = 1 - sy / h * 2;
    var a = xf(I, [x, y, -1]), b = xf(I, [x, y, 1]);
    var un = function (v) { return [v[0] + this.origin[0], v[1] + this.origin[1], v[2] / this.ex + this.origin[2]]; }.bind(this);
    var A = un(a), B = un(b);
    return { o: A, d: norm(sub(B, A)) };
  };

  Viewer.prototype.spin = function () {
    var self = this, last = performance.now();
    function tick(t) {
      if (!self.touched && document.visibilityState === 'visible') { self.yaw += (t - last) * 0.00008; self.render(); }
      last = t;
      if (!self.touched) requestAnimationFrame(tick);
    }
    requestAnimationFrame(tick);
  };

  Viewer.prototype.bind = function () {
    var self = this, c = this.canvas, drag = null;
    c.addEventListener('contextmenu', function (e) { e.preventDefault(); });
    c.addEventListener('pointerdown', function (e) {
      self.touched = true;
      drag = { x: e.clientX, y: e.clientY, b: e.button, shift: e.shiftKey, moved: 0 }; c.setPointerCapture(e.pointerId);
    });
    c.addEventListener('pointermove', function (e) {
      if (!drag) return;
      var dx = e.clientX - drag.x, dy = e.clientY - drag.y; drag.x = e.clientX; drag.y = e.clientY; drag.moved += Math.abs(dx) + Math.abs(dy);
      if (drag.b === 2 || drag.shift) {
        var s = self.dist / c.clientHeight * 1.1;
        var r = [Math.cos(self.yaw), Math.sin(self.yaw), 0], f = [-Math.sin(self.yaw), Math.cos(self.yaw), 0];
        self.target = add(self.target, add(scl(r, -dx * s), scl(f, dy * s)));
      } else {
        self.yaw -= dx * 0.006; self.pitch = Math.max(-0.2, Math.min(1.5, self.pitch + dy * 0.006));
      }
      self.draw();
    });
    c.addEventListener('pointerup', function (e) {
      if (drag && drag.moved < 4 && self.onpick) { var r = c.getBoundingClientRect(); self.onpick(self.ray(e.clientX - r.left, e.clientY - r.top), e); }
      drag = null;
    });
    c.addEventListener('wheel', function (e) { e.preventDefault(); self.touched = true; self.dist *= Math.exp(e.deltaY * 0.001); self.draw(); }, { passive: false });
    window.addEventListener('resize', function () { self.draw(); });
  };

  // ---------- geometry builders ----------
  function box(T, x0, y0, z0, x1, y1, z1, col) {
    var f = [
      [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1], [1, 0, 0]],
      [[x0, y1, z0], [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [-1, 0, 0]],
      [[x1, y1, z0], [x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [0, 1, 0]],
      [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1], [0, -1, 0]],
      [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1], [0, 0, 1]],
      [[x0, y1, z0], [x1, y1, z0], [x1, y0, z0], [x0, y0, z0], [0, 0, -1]]];
    for (var i = 0; i < 6; i++) {
      var q = f[i], n = q[4], idx = [0, 1, 2, 0, 2, 3];
      for (var k = 0; k < 6; k++) { var v = q[idx[k]]; T.p.push(v[0], v[1], v[2]); T.n.push(n[0], n[1], n[2]); T.c.push(col[0], col[1], col[2]); }
    }
  }
  function prism(T, a, b, r, col) {
    var d = norm(sub(b, a)), u = norm(cross(d, Math.abs(d[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0])), v = cross(d, u);
    var ring = [];
    for (var k = 0; k < 4; k++) { var t = k * Math.PI / 2; ring.push(add(scl(u, Math.cos(t) * r), scl(v, Math.sin(t) * r))); }
    for (var s = 0; s < 4; s++) {
      var p0 = ring[s], p1 = ring[(s + 1) % 4], n = norm(add(p0, p1));
      var quad = [add(a, p0), add(a, p1), add(b, p1), add(a, p0), add(b, p1), add(b, p0)];
      for (var q = 0; q < 6; q++) { T.p.push(quad[q][0], quad[q][1], quad[q][2]); T.n.push(n[0], n[1], n[2]); T.c.push(col[0], col[1], col[2]); }
    }
  }
  function T0() { return { p: [], n: [], c: [] }; }

  // ---------- the exploration scene ----------
  function Explore(root) {
    this.root = root;
    var canvas = root.querySelector('canvas'), hud = root.querySelector('.hud');
    this.v = new Viewer(canvas, hud);
    if (!this.v.ok) { root.querySelector('.story').textContent = 'This browser has no WebGL, so the 3-D view cannot draw.'; return; }
    this.ctl = root.querySelector('.ctl3d');
    this.story = root.querySelector('.story');
    this.chart = root.querySelector('.tchart');
    this.tip = root.querySelector('.tip');
    var self = this;
    this.ctl.addEventListener('input', function (e) { self.onControl(e); });
    this.ctl.addEventListener('change', function (e) { self.onControl(e); });
    root.querySelector('.play').addEventListener('click', function () { self.togglePlay(); });
    this.v.onpick = function (ray) { self.pick(ray); };
    this.load();
  }

  Explore.prototype.val = function (n) { var el = this.ctl.querySelector('[name=' + n + ']'); return el ? (el.type === 'checkbox' ? el.checked : el.type === 'radio' ? this.ctl.querySelector('[name=' + n + ']:checked').value : parseFloat(el.value)) : null; };

  Explore.prototype.load = function () {
    var self = this, q = new URLSearchParams();
    ['price', 'mcost', 'pcost', 'prec', 'slope', 'rate'].forEach(function (k) { var v = self.val(k); if (v !== null) q.set(k, v); });
    var est = new URLSearchParams(location.search).get('est'); if (est) q.set('est', est);
    this.story.textContent = 'Designing the pit and building the scene…';
    fetch('/exploration/scene.json?' + q.toString()).then(function (r) { return r.json(); }).then(function (s) {
      var first = !self.s;
      self.s = s; self.build(); self.update();
      if (first) self.v.spin();
    });
  };

  Explore.prototype.build = function () {
    var s = this.s, g = s.grid, v = this.v, self = this;
    // Frame the camera on the drilled volume.
    var xs = [], ys = [], zs = [];
    s.holes.forEach(function (h) { h.trace.forEach(function (p) { xs.push(p[0]); ys.push(p[1]); zs.push(p[2]); }); });
    var mid = function (a) { return (Math.min.apply(null, a) + Math.max.apply(null, a)) / 2; };
    if (!this.framed) {
      v.origin = [mid(xs), mid(ys), mid(zs)];
      v.target = [0, 0, 0];
      v.dist = Math.max(Math.max.apply(null, xs) - Math.min.apply(null, xs), Math.max.apply(null, ys) - Math.min.apply(null, ys)) * 1.05 + 150;
      this.framed = true;
    }
    // Section plane: across strike of the fitted plane.
    var st = s.ellipsoid.strike * Math.PI / 180;
    this.along = [Math.sin(st), Math.cos(st)];
    var c = s.ellipsoid.centre;
    this.clip0 = this.along[0] * c[0] + this.along[1] * c[1];

    // Holes: thin traces, and assays as prisms coloured by grade.
    var L = { p: [], c: [] }, A = T0();
    v.labels.forEach(function (l) { l.el.remove(); }); v.labels = [];
    this.holeLabels = [];
    s.holes.forEach(function (h) {
      for (var i = 1; i < h.trace.length; i++) {
        var a = h.trace[i - 1], b = h.trace[i];
        L.p.push(a[0], a[1], a[2], b[0], b[1], b[2]); L.c.push(0.75, 0.78, 0.82, 0.75, 0.78, 0.82);
      }
      self.holeLabels.push({ order: h.order, l: v.label(h.id, h.trace[0]) });
    });
    this.holeTraces = L;
    this.assays = [];
    s.holes.forEach(function (h) { h.assays.forEach(function (a) { self.assays.push({ order: h.order, a: a }); }); });
    // Ground surface as a mesh over the block columns.
    this.groundZ = s.ground;
    // Ellipsoid wireframe.
    var E = { p: [], c: [] }, ax = s.ellipsoid.axes, rg = s.ellipsoid.ranges;
    var pt = function (t, u) { return add(c, add(add(scl(ax[0], rg[0] * Math.cos(t) * Math.cos(u)), scl(ax[1], rg[1] * Math.sin(t) * Math.cos(u))), scl(ax[2], rg[2] * Math.sin(u)))); };
    for (var k = 0; k < 3; k++) {
      for (var i = 0; i < 48; i++) {
        var t0 = i / 48 * 2 * Math.PI, t1 = (i + 1) / 48 * 2 * Math.PI, a, b;
        if (k === 0) { a = pt(t0, 0); b = pt(t1, 0); }
        else if (k === 1) { a = add(c, add(scl(ax[0], rg[0] * Math.cos(t0)), scl(ax[2], rg[2] * Math.sin(t0)))); b = add(c, add(scl(ax[0], rg[0] * Math.cos(t1)), scl(ax[2], rg[2] * Math.sin(t1)))); }
        else { a = add(c, add(scl(ax[1], rg[1] * Math.cos(t0)), scl(ax[2], rg[2] * Math.sin(t0)))); b = add(c, add(scl(ax[1], rg[1] * Math.cos(t1)), scl(ax[2], rg[2] * Math.sin(t1)))); }
        E.p.push(a[0], a[1], a[2], b[0], b[1], b[2]); E.c.push(0.89, 0.7, 0.29, 0.89, 0.7, 0.29);
      }
    }
    v.mesh('ellipsoid', null, E, {});
    // Time slider range.
    var mode = this.val('mode'), t = this.ctl.querySelector('[name=t]');
    t.max = mode === 'mine' ? s.pit.years.length : s.holes.length;
    if (+t.value > +t.max) t.value = t.max;
    this.drawChart();
  };

  // Rebuild what depends on the controls.
  Explore.prototype.update = function () {
    var s = this.s; if (!s) return;
    var v = this.v, g = s.grid, cut = this.val('cut'), mode = this.val('mode'), t = this.val('t');
    var showOre = this.val('l_blocks'), self = this;
    v.ex = this.val('ex');
    var sec = this.val('l_section');
    v.clip = [this.along[0], this.along[1], this.clip0 + this.val('secpos'), sec ? this.val('secw') / 2 : 0];
    var B = T0(), dug = {}, nb = 0, tonnes = 0, metal = 0, bt = g.dx * g.dy * g.dz * s.density;
    var drilled = mode === 'drill' ? t : s.holes.length;
    var year = mode === 'mine' ? t : 0;
    var b = s.blocks;
    this.visible = [];
    for (var i = 0; i < b.idx.length; i++) {
      var n = b.idx[i], gr = b.grade[i];
      var I = n % g.nx, J = Math.floor(n / g.nx) % g.ny, K = Math.floor(n / (g.nx * g.ny));
      if (b.year[i] !== null && b.year[i] < year) { var key = I + ',' + J; dug[key] = Math.min(dug[key] === undefined ? 1e9 : dug[key], K); continue; }
      if (gr === null || gr < cut) continue;
      if (mode === 'drill' && (b.stage[i] === null || b.stage[i] >= drilled)) continue;
      nb++; tonnes += bt; metal += bt * gr;
      if (!showOre) continue;
      var x0 = g.x0 + I * g.dx, y0 = g.y0 + J * g.dy, z0 = g.z0 + K * g.dz;
      box(B, x0 + 0.6, y0 + 0.6, z0 + 0.4, x0 + g.dx - 0.6, y0 + g.dy - 0.6, z0 + g.dz - 0.4, gradeColour(gr));
      this.visible.push([x0, y0, z0, x0 + g.dx, y0 + g.dy, z0 + g.dz, gr, b.pass[i], b.year[i], b.shell[i], b.stage[i]]);
    }
    v.mesh('blocks', B, null, {});
    // Holes up to the campaign stage.
    var L = { p: [], c: [] }, A = T0(), tr = this.holeTraces;
    var cutH = this.val('l_holes');
    s.holes.forEach(function (h) {
      if (h.order >= drilled || !cutH) return;
      for (var i = 1; i < h.trace.length; i++) {
        var a = h.trace[i - 1], c = h.trace[i]; L.p.push(a[0], a[1], a[2], c[0], c[1], c[2]);
        var col = mode === 'drill' && h.order === drilled - 1 ? [1, 0.85, 0.3] : [0.72, 0.76, 0.8];
        L.c.push(col[0], col[1], col[2], col[0], col[1], col[2]);
      }
    });
    if (cutH) this.assays.forEach(function (x) {
      if (x.order >= drilled || x.a[6] < 0.3) return;
      prism(A, [x.a[0], x.a[1], x.a[2]], [x.a[3], x.a[4], x.a[5]], 2.2, gradeColour(x.a[6]));
    });
    v.mesh('holes', A, L, {});
    this.holeLabels.forEach(function (h) { h.l.visible = cutH && h.order < drilled; });
    // Ground and pit: a height field over the block columns, lowered where dug.
    var G = T0(), GL = { p: [], c: [] }, gz = s.ground;
    var floor = function (i, j) {
      var k = dug[i + ',' + j]; var z = gz[j * g.nx + i];
      return k === undefined ? z : Math.min(z, g.z0 + k * g.dz);
    };
    if (this.val('l_ground')) {
      for (var j = 0; j < g.ny - 1; j++) for (var i = 0; i < g.nx - 1; i++) {
        var P = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]].map(function (q) {
          return [g.x0 + (q[0] + 0.5) * g.dx, g.y0 + (q[1] + 0.5) * g.dy, floor(q[0], q[1])];
        });
        var nrm = norm(cross(sub(P[1], P[0]), sub(P[3], P[0])));
        var dz = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]].map(function (q, n) { return gz[q[1] * g.nx + q[0]] - P[n][2]; });
        var depth = Math.max.apply(null, dz);
        if (depth > 1) {
          // Dug: the pit wall or floor as a surface, shaded by depth.
          var col = [0.66 - Math.min(depth / 300, 0.3), 0.52 - Math.min(depth / 300, 0.3), 0.4 - Math.min(depth / 600, 0.15)];
          [0, 1, 2, 0, 2, 3].forEach(function (k) { G.p.push(P[k][0], P[k][1], P[k][2]); G.n.push(nrm[0], nrm[1], nrm[2]); G.c.push(col[0], col[1], col[2]); });
        } else if (i % 3 === 0 || j % 3 === 0) {
          // Undisturbed ground as a light grid, so the ore below shows through.
          var e = i % 3 === 0 ? [P[0], P[3]] : [P[0], P[1]];
          GL.p.push(e[0][0], e[0][1], e[0][2], e[1][0], e[1][1], e[1][2]); GL.c.push(0.3, 0.42, 0.32, 0.3, 0.42, 0.32);
        }
      }
    }
    v.mesh('ground', G, GL, { alpha: 0.8 });
    v.show('ellipsoid', this.val('l_ellipsoid'));
    this.tell(mode, drilled, year, nb, tonnes, metal, cut);
    this.markChart(mode, t);
  };

  Explore.prototype.tell = function (mode, drilled, year, nb, tonnes, metal, cut) {
    var s = this.s, f = function (v) { return v >= 1e6 ? (v / 1e6).toFixed(1) + ' Mt' : v >= 1e3 ? (v / 1e3).toFixed(0) + ' kt' : v.toFixed(0) + ' t'; };
    var oz = metal / 31.1035, txt;
    if (mode === 'drill') {
      var h = s.holes[Math.max(drilled - 1, 0)];
      txt = drilled === 0 ? 'Before any drilling: nothing is known below the surface.' :
        'After ' + drilled + ' of ' + s.holes.length + ' holes (latest ' + h.id + '): the samples now reach ' + f(tonnes) +
        ' above ' + cut.toFixed(2) + ' g/t, about ' + Math.round(oz / 1000) + 'k oz in place. Each new hole lights up the blocks within 55 m of its samples; grades shown are from the full ' + s.method + ' model.';
    } else {
      var Y = s.pit.years, done = Y.slice(0, year), sum = function (k) { return done.reduce(function (a, y) { return a + y[k]; }, 0); };
      var total = Y.reduce(function (a, y) { return a + y.oz; }, 0);
      txt = year === 0 ? 'The pit at US$' + s.pit.inputs.price.toFixed(0) + '/oz takes ' + Y.length + ' years at ' + (s.pit.inputs.rate / 1e6).toFixed(1) + ' Mt a year and recovers ' + Math.round(total / 1000) + 'k oz. Press play to dig it.' :
        'End of year ' + year + ': ' + f(sum('moved')) + ' moved, ' + f(sum('ore')) + ' of ore milled, ' + Math.round(sum('oz') / 1000) + 'k oz poured, pit ' + Y[year - 1].depth.toFixed(0) + ' m deep, cash so far US$' + (sum('cash') / 1e6).toFixed(0) + 'm before capital and tax. Ore is anything above ' + s.pit.cutoff.toFixed(2) + ' g/t, the grade that pays its own processing.';
    }
    this.story.textContent = txt;
  };

  Explore.prototype.drawChart = function () {
    var s = this.s, mode = this.val('mode'), c = this.chart, W = c.clientWidth || 300, H = 70;
    var vals = [];
    if (mode === 'mine') vals = s.pit.years.map(function (y) { return y.oz; });
    else {
      var cut = this.val('cut'), b = s.blocks, n = s.holes.length, bt = s.grid.dx * s.grid.dy * s.grid.dz * s.density;
      vals = new Array(n).fill(0);
      for (var i = 0; i < b.idx.length; i++) if (b.grade[i] !== null && b.grade[i] >= cut && b.stage[i] !== null) vals[b.stage[i]] += bt * b.grade[i] / 31.1035;
      for (var k = 1; k < n; k++) vals[k] += vals[k - 1];
    }
    var mx = Math.max.apply(null, vals.concat([1])), bw = W / Math.max(vals.length, 1);
    var h = '<svg viewBox="0 0 ' + W + ' ' + H + '" width="100%" height="' + H + '">';
    vals.forEach(function (v, i) { var y = H - 14 - v / mx * (H - 20); h += '<rect class="tb" data-i="' + i + '" x="' + (i * bw + 1) + '" y="' + y + '" width="' + Math.max(bw - 2, 1) + '" height="' + (H - 14 - y) + '"/>'; });
    h += '<text x="2" y="' + (H - 2) + '" class="tl">' + (mode === 'mine' ? 'gold poured each year' : 'ounces reached as holes are added') + '</text></svg>';
    c.innerHTML = h;
  };

  Explore.prototype.markChart = function (mode, t) {
    this.chart.querySelectorAll('.tb').forEach(function (r) { var i = +r.dataset.i; r.setAttribute('class', 'tb' + (i < t ? ' on' : '')); });
  };

  Explore.prototype.onControl = function (e) {
    var n = e.target.name, out = e.target.nextElementSibling;
    if (out && out.tagName === 'OUTPUT') out.value = e.target.value;
    if (['price', 'mcost', 'pcost', 'prec', 'slope', 'rate'].indexOf(n) >= 0) {
      if (e.type === 'change') this.load();
      return;
    }
    if (n === 'mode') { var t = this.ctl.querySelector('[name=t]'); t.max = e.target.value === 'mine' ? this.s.pit.years.length : this.s.holes.length; t.value = e.target.value === 'mine' ? 0 : t.max; t.nextElementSibling.value = t.value; this.drawChart(); }
    if (n === 'cut') this.drawChart();
    this.update();
  };

  Explore.prototype.togglePlay = function () {
    var self = this, t = this.ctl.querySelector('[name=t]'), btn = this.root.querySelector('.play');
    if (this.timer) { clearInterval(this.timer); this.timer = 0; btn.textContent = '▶ Play'; return; }
    if (+t.value >= +t.max) t.value = 0;
    btn.textContent = '❚❚ Pause';
    this.timer = setInterval(function () {
      if (+t.value >= +t.max) { self.togglePlay(); return; }
      t.value = +t.value + 1; t.nextElementSibling.value = t.value; self.update();
    }, this.val('mode') === 'mine' ? 900 : 600);
  };

  // Click a block: ray against the visible blocks' boxes (exaggeration applied).
  Explore.prototype.pick = function (ray) {
    var best = null, bt = Infinity, ex = this.v.ex, o = this.v.origin;
    var org = [ray.o[0], ray.o[1], ray.o[2]], d = ray.d;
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
    if (!best) { this.tip.style.display = 'none'; return; }
    var f = function (v) { return v === null || v === undefined ? '–' : v; };
    this.tip.style.display = '';
    this.tip.innerHTML = '<b>Block at ' + Math.round((best[0] + best[3]) / 2) + ' E, ' + Math.round((best[1] + best[4]) / 2) + ' N, ' + Math.round((best[2] + best[5]) / 2) + ' m</b><br>' +
      best[6].toFixed(2) + ' g/t by ' + this.s.method + (best[7] ? ', search pass ' + best[7] : '') + '<br>' +
      (best[8] === null ? 'outside the pit' : 'mined in year ' + (best[8] + 1) + ' (shell at ' + Math.round(this.s.pit.shells[best[9]] * 100) + '% of the price)') + '<br>' +
      (best[10] === null ? '' : 'first reached by hole ' + this.s.holes[best[10]].id);
  };

  window.MineDeck3D = { Viewer: Viewer, Explore: Explore, box: box, prism: prism, gradeColour: gradeColour, T0: T0,
    m: { sub: sub, add: add, scl: scl, dot: dot, cross: cross, norm: norm } };
  document.querySelectorAll('[data-scene=explore]').forEach(function (el) { new Explore(el); });
})();
